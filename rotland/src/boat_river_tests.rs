//! The river boat on the REAL `mire_creek` stretch (seed 42, `data/`): floating, rowing both ways,
//! the bank and end stops, getting in and out, seated water rules, saves and cost (R50-08).

use game::boats::{river_hull_fits, BoatConfig};
use game::yaw_facing;
use glam::Vec2;
use world::WorldGenerator;

use crate::boat_river::{reach_for_world, river_water, RiverReach};
use crate::boat_world::BoatWorld;

mod exit_tests;
mod misc_tests;
mod rider_tests;
mod rowing_tests;
mod save_tests;
mod stretch_tests;

const DT: f32 = 1.0 / 30.0;

fn world() -> WorldGenerator {
    game::load_world_generator(42, paths::repo_path("data")).expect("seed 42 world")
}

/// The world, the river reach, and a `BoatWorld` with the river boat added.
fn setup() -> (WorldGenerator, BoatWorld, RiverReach) {
    let wgen = world();
    let reach = reach_for_world(&wgen).expect("mire_creek is in the world");
    let mut bw = BoatWorld::new(wgen.lake().expect("lake"), None, BoatConfig::default());
    bw.add_river_boat(reach.clone(), &wgen);
    (wgen, bw, reach)
}

/// Downstream yaw (increasing arc) at arc length `s`, and the centre point there.
fn downstream_at(reach: &RiverReach, s: f32) -> (Vec2, f32) {
    let (p, tangent) = reach.point_at_arc(s);
    (p, yaw_facing(tangent))
}

/// Where the river boat is (index in `BoatWorld.boats`), panicking when it is missing.
fn river_idx(bw: &BoatWorld) -> usize {
    bw.river_index().expect("river boat exists")
}

/// The turn input (-1..1) that steers the boat onto the river's centre line, travelling downstream
/// (`travel` = 1) or upstream (`travel` = -1). A player steers with A/D; the tests steer the same way.
fn steer_turn(reach: &RiverReach, boat: &game::boats::Boat, travel: f32) -> f32 {
    let Some(hit) = reach.nearest(boat.pos) else {
        return 0.0;
    };
    let (_, tangent) = reach.point_at_arc(hit.arc);
    let desired = yaw_facing(tangent * travel);
    let mut diff = desired - boat.yaw;
    while diff > std::f32::consts::PI {
        diff -= std::f32::consts::TAU;
    }
    while diff < -std::f32::consts::PI {
        diff += std::f32::consts::TAU;
    }
    (diff * 4.0).clamp(-1.0, 1.0)
}

fn is_fit(wgen: &WorldGenerator, reach: &RiverReach, pos: Vec2, yaw: f32) -> bool {
    let water = river_water(wgen, reach.cfg.min_depth_m);
    let in_stretch = |p: Vec2| reach.in_stretch(p);
    river_hull_fits(pos, yaw, &water, &in_stretch, &BoatConfig::default())
}
