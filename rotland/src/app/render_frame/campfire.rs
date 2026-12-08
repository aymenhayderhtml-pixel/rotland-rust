//! Campfire models for a 3D frame: the placed fire bases (stones and logs) and the lit flames.

use glam::{Mat4, Vec3};

use super::super::state::PlaySide;

/// Adds the campfire bases (main and shadow passes) and the lit flames (main pass).
pub(super) fn push_campfires<'a>(
    meshes: Option<&'a crate::campfire_mesh::CampfireMeshes>,
    play: &PlaySide,
    main: &mut Vec<engine::render::SkinnedBatch<'a>>,
    shadow: &mut Vec<engine::render::SkinnedBatch<'a>>,
) {
    if let (Some(meshes), Some(play_state)) = (meshes, play.play.as_ref()) {
        let fires = play_state.camp.campfires.campfires();
        // The fire's position is lifted 0.4 m above the ground (Godot ROOT_LIFT)
        let ground = |f: &game::Campfire| f.position - Vec3::Y * game::ROOT_LIFT;
        let bases: Vec<_> = fires
            .iter()
            .filter(|f| !f.permanent)
            .map(|f| engine::render::SkinInstance::new(Mat4::from_translation(ground(f)), 0))
            .collect();
        let flames: Vec<_> = fires
            .iter()
            .filter(|f| f.is_lit())
            .map(|f| {
                engine::render::SkinInstance::new(
                    Mat4::from_translation(ground(f))
                        * Mat4::from_scale(f.visuals.flame_scale.max(Vec3::splat(0.2))),
                    0,
                )
            })
            .collect();
        if !bases.is_empty() {
            shadow.push(engine::render::SkinnedBatch {
                lod: 0,
                mesh: &meshes.base,
                instances: bases.clone(),
            });
            main.push(engine::render::SkinnedBatch {
                lod: 0,
                mesh: &meshes.base,
                instances: bases,
            });
        }
        if !flames.is_empty() {
            main.push(engine::render::SkinnedBatch {
                lod: 0,
                mesh: &meshes.flame,
                instances: flames,
            });
        }
    }
}
