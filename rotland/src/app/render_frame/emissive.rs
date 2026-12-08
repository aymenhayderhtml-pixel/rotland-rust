//! Car lenses and smoke for a 3D frame: the self-lit headlights, taillights, brake and reverse lamps,
//! and the pooled smoke and embers. Non-shadow-casting batches in the main pass.

use glam::Mat4;

use crate::camp::CampUpgradeView;
use crate::car_visuals::{CarEmissiveMeshes, CarSmokeSystem};
use crate::floodlight_glow;

/// Adds the lamp and smoke batches for this frame's cars.
pub(super) fn push_car_emissives<'a>(
    emissives: &'a CarEmissiveMeshes,
    car_draw_states: &[game::CarDrawState],
    smoke: &mut CarSmokeSystem,
    main: &mut Vec<engine::render::SkinnedBatch<'a>>,
) {
        let instance = |matrix: Mat4| engine::render::SkinInstance::new(matrix, 0);
        let mut headlights = Vec::new();
        let mut taillights = Vec::new();
        let mut brakelights = Vec::new();
        let mut reverselights = Vec::new();
        for d in car_draw_states {
            if d.lights_on {
                headlights.push(instance(d.world_matrix));
                if !d.braking {
                    taillights.push(instance(d.world_matrix));
                }
            }
            if d.braking {
                brakelights.push(instance(d.world_matrix));
            }
            if d.reversing {
                reverselights.push(instance(d.world_matrix));
            }
        }
        for (instances, mesh) in [
            (headlights, &emissives.headlights),
            (taillights, &emissives.taillights),
            (brakelights, &emissives.brakelights),
            (reverselights, &emissives.reverselights),
        ] {
            if !instances.is_empty() {
                main.push(engine::render::SkinnedBatch { lod: 0, mesh, instances });
            }
        }
        // Smoke and embers from the pooled system (grow, spin, fade over the puff's life)
        let (light_puffs, dark_puffs, embers) = smoke.instances();
        for (instances, mesh) in [
            (light_puffs, &emissives.smoke_light),
            (dark_puffs, &emissives.smoke_dark),
            (embers, &emissives.ember),
        ] {
            if !instances.is_empty() {
                main.push(engine::render::SkinnedBatch { lod: 0, mesh, instances });
            }
        }
}

/// Adds the self-lit floodlight lenses for the camp's masts (night only). Non-shadow-casting.
pub(super) fn push_floodlight_glow<'a>(view: &'a CampUpgradeView, is_night: bool, main: &mut Vec<engine::render::SkinnedBatch<'a>>) {
    let (Some(mesh), Some(layout)) = (view.floodlight_glow(), view.layout_ref()) else { return };
    let instances: Vec<engine::render::SkinInstance> = floodlight_glow::lens_matrices(view.props(), layout, is_night)
        .into_iter()
        .map(|m| engine::render::SkinInstance::new(m, 0))
        .collect();
    if !instances.is_empty() {
        main.push(engine::render::SkinnedBatch { lod: 0, mesh, instances });
    }
}
