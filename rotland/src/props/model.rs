//! One loaded prop model (its LOD meshes and distances), and the placed copy of it.

use engine::render::GpuMesh;
use glam::{Mat4, Vec3};

use super::lod::FADE;
use crate::view_cull::occluder_names;
use super::rules::{casts_shadow, is_ground, range_for};

const TREE_PERF_LOD1: f32 = 35.0; // new: PERF R34
const TREE_PERF_LOD2: f32 = 75.0; // new: PERF R34
/// Buildings stay visible to the fog line.
const BUILDING: f32 = 220.0; // godot: ScatterConfig.cs
/// Buildings switch to their simple model here (was the bush distance, 28 m, which popped up close).
const BUILDING_LOD1: f32 = 70.0; // new: PERF R30.5
/// Automatic far levels start at this many model radii from the camera (simplify error there: about 2 pixels).
const AUTO_LOD_RADII: [f32; 2] = [8.0, 20.0]; // new: DECISIONS 2026-12-17 (v3.2)
const BUSH_LOD1: f32 = 28.0; // data: scatter.json visibility.bushLod1

pub struct PropModel {
    /// Full detail, then the hand-made simpler versions. A model without any has one mesh that holds
    /// automatic far levels inside it (v3.2, see `level`).
    pub(super) lods: Vec<GpuMesh>,
    /// Where each LOD stops being used (the last one is the visibility range).
    pub(super) ends: Vec<f32>,
    /// Squared maximum visibility range for fast early-out before sqrt.
    pub(super) max_range_sq: f32, // new: PERF R34
    /// Dither cross-fade band width (0.0 disables dither-fade so the fast non-discard pipeline is used).
    pub(super) fade_band: f32,
    pub(super) casts_shadow: bool,
    pub(super) is_small_prop: bool, // new: PERF R34
    pub(super) shadow_lod0_only: bool,
    pub(super) radius: f32,
    /// Local bounds of the model (for inner occluder boxes).
    pub(super) bounds_min: Vec3,
    pub(super) bounds_max: Vec3,
    /// Whether this model is a solid mass usable as an occluder, and which kind.
    pub(super) occluder: Option<OccluderKind>,
    /// Height of the model's middle above its origin (origins sit on the ground).
    pub(super) center_y: f32,
    /// Sways in the wind (R75): grass, bushes, leaves. Trunks, buildings and rocks stay still.
    pub(super) sways: bool,
}

impl PropModel {
    /// The mesh and the level inside it that draw LOD `lod`.
    pub(super) fn level(&self, lod: usize) -> (&GpuMesh, u8) {
        match self.lods.as_slice() {
            [only] => (only, lod as u8),
            many => (&many[lod], 0),
        }
    }
}

/// Switch distances of a model with `levels` automatic levels: the bigger the model, the farther it
/// stays detailed. The last entry is the visibility range.
fn auto_ends(levels: usize, radius: f32, range: f32) -> Vec<f32> {
    let switches = AUTO_LOD_RADII.iter().take(levels.saturating_sub(1)).map(|k| (radius * k).min(range));
    switches.chain([range]).collect()
}

/// What kind of solid mass a model is, for building its inner occluder box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OccluderKind {
    /// A building: shrink the whole bounds box.
    Building,
    /// A tower floor: shrink sideways only, so stacked floors form one solid column.
    TowerFloor,
}

/// One placed model: which model, its world matrix, and the centre of its bounds.
#[derive(Clone, Copy)]
pub struct Placed {
    pub model: usize,
    pub matrix: Mat4,
    pub centre: Vec3,
}

/// Close-up-only models (`rangeCaps` in data/view_culling.json, matched by name prefix) get a short
/// draw range: every LOD switch and the visibility range are clamped to the cap.
fn cap_range(id: &str, ends: Vec<f32>, range: f32) -> (Vec<f32>, f32) {
    match range_caps().iter().find(|(prefix, _)| id.starts_with(prefix.as_str())) {
        Some(&(_, cap)) if cap < range => (ends.into_iter().map(|e| e.min(cap)).collect(), cap),
        _ => (ends, range),
    }
}

fn range_caps() -> &'static [(String, f32)] {
    static CAPS: std::sync::OnceLock<Vec<(String, f32)>> = std::sync::OnceLock::new();
    CAPS.get_or_init(|| {
        let path = paths::repo_path("data/view_culling.json");
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let json: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
        json.get("rangeCaps")
            .and_then(|v| v.as_object())
            .map(|m| m.iter().filter_map(|(k, v)| Some((k.clone(), v.as_f64()? as f32))).collect())
            .unwrap_or_default()
    })
}

pub(super) fn load_model(device: &wgpu::Device, pack: &pack::ModelPack, id: &str, building: bool) -> Option<PropModel> {
    let full = pack.find(id)?;
    let mut lods = vec![GpuMesh::new(device, id, &full.vertices)];
    for k in 1..=2 {
        if let Some(m) = pack.find(&format!("{id}_lod{k}")) {
            lods.push(GpuMesh::new(device, id, &m.vertices));
        }
    }
    if lods.len() == 1 {
        lods = vec![GpuMesh::new_prop(device, id, &full.vertices)];
    }
    let radius = (Vec3::from(full.bounds_max) - Vec3::from(full.bounds_min)).length() * 0.5 * 1.4;
    let range = if building { BUILDING } else { range_for(id) };
    let ends = match lods.len() {
        3 => vec![TREE_PERF_LOD1, TREE_PERF_LOD2, range],
        2 if building => vec![BUILDING_LOD1, range],
        2 => vec![BUSH_LOD1, range],
        _ => auto_ends(lods[0].lods.len(), radius, range),
    };
    let (ends, range) = cap_range(id, ends, range);
    let max_range_sq = range * range;
    let is_small_prop = !building && lods.len() < 3;
    let fade_band = if !building && is_ground(id) { 0.0 } else { FADE.min(ends[0]) }; // new: PERF R30.5
    let center_y = (full.bounds_min[1] + full.bounds_max[1]) * 0.5;
    Some(PropModel {
        lods,
        ends,
        max_range_sq,
        fade_band,
        casts_shadow: building || casts_shadow(id),
        is_small_prop,
        shadow_lod0_only: false,
        radius,
        bounds_min: Vec3::from(full.bounds_min),
        bounds_max: Vec3::from(full.bounds_max),
        occluder: (building && occluder_names().allows(id)).then_some(OccluderKind::Building),
        center_y,
        sways: !building && rotland_ui::wind::cached().sways(id),
    })
}

pub(super) fn load_tower_model(
    device: &wgpu::Device,
    pack: &pack::ModelPack,
    id: &str,
    lod0_distance: f32,
    range: f32,
) -> Option<PropModel> {
    let full = pack.find(id)?;
    let mut lods = vec![GpuMesh::new(device, id, &full.vertices)];
    if let Some(m) = pack.find(&format!("{id}_lod1")) {
        lods.push(GpuMesh::new(device, id, &m.vertices));
    }
    let ends = match lods.len() {
        2 => vec![lod0_distance, range],
        _ => vec![range],
    };
    let (ends, range) = cap_range(id, ends, range);
    let radius = (Vec3::from(full.bounds_max) - Vec3::from(full.bounds_min)).length() * 0.5 * 1.4;
    let center_y = (full.bounds_min[1] + full.bounds_max[1]) * 0.5;
    Some(PropModel {
        lods,
        ends,
        max_range_sq: range * range,
        fade_band: FADE,
        casts_shadow: true,
        is_small_prop: false,
        shadow_lod0_only: true,
        radius,
        bounds_min: Vec3::from(full.bounds_min),
        bounds_max: Vec3::from(full.bounds_max),
        // Solid storey modules only (V22-T4 allow-list); the lobby base and interiors never occlude.
        occluder: occluder_names().allows(id).then_some(OccluderKind::TowerFloor),
        center_y,
        sways: false,
    })
}

#[cfg(test)]
mod cap_tests {
    use super::*;

    #[test]
    fn automatic_levels_switch_by_size_and_never_past_the_range() {
        assert_eq!(auto_ends(1, 2.0, 120.0), vec![120.0]);
        assert_eq!(auto_ends(3, 2.0, 120.0), vec![16.0, 40.0, 120.0]);
        assert_eq!(auto_ends(3, 10.0, 120.0), vec![80.0, 120.0, 120.0]);
    }

    #[test]
    fn lobby_and_subway_models_get_a_short_range_others_do_not() {
        let (ends, range) = cap_range("lobby_bench", vec![40.0, 150.0], 150.0);
        assert!(range <= 30.0 && ends.iter().all(|&e| e <= range));
        let (_, range) = cap_range("subway_tunnel_segment", vec![150.0], 150.0);
        assert!(range <= 40.0);
        assert_eq!(cap_range("tree_pine_01", vec![30.0, 150.0], 150.0), (vec![30.0, 150.0], 150.0));
    }
}
