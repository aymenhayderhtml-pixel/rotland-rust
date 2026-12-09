//! The phases of one ranged-combat frame: spear, bow/crossbow, then projectiles.

use super::super::*;

/// Everything one ranged phase may touch, gathered once per frame.
pub(super) struct Ctx<'a> {
    pub input: &'a Input,
    pub dt: f32,
    pub dead: bool,
    pub downed: bool,
    pub in_car: bool,
    pub captured: bool,
    pub right_pressed: bool,
    pub reload_pressed: bool,
    pub cycle_ammo_pressed: bool,
    pub render: &'a mut RenderState,
    pub world: &'a WorldState,
    pub actors: &'a mut ActorsState,
    pub play: &'a mut PlaySide,
    pub audio: &'a mut Option<audio::Audio>,
    pub player_pos: Vec3,
    pub first_person: bool,
}

/// Throwable spears (not grenades) leave the hand on right click.
pub(super) fn step_spear(ctx: &mut Ctx) {
    if let Some(c) = ctx.actors.combat.as_mut()
        && !ctx.dead
        && !ctx.downed
        && !ctx.in_car
        && let Some(weapon) = c.weapon_def().cloned()
        && weapon.throwable
        && weapon.id != "grenade"
        && ctx.right_pressed
    {
        if let Some(play_state) = ctx.play.play.as_mut() {
            play_state.inventory.remove(&weapon.id, 1);
            play_state.hotbar.on_inventory_changed(&play_state.inventory);
        }
        c.set_weapon(None);
        ctx.render.pending_weapon_model = Some(None);
        let aim_origin = ctx.render.camera.position;
        let aim_dir = ctx.render.camera.forward();
        let proj = game::projectiles::spear_throw(aim_origin, aim_dir, &weapon);
        c.projectiles.spawn(proj);
        ctx.actors.fp_sway.trigger_swing();
        if let Some(a) = ctx.audio.as_mut() {
            a.event("throw", Some(ctx.player_pos));
        }
    }
}

/// Picks the crossbow or the bow path for the weapon in hand.
pub(super) fn step_bow_or_crossbow(ctx: &mut Ctx) {
    if ctx.dead || ctx.downed || ctx.in_car {
        return;
    }
    let Some(c) = ctx.actors.combat.as_mut() else {
        return;
    };
    let Some(weapon) = c.weapon_def().cloned() else {
        return;
    };
    if !weapon.is_bow() {
        return;
    }
    // V10 C3: the ammo key cycles arrow/bolt variants the bag holds
    if ctx.cycle_ammo_pressed
        && let Some(play_state) = ctx.play.play.as_mut()
    {
        play_state.cycle_ammo(&weapon);
    }
    if weapon.id == "crossbow" {
        step_crossbow(ctx, weapon);
    } else {
        step_bow(ctx, weapon);
    }
}

fn step_crossbow(ctx: &mut Ctx, weapon: game::WeaponDef) {
    let fire_pressed = ctx.captured && ctx.input.mouse_pressed(MouseButton::Left);
    if ctx.captured
        && ctx.input.mouse_held(MouseButton::Right)
        && let Some(scope) = weapon.scope.as_ref()
    {
        ctx.render.camera.fov_y_deg = scope.fov;
    }
    let broken = is_broken(ctx);
    if fire_pressed && broken {
        broken_notice(ctx);
    }
    let ammo_item = ctx
        .play
        .play
        .as_ref()
        .map_or_else(|| weapon.ammo_item.clone(), |pl| pl.ammo_item_for(&weapon));
    let spare_bolts = ctx
        .play
        .play
        .as_ref()
        .map_or(0, |pl| pl.inventory.count(&ammo_item));
    // data: data/weapons.json crossbow.reloadTime
    let reload_time = if weapon.reload_time > 0.0 {
        weapon.reload_time
    } else {
        2.0
    };
    let step = {
        let Some(c) = ctx.actors.combat.as_mut() else {
            return;
        };
        c.bow.update_crossbow(
            ctx.dt,
            fire_pressed && !broken,
            ctx.reload_pressed,
            spare_bolts > 0,
            reload_time,
        )
    };
    if step.fired {
        crossbow_shot(ctx, &weapon);
    }
    if step.reload_started {
        crossbow_reload_started(ctx, &weapon);
    }
    if step.reload_finished {
        crossbow_reload_finished(ctx, &weapon);
    }
    crossbow_hud(ctx, &weapon);
}

fn crossbow_shot(ctx: &mut Ctx, weapon: &game::WeaponDef) {
    let Some(c) = ctx.actors.combat.as_mut() else {
        return;
    };
    let kick_mult = if let Some(play_state) = ctx.play.play.as_mut() {
        play_state.apply_equipped_shot_wear(1);
        game::kick_mult(play_state.equipped_mods(), &weapon.id, &play_state.attachments)
    } else {
        1.0
    };
    let aim_origin = ctx.render.camera.position;
    let aim_dir = ctx.render.camera.forward();
    let shot = game::projectiles::bow_shot(1.0, aim_origin, aim_dir, weapon);
    c.projectiles.spawn(shot);
    c.shots += 1;
    ctx.actors.fp_sway.trigger_shot();
    ctx.render.gun_feel.set_kick_mult(kick_mult);
    ctx.render.gun_feel.set_context(Some(&weapon.id), false);
    ctx.render.gun_feel.on_shot(&weapon.id);
    c.noises.push(game::zombie::Noise {
        position: ctx.player_pos,
        radius: weapon.noise_radius,
    });
    if let Some(a) = ctx.audio.as_mut() {
        a.event("bowRelease", Some(ctx.player_pos));
    }
}

fn crossbow_reload_started(ctx: &mut Ctx, weapon: &game::WeaponDef) {
    if let Some(pv) = ctx.actors.player_visual.as_mut() {
        let clip = weapon.anim.reload.as_deref().unwrap_or("crossbow_reload");
        pv.animator.play_action(clip, 1.0);
    }
    if let Some(a) = ctx.audio.as_mut() {
        a.event("reload", Some(ctx.player_pos));
    }
}

fn crossbow_reload_finished(ctx: &mut Ctx, weapon: &game::WeaponDef) {
    if let Some(play_state) = ctx.play.play.as_mut() {
        let ammo_item = play_state.ammo_item_for(weapon);
        play_state.inventory.remove(&ammo_item, 1);
        play_state.hotbar.on_inventory_changed(&play_state.inventory);
    }
}

fn crossbow_hud(ctx: &mut Ctx, weapon: &game::WeaponDef) {
    let Some(c) = ctx.actors.combat.as_mut() else {
        return;
    };
    if let Some(play_state) = ctx.play.play.as_mut() {
        let ammo_item = play_state.ammo_item_for(weapon);
        let bolts = play_state.inventory.count(&ammo_item);
        play_state.last_shot.ammo = (u32::from(c.bow.crossbow_loaded), bolts);
        play_state.gun = Some(weapon.clone());
    }
}

fn step_bow(ctx: &mut Ctx, weapon: game::WeaponDef) {
    let attack_held = ctx.captured && ctx.input.mouse_held(MouseButton::Left);
    let broken = is_broken(ctx);
    if ctx.captured && ctx.input.mouse_pressed(MouseButton::Left) && broken {
        broken_notice(ctx);
    }
    let (released, draw) = {
        let Some(c) = ctx.actors.combat.as_mut() else {
            return;
        };
        let released = c.bow.update(ctx.dt, attack_held && !broken, weapon.draw_time);
        (released, c.bow.draw)
    };
    if draw > 0.0 {
        aim_bow_fov(ctx, draw);
    }
    if let Some(draw) = released {
        bow_release(ctx, &weapon, draw);
    }
    bow_hud(ctx, &weapon);
}

fn aim_bow_fov(ctx: &mut Ctx, draw: f32) {
    let target_fov = if ctx.first_person {
        shooting::FIRST_PERSON_AIM_FOV
    } else {
        shooting::THIRD_PERSON_AIM_FOV
    };
    ctx.render.camera.fov_y_deg =
        crate::combat::BowState::aim_fov(ctx.render.camera.fov_y_deg, draw, target_fov);
}

fn bow_release(ctx: &mut Ctx, weapon: &game::WeaponDef, draw: f32) {
    let Some(c) = ctx.actors.combat.as_mut() else {
        return;
    };
    let Some(play_state) = ctx.play.play.as_mut() else {
        return;
    };
    let ammo_item = play_state.ammo_item_for(weapon);
    if play_state.inventory.count(&ammo_item) == 0 {
        return;
    }
    play_state.inventory.remove(&ammo_item, 1);
    play_state.hotbar.on_inventory_changed(&play_state.inventory);
    play_state.apply_equipped_shot_wear(1);
    let damage_mult = play_state.ammo_def(&ammo_item).map_or(1.0, |a| a.damage_mult);
    let kick_mult = game::kick_mult(
        play_state.equipped_mods(),
        &weapon.id,
        &play_state.attachments,
    );
    let aim_origin = ctx.render.camera.position;
    let aim_dir = ctx.render.camera.forward();
    let mut shot_weapon = weapon.clone();
    shot_weapon.damage *= damage_mult;
    let shot = game::projectiles::bow_shot(draw, aim_origin, aim_dir, &shot_weapon);
    c.projectiles.spawn(shot);
    ctx.actors.fp_sway.trigger_shot();
    ctx.render.gun_feel.set_kick_mult(kick_mult);
    ctx.render.gun_feel.set_context(Some(&weapon.id), c.bow.draw > 0.0);
    ctx.render.gun_feel.on_shot(&weapon.id);
    c.noises.push(game::zombie::Noise {
        position: ctx.player_pos,
        radius: weapon.noise_radius,
    });
    if let Some(a) = ctx.audio.as_mut() {
        a.event("bowRelease", Some(ctx.player_pos));
    }
}

fn bow_hud(ctx: &mut Ctx, weapon: &game::WeaponDef) {
    if let Some(play_state) = ctx.play.play.as_mut() {
        let ammo_item = play_state.ammo_item_for(weapon);
        let arrows = play_state.inventory.count(&ammo_item);
        play_state.last_shot.ammo = (arrows, u32::MAX);
        play_state.gun = Some(weapon.clone());
    }
}

fn is_broken(ctx: &Ctx) -> bool {
    ctx.play
        .play
        .as_ref()
        .is_some_and(|pl| game::is_broken(pl.equipped_condition()))
}

fn broken_notice(ctx: &mut Ctx) {
    if let Some(play_state) = ctx.play.play.as_mut() {
        play_state.show_toast("Broken - repair at a gunsmith".into());
    }
    if let Some(a) = ctx.audio.as_mut() {
        a.event("dryFire", Some(ctx.player_pos));
    }
}
