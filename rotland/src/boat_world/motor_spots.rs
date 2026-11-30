//! Where the motor boat lies: the wreck on the island beach, the float spot beside the island,
//! the height of the beach under the wreck, and when the player has found the boat. Pure functions.

use game::boats::{BoatConfig, MotorConfig, hull_hits_dock};
use glam::Vec2;
use world::LakeLayout;

/// The wreck sits this far inland from the waterline (LEAD FIXES: `point_out(dock0.end, -1.5)`).
// new: DECISIONS 2026-11-30 (R50-06a wreck spot 1.5 m inland on the beach)
const WRECK_INLAND_M: f32 = 1.5;
/// The float spot starts this far out from the waterline (LEAD FIXES: `point_out(dock0.end, 6.0)`).
// new: DECISIONS 2026-11-30 (R50-06a float spot 6 m off the beach)
const FLOAT_OUT_M: f32 = 6.0;
/// While the hull does not fit, the float spot moves out by this much.
// new: DECISIONS 2026-11-30 (R50-06a search step for the float spot)
const FLOAT_STEP_M: f32 = 1.0;
/// The float spot never moves out further than this.
// new: DECISIONS 2026-11-30 (R50-06a search limit for the float spot)
const FLOAT_MAX_OUT_M: f32 = 30.0;
/// Water depth under the hull centre at the float spot, so the keel clears the lake bed.
// new: DECISIONS 2026-11-30 (R50-06a: the motor boat needs about half a metre of water)
const FLOAT_CENTRE_DEPTH_M: f32 = 0.5;

/// The point the island spots are measured toward: dock 0's end (or +Y when there is no dock).
fn dock_toward(lake: &LakeLayout, centre: Vec2) -> Vec2 {
    lake.docks.first().map(|d| d.end).unwrap_or(centre + Vec2::Y)
}

/// Unit direction from the island centre out to the water on the dock side.
fn water_dir(centre: Vec2, toward: Vec2) -> Vec2 {
    (toward - centre).try_normalize().unwrap_or(Vec2::Y)
}

/// The yaw that makes the bow point along `dir` (AGENTS rule 7: forward is (-sin yaw, -cos yaw)).
pub fn yaw_facing(dir: Vec2) -> f32 {
    (-dir.x).atan2(-dir.y)
}

/// The wreck's spot and yaw (bow out to the water). `None` when the lake has no island.
pub fn island_beach_spot(lake: &LakeLayout) -> Option<(Vec2, f32)> {
    let island = lake.island.as_ref()?;
    let toward = dock_toward(lake, island.centre);
    let pos = island.point_out(toward, -WRECK_INLAND_M);
    let yaw = yaw_facing(water_dir(island.centre, toward));
    Some((pos, yaw))
}

/// The repaired boat's float spot and yaw: outside the island, in water deep enough for the whole
/// hull. Moves further out until the hull fits (or the search limit). `None` without an island.
pub fn island_float_spot(lake: &LakeLayout, hull: &BoatConfig) -> Option<(Vec2, f32)> {
    let island = lake.island.as_ref()?;
    let toward = dock_toward(lake, island.centre);
    let yaw = yaw_facing(water_dir(island.centre, toward));
    let mut out = FLOAT_OUT_M;
    loop {
        let pos = island.point_out(toward, out);
        if out >= FLOAT_MAX_OUT_M || float_fits(lake, pos, yaw, hull) {
            return Some((pos, yaw));
        }
        out += FLOAT_STEP_M;
    }
}

/// True when the hull centred on `pos` (facing `yaw`) sits in water it can float in, off the docks.
fn float_fits(lake: &LakeLayout, pos: Vec2, yaw: f32, hull: &BoatConfig) -> bool {
    if lake.depth_at(pos) < FLOAT_CENTRE_DEPTH_M || hull_hits_dock(lake, pos, hull) {
        return false;
    }
    let fwd = Vec2::new(-yaw.sin(), -yaw.cos());
    let right = Vec2::new(-fwd.y, fwd.x);
    let signs = [1.0f32, -1.0];
    signs.iter().all(|&f| {
        signs.iter().all(|&r| {
            let corner = pos
                + fwd * (f * hull.hull_half_length_m)
                + right * (r * hull.hull_half_width_m);
            lake.depth_at(corner) >= hull.min_water_depth_m && !hull_hits_dock(lake, corner, hull)
        })
    })
}

/// Height of the ground under a point (the island beach, or the water level in the water).
pub fn ground_y(lake: &LakeLayout, pos: Vec2) -> f32 {
    lake.island
        .as_ref()
        .and_then(|i| i.ground_height(pos, lake.water_level))
        .unwrap_or(lake.water_level)
}

/// True once the player has been within `foundRadiusM` of the motor boat (or it was found before).
pub fn found_now(player: Vec2, boat: Vec2, found: bool, cfg: &MotorConfig) -> bool {
    found || player.distance(boat) <= cfg.found_radius_m
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::boats::BoatConfig;

    fn seed_world() -> world::WorldGenerator {
        world::WorldGenerator::from_data_dir(42, paths::repo_path("data")).unwrap()
    }

    #[test]
    fn motor_world_wreck_spot_is_on_the_beach_not_in_water() {
        let wgen = seed_world();
        let lake = wgen.lake().unwrap();
        let (pos, _) = island_beach_spot(lake).expect("seed 42 has an island");
        let island = lake.island.as_ref().unwrap();
        assert!(island.shore_distance(pos) > 0.0, "wreck spot must be on the island land");
        assert_eq!(lake.depth_at(pos), 0.0, "wreck spot must be dry");
        assert!(ground_y(lake, pos) > lake.water_level, "wreck must stand on the beach ground");
    }

    #[test]
    fn motor_world_float_spot_is_in_water_next_to_the_island() {
        let wgen = seed_world();
        let lake = wgen.lake().unwrap();
        let hull = BoatConfig::default();
        let (pos, _) = island_float_spot(lake, &hull).expect("seed 42 has an island");
        let island = lake.island.as_ref().unwrap();
        assert!(lake.depth_at(pos) >= FLOAT_CENTRE_DEPTH_M, "float spot must be in deep enough water");
        let gap = pos.distance(island.centre) - island.ground_radius;
        assert!(gap <= 10.0, "float spot must be within 10 m of the island edge, was {gap}");
    }

    #[test]
    fn motor_world_no_island_gives_no_spots() {
        let wgen = seed_world();
        let mut lake = wgen.lake().unwrap().clone();
        lake.island = None;
        assert_eq!(island_beach_spot(&lake), None);
        assert_eq!(island_float_spot(&lake, &BoatConfig::default()), None);
    }

    #[test]
    fn motor_world_yaw_faces_the_bow_along_the_direction() {
        // AGENTS rule 7: yaw forward is (-sin yaw, -cos yaw); facing east is -PI/2
        assert!((yaw_facing(Vec2::X) + std::f32::consts::FRAC_PI_2).abs() < 1e-5);
        assert!(yaw_facing(Vec2::NEG_Y).abs() < 1e-5);
    }

    #[test]
    fn motor_world_found_only_within_the_radius() {
        let cfg = MotorConfig::default();
        let boat = Vec2::new(10.0, 10.0);
        let near = boat + Vec2::new(cfg.found_radius_m - 0.5, 0.0);
        let far = boat + Vec2::new(cfg.found_radius_m + 0.5, 0.0);
        assert!(!found_now(far, boat, false, &cfg), "not found from outside the radius");
        assert!(found_now(near, boat, false, &cfg), "found from inside the radius");
        assert!(found_now(far, boat, true, &cfg), "once found, stays found");
    }
}
