//! The app's step for riding, once per frame from `update_actors` (R52-07a): reads the riding keys,
//! runs the mount or dismount timer, and moves the ridden horse and the rider.

use engine::Input;
use game::{InputBindings, Player, Riding};

use super::controls::read as read_controls;
use super::motion::{RideEvent, RideWorld, frame_ride};
use super::run::wet_state;
use glam::Vec3;
use crate::app::state::WorldState;
use crate::horse_view::HorseView;

/// One frame of riding. Does nothing when there is no horse view or no world yet.
pub fn step_frame(
    dt: f32,
    input: &Input,
    keys: &InputBindings,
    world: &WorldState,
    horses: Option<&mut HorseView>,
    riding: &mut Riding,
    player: &mut Player,
) -> RideEvent {
    let (Some(view), Some(wgen)) = (horses, world.world_gen.as_deref()) else {
        return RideEvent::None;
    };
    // A ride picture (test only, R52-07b) holds its gait; the game reads the keys
    let controls = match view.sim.ride_picture {
        Some(p) => super::picture::controls_for(p.gait),
        None => read_controls(input, keys),
    };
    let ground = |x: f32, z: f32| world.height(x, z);
    let w = RideWorld { wgen, physics: &world.physics, ground: &ground };
    let ev = frame_ride(dt, controls, &w, &mut view.sim, riding, player);
    // The scripted run (test only) works out its keys for the next frame from this frame's state
    if let Some(mut run) = view.ride_run.take() {
        let cfg = view.sim.ride_cfg.clone();
        let wade = cfg.shallow_max_depth_m;
        let wet = |p: Vec3| wet_state(wgen, p, wade);
        if let Some(t) = view.sim.tamed.as_ref() {
            let from = glam::Vec2::new(t.position.x, t.position.z);
            run.ensure_route(from, &|a, b| super::run_route::plan_for(wgen, a, b, &cfg));
        }
        run.plan = run.step(dt, &view.sim, riding.horse_id().is_some(), &cfg, &wet);
        view.ride_run = Some(run);
    }
    ev
}
