//! Rendering and animation matrix pose generation for live zombies.

use engine::render::{SkinInstance, SkinnedBatch};
use game::zombie::AnimClip;
use glam::{Mat4, Vec3};

use crate::character_lod::{self, casts_shadow, group_by_lod};

use super::combat_glue::zombie_flash_level;
use super::gore_state::GoreDraws;
use super::types::resolved_clip_name;
use super::Zombies;

pub(super) const DIE_HOLD_EPSILON: f32 = 0.01; // new: DECISIONS 2026-11-24

impl Zombies {
    /// Adds every zombie's skin matrices to `bones`. Returns the main-view batches (per look, split
    /// into detail levels by distance) and the sun-shadow batches (near zombies only, shadow level).
    /// `gore` gets the wound marks, stumps and flying pieces for this frame (R87).
    /// `lod_scale` multiplies the level and shadow distances (graphics preset, V22-T3).
    pub fn pose(&self, camera: Vec3, bones: &mut Vec<Mat4>, gore: &mut GoreDraws, lod_scale: f32) -> (Vec<SkinnedBatch<'_>>, Vec<SkinnedBatch<'_>>) {
        // Each instance with its distance to the camera (zombies pick their level from it).
        let mut per_look: Vec<Vec<(SkinInstance, f32)>> = vec![Vec::new(); self.looks.len()];
        let max_blend_dist_sq =
            self.anim_cfg.blend_max_distance * self.anim_cfg.blend_max_distance;
        for z in &self.list {
            let look = &self.looks[z.look];
            let dist = z.position.distance(camera);
            // R86: a ragdoll (live or frozen) draws its bones' world matrices, sunk by its death time.
            if let Some(globals) = self.ragdolls.pose(z.id) {
                let base = bones.len();
                bones.resize(base + look.rig.joint_count(), Mat4::IDENTITY);
                let sink = self.ragdolls.sink(z.dead_for);
                let lift = Mat4::from_translation(Vec3::new(0.0, -sink, 0.0));
                let adjusted: Vec<Mat4> = globals.iter().map(|g| lift * *g).collect();
                look.rig.skin_from_globals(&adjusted, &mut bones[base..]);
                let yaw_only = Mat4::from_rotation_y(z.yaw);
                self.gore_pose(z.id, Mat4::IDENTITY, yaw_only, &mut bones[base..], gore);
                let flash = zombie_flash_level(z.hit_flash_timer, self.hit_flash_duration);
                per_look[z.look].push((SkinInstance::new(Mat4::IDENTITY, base as u32).with_hit_flash(flash), dist));
                continue;
            }
            let name = resolved_clip_name(z, look);
            let Some(clip) = look.clip(name).or_else(|| look.clip("idle")) else {
                continue;
            };
            let t = if z.anim == AnimClip::Die {
                z.fade.time().min(clip.duration - DIE_HOLD_EPSILON).max(0.0)
            } else {
                z.fade.time()
            };
            let base = bones.len();
            bones.resize(base + look.rig.joint_count(), Mat4::IDENTITY);
            if z.position.distance_squared(camera) <= max_blend_dist_sq
                && let Some((prev_key, prev_t, weight)) = z.fade.blend()
                && let Some(prev_clip) = look.clip_by_key(prev_key)
            {
                look.rig
                    .sample_blend(prev_clip, prev_t, clip, t, weight, &mut bones[base..]);
            } else {
                look.rig.sample(clip, t, &mut bones[base..]);
            }
            let model = Mat4::from_translation(z.position + z.shove.pos)
                * Mat4::from_rotation_y(z.yaw)
                * Mat4::from_scale(Vec3::splat(look.scale));
            self.gore_pose(z.id, model, model, &mut bones[base..], gore);
            let flash = zombie_flash_level(z.hit_flash_timer, self.hit_flash_duration);
            per_look[z.look].push((SkinInstance::new(model, base as u32).with_hit_flash(flash), dist));
        }
        self.gore_pose_loose(gore);
        // V10 Z1: acid puddles as flat ground discs (radius 1 mesh scaled to each puddle).
        for p in self.acid.active() {
            gore.acid.push(
                Mat4::from_translation(p.pos + Vec3::Y * 0.02)
                    * Mat4::from_scale(Vec3::new(p.radius, 1.0, p.radius)),
            );
        }
        let cfg = &character_lod::config().scaled(lod_scale);
        let (mut main, mut shadow) = (Vec::new(), Vec::new());
        for (items, look) in per_look.into_iter().zip(&self.looks) {
            if items.is_empty() {
                continue;
            }
            // The eyes reuse the body's instances, so they follow the same skin matrices and level (R61-11).
            let shadow_items: Vec<SkinInstance> =
                items.iter().filter(|(_, d)| casts_shadow(*d, cfg)).map(|(inst, _)| *inst).collect();
            if !shadow_items.is_empty() {
                let lod = cfg.shadow_lod;
                shadow.push(SkinnedBatch::new(&look.mesh, shadow_items.clone()).with_lod(lod));
                if let Some(eyes) = &look.eyes {
                    shadow.push(SkinnedBatch::new(eyes, shadow_items).with_lod(lod));
                }
            }
            for (lod, group) in group_by_lod(items, cfg).into_iter().enumerate() {
                if group.is_empty() {
                    continue;
                }
                let lod = lod as u8;
                main.push(SkinnedBatch::new(&look.mesh, group.clone()).with_lod(lod));
                if let Some(eyes) = &look.eyes {
                    main.push(SkinnedBatch::new(eyes, group).with_lod(lod));
                }
            }
        }
        (main, shadow)
    }

    /// Poses distant marching horde stand-ins (V3 W5) using the walker far-LOD mesh and shared walk phases.
    pub fn pose_far_standins(
        &self,
        standins: &[crate::war_hordes::FarStandin],
        bones: &mut Vec<Mat4>,
    ) -> Option<SkinnedBatch<'_>> {
        if standins.is_empty() {
            return None;
        }
        let look = self
            .looks
            .iter()
            .find(|l| l.name == "zombie_01")
            .or_else(|| self.looks.first())?;
        let clip = look
            .clip("zombie_shamble")
            .or_else(|| look.clip("zombie_lurch"))
            .or_else(|| look.clip("walk"))
            .or_else(|| look.clips.first())?;
        let joints = look.rig.joint_count();
        let mut phase_bases = [0u32; crate::war_hordes::path::PHASE_BUCKETS];
        let t_now = self.game_time as f32;
        let dur = clip.duration.max(0.01);
        let phase_count = phase_bases.len();
        for (k, slot) in phase_bases.iter_mut().enumerate() {
            let base = bones.len();
            bones.resize(base + joints, Mat4::IDENTITY);
            let t = (t_now + (k as f32 / phase_count as f32) * dur).rem_euclid(dur);
            look.rig.sample(clip, t, &mut bones[base..]);
            *slot = base as u32;
        }
        let mut instances = Vec::with_capacity(standins.len());
        for s in standins {
            let model = Mat4::from_translation(s.position)
                * Mat4::from_rotation_y(s.yaw)
                * Mat4::from_scale(Vec3::splat(look.scale));
            let bone_base = phase_bases[s.phase_slot % phase_bases.len()];
            let inst = if s.fade < 1.0 {
                SkinInstance::with_fade(model, bone_base, s.fade, false)
            } else {
                SkinInstance::new(model, bone_base)
            };
            instances.push(inst);
        }
        Some(SkinnedBatch::new(&look.mesh, instances).with_lod(2))
    }
}
