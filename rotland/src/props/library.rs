//! The model library: loads models from the pack once, places them, and builds each frame's batches
//! for the camera and the sun shadow.

use std::collections::HashMap;

use engine::render::frustum::Frustum;
use engine::render::{Camera, SkinInstance, SkinnedBatch};
use glam::{Mat4, Vec3};

use super::batch_scratch::{BATCH_SCRATCH, BatchScratch};
use super::cells::{CullMetrics, PropGroup, cell_flags, decide_object};
use super::lod::LodScale;
use super::model::{load_model, load_tower_model, OccluderKind, Placed, PropModel};
use crate::view_cull::{
    LocalBox, OccluderSource, OcclusionBuffer, OcclusionStats, world_bounds,
};

/// Every model used so far, by name.
#[derive(Default)]
pub struct PropLibrary {
    models: Vec<PropModel>,
    /// Model id of each entry in `models` (same order), so rules can match props by name.
    names: Vec<String>,
    index: HashMap<String, Option<usize>>,
    /// Starting flat LOD index for each model in `models`.
    first_slot: Vec<usize>,
    /// Flat LOD index -> (model index, lod index).
    lod_map: Vec<(usize, usize)>,
}

impl CullMetrics for PropLibrary {
    fn radius(&self, model: usize) -> f32 {
        self.models[model].radius
    }
    fn member_box(&self, p: &Placed) -> (Vec3, Vec3) {
        self.member_box_of(p)
    }
    fn max_range_sq(&self, model: usize) -> f32 {
        self.models[model].max_range_sq
    }
    fn fade_band(&self, model: usize) -> f32 {
        self.models[model].fade_band
    }
    fn ends(&self, model: usize) -> &[f32] {
        &self.models[model].ends
    }
    fn lod_count(&self, model: usize) -> usize {
        self.models[model].ends.len()
    }
    fn casts_shadow(&self, model: usize) -> bool {
        self.models[model].casts_shadow
    }
    fn is_small_prop(&self, model: usize) -> bool {
        self.models[model].is_small_prop
    }
    fn shadow_lod0_only(&self, model: usize) -> bool {
        self.models[model].shadow_lod0_only
    }
    fn sways(&self, model: usize) -> bool {
        self.models[model].sways
    }
}

impl PropLibrary {
    /// Covering box of one placed object. Big solid models (occluders: buildings, tower floors) use
    /// their exact bounds in place, which is much tighter than a radius cube and lets a tower hide
    /// the one behind it (V22-T4). Everything else keeps the radius box (grass and bushes sway).
    pub fn member_box_of(&self, p: &Placed) -> (Vec3, Vec3) {
        let m = &self.models[p.model];
        if m.occluder.is_some() {
            return world_bounds(m.bounds_min, m.bounds_max, &p.matrix);
        }
        let r = Vec3::splat(m.radius);
        (p.centre - r, p.centre + r)
    }
}

impl OccluderSource for PropLibrary {
    /// The solid inner box of a big building or tower floor, shrunk by `occluderShrink`.
    /// Tower floors keep their full height so stacked floors make one solid column.
    fn occluder_box(&self, model: usize) -> Option<LocalBox> {
        let m = &self.models[model];
        let kind = m.occluder?;
        let cfg = crate::view_cull::config();
        let centre = (m.bounds_min + m.bounds_max) * 0.5;
        let mut half = (m.bounds_max - m.bounds_min) * 0.5;
        match kind {
            OccluderKind::Building => half *= cfg.occluder_shrink,
            OccluderKind::TowerFloor => {
                half.x *= cfg.occluder_shrink;
                half.z *= cfg.occluder_shrink;
            }
        }
        Some(LocalBox { centre, half })
    }
}

impl PropLibrary {
    /// The model id of a loaded slot (used to match nearby props by name, V10 S4).
    pub fn model_name(&self, slot: usize) -> Option<&str> {
        self.names.get(slot).map(String::as_str)
    }

    /// Slots of the loaded models whose name passes `pick` (R76: lamps and wrecks, for a per-frame filter).
    pub fn slots_where(&self, pick: impl Fn(&str) -> bool) -> Vec<usize> {
        self.index.iter().filter_map(|(name, slot)| slot.filter(|_| pick(name))).collect()
    }

    /// The model's slot, loading it from the pack the first time. None if the pack does not have it.
    pub fn get(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, id: &str, building: bool) -> Option<usize> {
        if let Some(slot) = self.index.get(id) {
            return *slot;
        }
        let model = load_model(device, pack, id, building);
        self.insert_model(id, model)
    }

    /// Loads a tower part model with a custom LOD0 switch distance and visibility range.
    /// Only LOD0 casts a sun shadow.
    pub fn get_tower(
        &mut self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        id: &str,
        lod0_distance: f32,
        range: f32,
    ) -> Option<usize> {
        if let Some(slot) = self.index.get(id) {
            return *slot;
        }
        let model = load_tower_model(device, pack, id, lod0_distance, range);
        self.insert_model(id, model)
    }

    fn insert_model(&mut self, id: &str, model: Option<PropModel>) -> Option<usize> {
        let slot = model.map(|m| {
            let model_idx = self.models.len();
            let start = self.lod_map.len();
            self.first_slot.push(start);
            for lod_idx in 0..m.ends.len() {
                self.lod_map.push((model_idx, lod_idx));
            }
            self.models.push(m);
            self.names.push(id.to_string());
            model_idx
        });
        if slot.is_none() {
            log::warn!("model {id} is not in the pack");
        }
        self.index.insert(id.to_string(), slot);
        slot
    }

    /// Places model `slot` at `position`, turned by `yaw`, scaled by `scale` (Godot's Basis.FromEuler(0, yaw, 0).Scaled).
    pub fn place(&self, slot: usize, position: Vec3, yaw: f32, scale: f32) -> Placed {
        let m = &self.models[slot];
        let matrix = Mat4::from_translation(position) * Mat4::from_rotation_y(yaw) * Mat4::from_scale(Vec3::splat(scale));
        Placed { model: slot, matrix, centre: position + Vec3::Y * m.center_y * scale }
    }

    /// This frame's batches for the camera and for the sun shadow (one per model and LOD that has instances).
    /// Cells outside the view are skipped whole; every surviving object keeps the exact old tests.
    #[allow(clippy::too_many_arguments)]
    pub fn batches<'a>(
        &'a self,
        groups: impl Iterator<Item = PropGroup<'a>>,
        camera: &Camera,
        aspect: f32,
        shadow_distance: f32,
        sun_frustum: Option<&Frustum>,
        occlusion: Option<&OcclusionBuffer>,
        occluded: &mut OcclusionStats,
        lod_scale: LodScale,
    ) -> (Vec<SkinnedBatch<'a>>, Vec<SkinnedBatch<'a>>) {
        let frustum = Frustum::from_view_proj(&camera.view_proj(aspect));
        *occluded = OcclusionStats::default(); // per frame (the stats show this frame only)
        let lod_count = self.lod_map.len();
        BATCH_SCRATCH.with(|cell| {
            let mut scratch = cell.borrow_mut();
            let scratch = &mut *scratch;
            scratch.main.resize_with(lod_count, Vec::new);
            scratch.shadow.resize_with(lod_count, Vec::new);
            scratch.last_main_len.resize(lod_count, 0);
            scratch.last_shadow_len.resize(lod_count, 0);
            for v in &mut scratch.main {
                v.clear();
            }
            for v in &mut scratch.shadow {
                v.clear();
            }

            for group in groups {
                match group {
                    PropGroup::One(p) => self.push_draw(
                        scratch, p, camera.position, &frustum, sun_frustum, shadow_distance, true, true,
                        occlusion, occluded, lod_scale,
                    ),
                    PropGroup::Cell { cell, indices, placed } => {
                        let (mut want_main, want_shadow) = cell_flags(
                            cell,
                            camera.position,
                            &frustum,
                            sun_frustum,
                            shadow_distance,
                            lod_scale.range,
                        );
                        if want_main
                            && let Some(occ) = occlusion
                            && occ.hides_aabb(cell.min, cell.max)
                        {
                            want_main = false;
                            occluded.cells += 1;
                            occluded.objects += cell.len;
                        }
                        if !want_main && !want_shadow {
                            continue;
                        }
                        for &i in indices {
                            self.push_draw(
                                scratch,
                                &placed[i as usize],
                                camera.position,
                                &frustum,
                                sun_frustum,
                                shadow_distance,
                                want_main,
                                want_shadow,
                                occlusion,
                                occluded,
                                lod_scale,
                            );
                        }
                    }
                }
            }

            let main_count = scratch.main.iter().filter(|v| !v.is_empty()).count();
            let shadow_count = scratch.shadow.iter().filter(|v| !v.is_empty()).count();
            let mut main_batches = Vec::with_capacity(main_count);
            let mut shadow_batches = Vec::with_capacity(shadow_count);

            for (i, &(model_idx, lod_idx)) in self.lod_map.iter().enumerate() {
                let (mesh, lod) = self.models[model_idx].level(lod_idx);
                if !scratch.main[i].is_empty() {
                    let instances = std::mem::take(&mut scratch.main[i]);
                    scratch.last_main_len[i] = instances.len();
                    main_batches.push(SkinnedBatch { lod, mesh, instances });
                } else {
                    scratch.last_main_len[i] = 0;
                    if scratch.main[i].capacity() > 0 {
                        let v = std::mem::take(&mut scratch.main[i]);
                        scratch.recycle_vec(v);
                    }
                }
                if !scratch.shadow[i].is_empty() {
                    let instances = std::mem::take(&mut scratch.shadow[i]);
                    scratch.last_shadow_len[i] = instances.len();
                    shadow_batches.push(SkinnedBatch { lod, mesh, instances });
                } else {
                    scratch.last_shadow_len[i] = 0;
                    if scratch.shadow[i].capacity() > 0 {
                        let v = std::mem::take(&mut scratch.shadow[i]);
                        scratch.recycle_vec(v);
                    }
                }
            }

            (main_batches, shadow_batches)
        })
    }

    /// Applies one object's draw decision to the batch scratch (the old push code).
    #[allow(clippy::too_many_arguments)]
    fn push_draw(
        &self,
        scratch: &mut BatchScratch,
        p: &Placed,
        camera_pos: Vec3,
        frustum: &Frustum,
        sun_frustum: Option<&Frustum>,
        shadow_distance: f32,
        want_main: bool,
        want_shadow: bool,
        occlusion: Option<&OcclusionBuffer>,
        occluded: &mut OcclusionStats,
        lod_scale: LodScale,
    ) {
        let Some(mut d) = decide_object(
            p, self, camera_pos, frustum, sun_frustum, shadow_distance, want_main, want_shadow, lod_scale,
        ) else {
            return;
        };
        // Big masses only (buildings, tower floors): small props stay as cheap as before.
        if want_main
            && d.main_len > 0
            && let Some(occ) = occlusion
            && self.occluder_box(p.model).is_some()
        {
            let (min, max) = self.member_box_of(p);
            if occ.hides_aabb(min, max) {
                d.main_len = 0;
                occluded.objects += 1;
            }
        }
        let base_slot = self.first_slot[p.model];
        for &(lod, fade, complementary) in &d.main[..d.main_len] {
            let slot = base_slot + lod;
            if scratch.main[slot].is_empty() && scratch.main[slot].capacity() == 0 {
                let last_len = scratch.last_main_len[slot];
                let v = scratch.take_vec(last_len);
                scratch.main[slot] = v;
            }
            scratch.main[slot].push(SkinInstance::with_fade(p.matrix, 0, fade, complementary).with_sway(d.sway));
        }
        if let Some(shadow_lod) = d.shadow {
            let slot = base_slot + shadow_lod;
            if scratch.shadow[slot].is_empty() && scratch.shadow[slot].capacity() == 0 {
                let last_len = scratch.last_shadow_len[slot];
                let v = scratch.take_vec(last_len);
                scratch.shadow[slot] = v;
            }
            scratch.shadow[slot].push(SkinInstance::new(p.matrix, 0).with_sway(d.sway));
        }
    }
}
