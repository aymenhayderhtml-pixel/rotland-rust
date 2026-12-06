//! Rendering and animation matrix pose generation for live zombies.

use engine::render::{SkinInstance, SkinnedBatch};
use game::zombie::AnimClip;
use glam::{Mat4, Vec3};

use super::combat_glue::zombie_flash_level;
use super::gore_state::GoreDraws;
use super::types::resolved_clip_name;
use super::Zombies;

pub(super) const DIE_HOLD_EPSILON: f32 = 0.01; // new: DECISIONS 2026-11-24

impl Zombies {
    /// Adds every zombie's skin matrices to `bones` and returns one instanced batch per look.
    /// `gore` gets the wound marks, stumps and flying pieces for this frame (R87).
    pub fn pose(&self, camera: Vec3, bones: &mut Vec<Mat4>, gore: &mut GoreDraws) -> Vec<SkinnedBatch<'_>> {
        let mut per_look: Vec<Vec<SkinInstance>> = vec![Vec::new(); self.looks.len()];
        let max_blend_dist_sq =
            self.anim_cfg.blend_max_distance * self.anim_cfg.blend_max_distance;
        for z in &self.list {
            let look = &self.looks[z.look];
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
                per_look[z.look].push(SkinInstance::new(Mat4::IDENTITY, base as u32).with_hit_flash(flash));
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
            let model = Mat4::from_translation(z.position + z.shove.pos) * Mat4::from_rotation_y(z.yaw);
            self.gore_pose(z.id, model, model, &mut bones[base..], gore);
            let flash = zombie_flash_level(z.hit_flash_timer, self.hit_flash_duration);
            per_look[z.look].push(SkinInstance::new(model, base as u32).with_hit_flash(flash));
        }
        self.gore_pose_loose(gore);
        per_look
            .into_iter()
            .zip(&self.looks)
            .filter(|(v, _)| !v.is_empty())
            .flat_map(|(instances, look)| {
                // The eyes reuse the body's instances, so they follow the same skin matrices (R61-11).
                let eyes = look.eyes.as_ref().map(|mesh| SkinnedBatch {
                    mesh,
                    instances: instances.clone(),
                });
                std::iter::once(SkinnedBatch {
                    mesh: &look.mesh,
                    instances,
                })
                .chain(eyes)
            })
            .collect()
    }
}
