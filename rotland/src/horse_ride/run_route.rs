//! Steering and gait choice for the `--horse=ride` run (R52-07c), plus the world lookups its stats
//! need. Test only.

use glam::{Vec2, Vec3};

use super::motion::{terrain_blocked, water_depth};
use super::route_plan::{Terrain, plan_route};
use game::horses::ride::RideConfig;
use game::horses::ride::Gait;

/// The run's keys for one frame: what to hold, not what was pressed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Steer {
    pub turn_left: bool,
    pub turn_right: bool,
}

/// Sets the turn keys so the horse faces `target` plus `offset_rad` (a positive offset is a left
/// turn). Turning left raises the yaw, so a positive angle to the target is a left turn (A).
pub fn steer(pos: Vec3, yaw: f32, target: Vec2, offset_rad: f32, dead_rad: f32) -> Steer {
    let to = Vec2::new(target.x - pos.x, target.y - pos.z);
    if to.length_squared() < 1e-6 {
        return Steer::default();
    }
    let want = (-to.x).atan2(-to.y) + offset_rad;
    let diff = wrap_angle(want - yaw);
    Steer { turn_left: diff > dead_rad, turn_right: diff < -dead_rad }
}

/// The gait the route asks for, from the stamina and the gait it is in now. Walk while the
/// stamina is below `walk_below` (to recover). Gallop from `gallop_at`, and keep galloping
/// while the stamina lasts. Trot otherwise. Returns (sprint, walk).
pub fn route_keys(stamina: f32, now: Gait, walk_below: f32, gallop_at: f32) -> (bool, bool) {
    if stamina < walk_below {
        return (false, true);
    }
    let gallop = stamina >= gallop_at || now == Gait::Gallop;
    (gallop, false)
}

/// An angle in -PI..PI.
pub fn wrap_angle(a: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let mut x = (a + std::f32::consts::PI).rem_euclid(tau);
    x -= std::f32::consts::PI;
    x
}

/// The building and water state at a horse position, for the stats: (indoors, standing in water
/// deeper than `wade_m`). Shallower water is the horse wading, which the run allows.
pub fn wet_state(wgen: &world::WorldGenerator, pos: Vec3, wade_m: f32) -> (bool, bool) {
    let ground = wgen.height(pos.x, pos.z);
    let indoors = wgen.indoors(pos.x, pos.z);
    (indoors, water_depth(wgen, pos.x, pos.z, ground) > wade_m)
}

/// The run's route from `from` to `to` over the ridden horse's terrain rules (R52-11).
pub fn plan_for(wgen: &world::WorldGenerator, from: Vec2, to: Vec2, cfg: &RideConfig) -> Option<Vec<Vec2>> {
    let ground = |p: Vec2| wgen.height(p.x, p.y);
    let blocked = |p: Vec2| terrain_blocked(wgen, p, ground(p), cfg.shallow_max_depth_m);
    let terrain = Terrain { blocked: &blocked, ground: &ground };
    plan_route(from, to, cfg.max_slope_deg, &terrain)
}

/// The nearest town centre to `from` (the run's goal), if the world has any towns.
pub fn nearest_town(wgen: &world::WorldGenerator, from: Vec2) -> Option<Vec2> {
    wgen.towns()
        .iter()
        .map(|t| t.center)
        .min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)))
}

/// The dead zone for steering, in radians, from the config.
pub fn dead_rad(cfg: &RideConfig) -> f32 {
    cfg.run.steer_dead_deg.to_radians()
}
