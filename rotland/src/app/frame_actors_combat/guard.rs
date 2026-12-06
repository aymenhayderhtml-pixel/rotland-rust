use super::*;

/// Updates melee guard blocking, shoves, and guard-break feedback.
pub(in crate::app) fn step_guard(
    input: &Input,
    dt: f32,
    dead: bool,
    downed: bool,
    in_car: bool,
    climbing: bool,
    captured: bool,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    session: &SessionState,
) {
    let Some(p) = actors.player_ctrl.as_mut() else {
        return;
    };
    static GUARD_CFG: std::sync::OnceLock<game::GuardConfig> = std::sync::OnceLock::new();
    let guard_cfg = GUARD_CFG.get_or_init(|| game::GuardConfig::from_repo().unwrap_or_default());
    let guard_weapon = actors
        .combat
        .as_ref()
        .and_then(|c| c.weapon_def())
        .is_some_and(|w| !w.is_gun() && !w.is_bow() && !w.throwable && w.id != "fishing_rod");
    let swing_busy = actors.combat.as_ref().is_some_and(|c| c.swing_busy());
    let guard_in = game::GuardInput {
        held: (captured && input.mouse_held(MouseButton::Right)) || session.anim_shot.block,
        can_guard: !dead
            && !downed
            && !in_car
            && !climbing
            && !play.build_mode.active
            && guard_weapon
            && !swing_busy,
    };
    match actors.guard.update(dt, guard_in, &mut p.stamina, guard_cfg) {
        game::GuardEvent::Shove => {
            if let Some(z) = actors.zombies.as_mut() {
                let facing = Vec3::new(-p.yaw.sin(), 0.0, -p.yaw.cos());
                game::shove_targets(
                    p.position,
                    facing,
                    &z.targets(),
                    guard_cfg,
                    &mut actors.shove_scratch,
                );
                for &(id, push) in &actors.shove_scratch {
                    z.shove(
                        id,
                        push,
                        guard_cfg.shove.stagger_seconds,
                        &guard_cfg.shove.immune_kinds,
                    );
                }
            }
            if let Some(pv) = actors.player_visual.as_mut() {
                pv.animator
                    .play_action(&guard_cfg.shove.clip, guard_cfg.shove.clip_speed);
            }
        }
        game::GuardEvent::GuardBroken => {
            if let Some(play_state) = play.play.as_mut() {
                play_state.show_toast("Guard broken!".to_string());
            }
        }
        _ => {}
    }
}
