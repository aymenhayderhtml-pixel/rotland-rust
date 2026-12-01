//! The `--horse=scare` driver (R51-07): turns the scare run's plan into real input (sprint, forward,
//! mouse turn) before the game update. Called first by `run::script_input`.

use engine::Input;
use glam::Vec3;

use super::scare_run::{ScarePhase, ScareRun};
use super::{run, scare_seen};
use crate::app::state::{ActorsState, UiState};

/// Drives the scare run for this frame. Returns `false` when no scare run is active.
pub fn script_input(input: &mut Input, dt: f32, ui: &UiState, actors: &mut ActorsState) -> bool {
    let Some(view) = actors.horses.as_mut() else { return false };
    let Some(mut run) = view.sim.tame.scare.take() else { return false };
    if run.phase == ScarePhase::Done {
        input.script_release_all();
        view.sim.tame.scare = Some(run);
        return true;
    }
    if actors.downed.is_down() || actors.combat.as_ref().is_some_and(|c| c.is_dead()) {
        run.finish(Some("the player was downed or died during the scare".into()));
    }
    let player: Vec3 = actors.player;
    let yaw = actors.player_ctrl.as_ref().map_or(0.0, |p| p.yaw);
    let any_fleeing = scare_seen(&view.sim, &|_, _| false).iter().any(|s| s.fleeing);
    let plan = run.plan(player, dt, any_fleeing);
    let keys = &ui.keys;
    input.script_hold(keys.movement.move_forward, plan.forward);
    input.script_hold(keys.movement.sprint, plan.sprint);
    if let Some(target) = plan.aim {
        run::aim_input(input, target, yaw);
    }
    if run.phase == ScarePhase::Done {
        input.script_release_all();
    }
    view.sim.tame.scare = Some(run);
    true
}

/// Starts a scare run once the herd is placed (its horses are the ones near the start).
pub fn start(seen: &[super::scare_run::Seen], player: Vec3) -> ScareRun {
    let near: Vec<_> = seen.iter().copied().filter(|s| (s.pos - player).length() <= START_RADIUS_M).collect();
    ScareRun::new(&near, player)
}

/// Horses within this many metres of the player when the run starts belong to the herd.
// new: DECISIONS 2026-12-01 (scare run: horses within 60 m at the start are the herd)
const START_RADIUS_M: f32 = 60.0;
