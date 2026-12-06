use super::*;

/// Handles throwable spears, bow draw/release, crossbow fire/reload, and active projectile stepping.
#[allow(clippy::too_many_arguments)]
pub(in crate::app) fn step_ranged_and_projectiles(
    input: &Input,
    dt: f32,
    dead: bool,
    downed: bool,
    in_car: bool,
    captured: bool,
    right_pressed: bool,
    reload_pressed: bool,
    render: &mut RenderState,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    audio: &mut Option<audio::Audio>,
) {
    let (Some(p), Some(rig)) = (actors.player_ctrl.as_ref(), actors.camera_rig.as_ref()) else {
        return;
    };
    if let Some(c) = actors.combat.as_mut()
        && !dead
        && !downed
        && !in_car
        && let Some(weapon) = c.weapon_def().cloned()
        && weapon.throwable
        && weapon.id != "grenade"
        && right_pressed
    {
        if let Some(play_state) = play.play.as_mut() {
            play_state.inventory.remove(&weapon.id, 1);
            play_state.hotbar.on_inventory_changed(&play_state.inventory);
        }
        c.set_weapon(None);
        render.pending_weapon_model = Some(None);
        let aim_origin = render.camera.position;
        let aim_dir = render.camera.forward();
        let proj = game::projectiles::spear_throw(aim_origin, aim_dir, &weapon);
        c.projectiles.spawn(proj);
        actors.fp_sway.trigger_swing();
        if let Some(a) = audio.as_mut() {
            a.event("throw", Some(p.position));
        }
    }

    if let Some(c) = actors.combat.as_mut()
        && !dead
        && !downed
        && !in_car
        && let Some(weapon) = c.weapon_def().cloned()
        && weapon.is_bow()
    {
        if weapon.id == "crossbow" {
            let fire_pressed = captured && input.mouse_pressed(MouseButton::Left);
            if captured
                && input.mouse_held(MouseButton::Right)
                && let Some(scope) = weapon.scope.as_ref()
            {
                render.camera.fov_y_deg = scope.fov;
            }
            let broken = play
                .play
                .as_ref()
                .is_some_and(|pl| game::is_broken(pl.equipped_condition()));
            if fire_pressed && broken {
                if let Some(play_state) = play.play.as_mut() {
                    play_state.show_toast("Broken - repair at a gunsmith".into());
                }
                if let Some(a) = audio.as_mut() {
                    a.event("dryFire", Some(p.position));
                }
            }
            let spare_bolts = play
                .play
                .as_ref()
                .map_or(0, |pl| pl.inventory.count(&weapon.ammo_item));
            // data: data/weapons.json crossbow.reloadTime
            let reload_time = if weapon.reload_time > 0.0 {
                weapon.reload_time
            } else {
                2.0
            };
            let step = c.bow.update_crossbow(
                dt,
                fire_pressed && !broken,
                reload_pressed,
                spare_bolts > 0,
                reload_time,
            );
            if step.fired {
                let kick_mult = if let Some(play_state) = play.play.as_mut() {
                    play_state.apply_equipped_shot_wear(1);
                    game::kick_mult(play_state.equipped_mods(), &weapon.id, &play_state.attachments)
                } else {
                    1.0
                };
                let aim_origin = render.camera.position;
                let aim_dir = render.camera.forward();
                let shot = game::projectiles::bow_shot(1.0, aim_origin, aim_dir, &weapon);
                c.projectiles.spawn(shot);
                c.shots += 1;
                actors.fp_sway.trigger_shot();
                render.gun_feel.set_kick_mult(kick_mult);
                render.gun_feel.set_context(Some(&weapon.id), false);
                render.gun_feel.on_shot(&weapon.id);
                c.noises.push(game::zombie::Noise {
                    position: p.position,
                    radius: weapon.noise_radius,
                });
                if let Some(a) = audio.as_mut() {
                    a.event("bowRelease", Some(p.position));
                }
            }
            if step.reload_started {
                if let Some(pv) = actors.player_visual.as_mut() {
                    let clip = weapon.anim.reload.as_deref().unwrap_or("crossbow_reload");
                    pv.animator.play_action(clip, 1.0);
                }
                if let Some(a) = audio.as_mut() {
                    a.event("reload", Some(p.position));
                }
            }
            if step.reload_finished
                && let Some(play_state) = play.play.as_mut()
            {
                play_state.inventory.remove(&weapon.ammo_item, 1);
                play_state.hotbar.on_inventory_changed(&play_state.inventory);
            }
            if let Some(play_state) = play.play.as_mut() {
                let bolts = play_state.inventory.count(&weapon.ammo_item);
                play_state.last_shot.ammo = (u32::from(c.bow.crossbow_loaded), bolts);
                play_state.gun = Some(weapon.clone());
            }
        } else {
            let attack_held = captured && input.mouse_held(MouseButton::Left);
            let broken = play
                .play
                .as_ref()
                .is_some_and(|pl| game::is_broken(pl.equipped_condition()));
            if captured && input.mouse_pressed(MouseButton::Left) && broken {
                if let Some(play_state) = play.play.as_mut() {
                    play_state.show_toast("Broken - repair at a gunsmith".into());
                }
                if let Some(a) = audio.as_mut() {
                    a.event("dryFire", Some(p.position));
                }
            }
            let released = c.bow.update(dt, attack_held && !broken, weapon.draw_time);
            if c.bow.draw > 0.0 {
                let target_fov = if rig.is_first_person {
                    shooting::FIRST_PERSON_AIM_FOV
                } else {
                    shooting::THIRD_PERSON_AIM_FOV
                };
                render.camera.fov_y_deg = crate::combat::BowState::aim_fov(
                    render.camera.fov_y_deg,
                    c.bow.draw,
                    target_fov,
                );
            }
            if let Some(draw) = released
                && let Some(play_state) = play.play.as_mut()
                && play_state.inventory.count(&weapon.ammo_item) > 0
            {
                play_state.inventory.remove(&weapon.ammo_item, 1);
                play_state.hotbar.on_inventory_changed(&play_state.inventory);
                play_state.apply_equipped_shot_wear(1);
                let kick_mult = game::kick_mult(
                    play_state.equipped_mods(),
                    &weapon.id,
                    &play_state.attachments,
                );
                let aim_origin = render.camera.position;
                let aim_dir = render.camera.forward();
                let shot = game::projectiles::bow_shot(draw, aim_origin, aim_dir, &weapon);
                c.projectiles.spawn(shot);
                actors.fp_sway.trigger_shot();
                render.gun_feel.set_kick_mult(kick_mult);
                render.gun_feel.set_context(Some(&weapon.id), c.bow.draw > 0.0);
                render.gun_feel.on_shot(&weapon.id);
                c.noises.push(game::zombie::Noise {
                    position: p.position,
                    radius: weapon.noise_radius,
                });
                if let Some(a) = audio.as_mut() {
                    a.event("bowRelease", Some(p.position));
                }
            }
            if let Some(play_state) = play.play.as_mut() {
                let arrows = play_state.inventory.count(&weapon.ammo_item);
                play_state.last_shot.ammo = (arrows, u32::MAX);
                play_state.gun = Some(weapon.clone());
            }
        }
    }

    if let (Some(c), Some(z)) = (actors.combat.as_mut(), actors.zombies.as_mut())
        && !c.projectiles.is_empty()
    {
        let _projectile_draws = crate::combat::projectiles_view::projectile_instances(&c.projectiles);
        let animal_bonus = play
            .play
            .as_ref()
            .map_or(0.0, |pl| pl.camp.skills.get_bonus("animalDamage"));
        let mut prey = wildlife::Prey {
            zombies: z,
            animals: actors.wildlife.as_mut().map(|w| &mut w.sim),
            animal_bonus,
            horses: actors.horses.as_mut(),
        };
        let targets = prey.gun_targets();
        let events = c.projectiles.step(dt, |from, to| {
            game::projectiles::raycast_projectile(from, to, &targets, &world.physics)
        });
        for ev in events {
            match ev {
                game::projectiles::ProjectileEvent::HitZombie {
                    id,
                    damage,
                    headshot,
                } => {
                    c.hits += 1;
                    let dir = render.camera.forward();
                    let knockback = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero() * 2.0;
                    let dmg_info = game::DamageInfo {
                        amount: damage,
                        source: Some(1),
                        hit_point: p.position,
                        direction: dir,
                        damage_type: "projectile".to_string(),
                        headshot,
                        leg_hit: false,
                    };
                    if prey.hit(id, dmg_info, knockback) {
                        c.kills += 1;
                    }
                    if let Some(a) = audio.as_mut() {
                        a.event("meleeHit", Some(p.position));
                    }
                }
                game::projectiles::ProjectileEvent::HitWorld { point, pickup } => {
                    if let Some(item_id) = pickup
                        && let Some(play_state) = play.play.as_mut()
                    {
                        play_state.drop_on_ground(&item_id, 1, point);
                    }
                }
                game::projectiles::ProjectileEvent::Expired => {}
            }
        }
    }
}
