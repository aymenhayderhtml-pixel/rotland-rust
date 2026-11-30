//! The player's water rules for one frame, with the seated rule (R49-06b, R50-06b2). The game calls
//! this from `app::frame_sim_player::step_water`, and the tests call the same function.

use game::riding_water::{seated_water_result, swim_zone_for_seated};
use game::swimming::{evaluate_water, SwimmingConfig, WaterMovementResult};
use glam::Vec3;
use world::LakeZone;

/// The water effects for the player this frame. Seated in any boat the player is dry: no swimming,
/// no drowning, no stamina loss, whatever the water under the boat.
#[allow(clippy::too_many_arguments)]
pub fn water_for_player(
    zone: LakeZone,
    seated: bool,
    position: Vec3,
    water_level: f32,
    stamina: f32,
    on_platform: bool,
    swim_cfg: &SwimmingConfig,
    dt: f32,
) -> WaterMovementResult {
    let zone = swim_zone_for_seated(zone, seated);
    seated_water_result(
        zone,
        seated,
        evaluate_water(position, zone, water_level, stamina, on_platform, swim_cfg, dt),
    )
}
