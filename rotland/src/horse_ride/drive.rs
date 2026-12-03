//! Glue for the `--horse=ride` run (R52-07a): the test setup (a wild horse near the camp is tamed,
//! given a saddle from the bag, and the player stands beside it) and the run's keys each frame.
//! Test only: the real game gives no tamed horse and no saddle.

use engine::Input;
use game::horses::care::{SADDLE_ITEM, pick_name, try_saddle};
use game::Inventory;
use glam::{Vec2, Vec3};

use game::Riding;
use super::motion::flat_right;
use super::mount::RidePhase;
use super::run::RideRun;
use super::run_route::nearest_town;
use crate::app::state::{ActorsState, UiState, WorldState};
use crate::horse_tame_play::nearest_wild;
use crate::horse_view::HorseView;

/// A wild horse this near the player (m) is the one the setup tames.
// new: DECISIONS 2026-12-02 (scripted ride setup search, the same as the --horse=tame pose)
const SETUP_RANGE_M: f32 = 120.0;
/// The setup gives up after this long without a wild horse (s).
// new: DECISIONS 2026-12-02 (scripted ride setup time limit)
const SETUP_WAIT_S: f32 = 30.0;
/// The player stands this far to the horse's right at the setup (m, inside the 2.5 m reach).
// new: DECISIONS 2026-12-02 (scripted ride setup: player beside the horse)
const SIDE_M: f32 = 2.0;

/// Runs the setup while it is pending. Returns where the player stands and the yaw to face the horse,
/// once the setup has placed them.
pub fn place_setup(dt: f32, view: &mut HorseView, player: Vec3, inventory: &mut Inventory, world: &WorldState) -> Option<(Vec3, f32)> {
    let wait = view.ride_pending?;
    let wgen = world.world_gen.as_deref()?;
    let Some((id, _)) = nearest_wild(&view.sim, player, SETUP_RANGE_M) else {
        if wait + dt > SETUP_WAIT_S {
            view.ride_run = Some(RideRun::failed("no wild horse near the camp for the setup"));
            view.ride_pending = None;
        } else {
            view.ride_pending = Some(wait + dt);
        }
        return None;
    };
    view.ride_pending = None;
    let name = pick_name(id, &view.sim.care_cfg);
    if !view.sim.promote_wild(id, name) {
        view.ride_run = Some(RideRun::failed("the setup could not tame the horse"));
        return None;
    }
    inventory.add(SADDLE_ITEM, 1);
    let _ = try_saddle(&mut view.sim.care, inventory);
    let t = view.sim.tamed.as_ref()?;
    let (horse, yaw) = (t.position, t.yaw);
    let side = flat_right(yaw) * SIDE_M;
    let (x, z) = (horse.x + side.x, horse.z + side.z);
    let at = Vec3::new(x, world.height(x, z), z);
    view.ride_run = Some(match nearest_town(wgen, Vec2::new(horse.x, horse.z)) {
        Some(centre) => RideRun::new(centre),
        None => RideRun::failed("the world has no town to ride to"),
    });
    let to_horse = horse - at;
    Some((at, (-to_horse.x).atan2(-to_horse.z)))
}

/// After the setup of a ride picture (R52-07b): no scripted run; the rider is on the horse (gaits),
/// or stops in the middle of the mount (mount). Returns true when a picture setup was finished.
pub fn finish_picture_setup(view: &mut HorseView, riding: &mut Riding) -> bool {
    let Some(picture) = view.sim.ride_picture else { return false };
    view.ride_run = None;
    if picture.mid_mount {
        // Held half way up the mount (R52-10): frame_ride does not move the timer on
        view.sim.ride_phase = RidePhase::Mounting(view.sim.ride_cfg.mount_seconds * 0.5);
        return true;
    }
    if let Some(id) = view.sim.tamed.as_ref().map(|t| t.id.to_string()) {
        *riding = Riding::Horse(id);
    }
    view.sim.ride_phase = RidePhase::Off;
    true
}

/// Test only: while the scripted run is active, a knocked-down player is got back up at full health,
/// so a zombie cannot end the 1200 s run. Each one is logged, so the run's result says how often.
pub fn keep_alive(actors: &mut ActorsState) {
    let active = actors.horses.as_ref().and_then(|v| v.ride_run.as_ref()).is_some_and(|r| !r.is_done());
    if !active || !actors.downed.is_down() {
        return;
    }
    log::warn!("horse ride: the player was knocked down and got back up (test run)");
    actors.downed.reset();
    if let Some(combat) = actors.combat.as_mut() {
        let max = combat.health.max();
        combat.health.revive(Some(max));
    }
}

/// Holds the run's keys for this frame (before the game update). Returns true while a run is active.
pub fn script_input(input: &mut Input, ui: &UiState, actors: &ActorsState) -> bool {
    let Some(run) = actors.horses.as_ref().and_then(|v| v.ride_run.as_ref()) else {
        return false;
    };
    let keys = &ui.keys.movement;
    if run.is_done() {
        input.script_release_all();
        return true;
    }
    let p = run.plan;
    input.script_hold(keys.move_forward, p.forward);
    input.script_hold(keys.sprint, p.sprint);
    input.script_hold(keys.crouch, p.walk);
    input.script_hold(keys.move_left, p.turn_left);
    input.script_hold(keys.move_right, p.turn_right);
    if p.press_e {
        input.script_press(ui.keys.interact);
    }
    true
}
