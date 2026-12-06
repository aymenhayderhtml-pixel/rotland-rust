use super::*;

/// The scripted driver: called once per frame before the game update. It turns the run's plan into
/// real input: holds the walk and crouch keys, presses E, and turns the view with the mouse.
pub fn script_input(input: &mut Input, dt: f32, ui: &UiState, actors: &mut ActorsState, play: &PlaySide) {
    if crate::horse_ride::drive::script_input(input, ui, actors) {
        return;
    }
    if super::super::scare_drive::script_input(input, dt, ui, actors) {
        return;
    }
    let Some(view) = actors.horses.as_mut() else { return };
    let Some(mut run) = view.sim.tame.run.take() else { return };
    if run.phase == RunPhase::Done {
        input.script_release_all();
        view.sim.tame.run = Some(run);
        return;
    }
    let (Some(p), Some(ps)) = (actors.player_ctrl.as_ref(), play.play.as_ref()) else {
        view.sim.tame.run = Some(run);
        return;
    };
    if actors.downed.is_down() || actors.combat.as_ref().is_some_and(|c| c.is_dead()) {
        run.abort("the player was downed or died during the run");
    }
    let yaw = p.yaw;
    let phase_before = run.phase;
    let plan = run.update(&mut view.sim, actors.player, &ps.inventory, dt);
    if run.phase != phase_before {
        log::info!("horse run: {:?} -> {:?} at {:.1} s", phase_before, run.phase, run.elapsed);
    }
    let keys = &ui.keys;
    input.script_hold(keys.movement.move_forward, plan.forward);
    input.script_hold(keys.movement.crouch, plan.crouch);
    if plan.press {
        input.script_press(keys.interact);
    }
    if let Some(target) = plan.aim {
        aim_input(input, target, yaw);
    }
    if run.phase == RunPhase::Done {
        input.script_release_all();
    }
    view.sim.tame.run = Some(run);
}

/// Turns the view towards `target` (Godot yaw) with the mouse, as a real player would.
pub fn aim_input(input: &mut Input, target: f32, yaw: f32) {
    let err = wrap_angle(target - yaw);
    // The camera turns by -dx * MOUSE_SENSITIVITY: this is the mouse movement that turns by `err`
    input.mouse_delta.0 += (-err * TURN_GAIN / MOUSE_SENSITIVITY).clamp(-TURN_MAX_PX, TURN_MAX_PX);
}

pub(super) fn wrap_angle(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}
