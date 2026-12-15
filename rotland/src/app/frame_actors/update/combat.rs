use super::Ctx;
use super::super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn step_combat(
    ctx: &mut Ctx,
    downed: bool,
    getting_up: bool,
    horse_phase: crate::horse_ride::RidePhase,
    hit_paused: bool,
    two_handed: bool,
) {
    let is_grenade = ctx
        .actors
        .combat
        .as_ref()
        .and_then(|c| c.weapon_def())
        .is_some_and(|w| w.id == "grenade");
    // A two-handed weapon needs both hands: no swing from the boat (R49-06b)
    // From the saddle (R53-08): a two-handed weapon is refused with its notice, once per press (guns: gun.rs)
    let weapon_def = ctx.actors.combat.as_ref().and_then(|c| c.weapon_def());
    let saddle = crate::horse_ride::weapon::saddle_notice(
        ctx.actors.riding.horse_id().is_some(),
        weapon_def,
    );
    if let (true, Some(text), Some(pl)) = (ctx.attack, saddle.as_ref(), ctx.play.play.as_mut())
        && weapon_def.is_some_and(|w| w.kind != game::WeaponKind::Gun)
    {
        pl.show_toast(text.clone());
    }
    let swing_blocked = crate::boat_ride::weapon_blocks_in_boat(&ctx.actors.riding, two_handed)
        || saddle.is_some()
        || horse_phase.is_busy()
        || getting_up;
    let attack_held = ctx.ui.cursor_captured
        && ctx.input.mouse_held(winit::event::MouseButton::Left)
        && !is_grenade
        && !swing_blocked;
    let swung = step_melee_and_respawn(
        ctx.dt,
        hit_paused,
        ctx.attack && !is_grenade && !swing_blocked,
        attack_held,
        downed,
        ctx.world,
        ctx.actors,
        ctx.play,
        ctx.audio,
    );
    let player_pos = ctx
        .actors
        .player_ctrl
        .as_ref()
        .map_or(ctx.actors.player, |pl| pl.position);
    // new: V3 W0 (every resolved melee swing costs fatigue; numbers in data/fatigue.json)
    if swung.is_some()
        && let Some(play_state) = ctx.play.play.as_mut()
    {
        let per_swing = play_state.fatigue.cfg.per_melee_swing;
        play_state.fatigue.add_work(per_swing);
    }
    // MINE-5: the pickaxe mines ore rocks with the same swing (the tree chop helper below does trees)
    crate::mine::ore::strike_ore(swung.clone(), player_pos, ctx.world, ctx.play);
    // Tree felling helper
    strike_trees(swung, player_pos, ctx.world, ctx.play, ctx.audio);
}

pub(super) fn step_guard_and_weapons(
    ctx: &mut Ctx,
    downed: bool,
    in_car: bool,
    horse_busy: bool,
    climbing: bool,
) {
    let captured = ctx.ui.cursor_captured && !ctx.ui.screen_open();
    let right_pressed = captured && ctx.input.mouse_pressed(MouseButton::Right);
    let reload_pressed = !in_car && captured && ctx.input.pressed(ctx.ui.keys.reload);
    let cycle_ammo_pressed = !in_car && captured && ctx.input.pressed(ctx.ui.keys.cycle_ammo);
    step_guard(
        ctx.input,
        ctx.dt,
        ctx.dead,
        downed,
        in_car || horse_busy,
        climbing,
        captured,
        ctx.actors,
        ctx.play,
        ctx.session,
    );
    crate::app::shield_hold::step_shield(ctx.input, captured, ctx.dead, downed, in_car || horse_busy, ctx.actors, ctx.play);
    step_ranged_and_projectiles(
        ctx.input,
        ctx.dt,
        ctx.dead,
        downed,
        in_car || horse_busy,
        captured,
        right_pressed,
        reload_pressed,
        cycle_ammo_pressed,
        ctx.render,
        ctx.world,
        ctx.actors,
        ctx.play,
        ctx.audio,
    );
    let mut grenades = std::mem::take(&mut ctx.actors.grenades);
    grenades.update(
        ctx.input,
        ctx.dt,
        ctx.dead,
        downed,
        in_car || horse_busy,
        captured,
        ctx.render,
        ctx.world,
        ctx.actors,
        ctx.play,
        ctx.audio,
    );
    ctx.actors.grenades = grenades;
    // V10 W6 C4: gadgets use the same frame data as grenades (aim, throw, effects).
    if let Some(pl) = ctx.play.play.as_mut() {
        let mut gadgets = std::mem::take(&mut pl.gadgets);
        gadgets.update(
            ctx.input,
            ctx.dt,
            ctx.render,
            ctx.world,
            ctx.actors,
            ctx.play,
            ctx.audio,
        );
        if let Some(pl) = ctx.play.play.as_mut() {
            pl.gadgets = gadgets;
        }
    }
    update_camera_and_aim(
        ctx.input,
        ctx.dt,
        downed,
        ctx.render,
        ctx.world,
        ctx.actors,
        ctx.play,
        ctx.ui,
        ctx.session,
    );
}
