use super::*;

use crate::combat::{Combat, CombatEvents};
use crate::fp_weapon::FpSway;
use crate::player_visual::PlayerVisual;

/// A landed melee hit pauses the game and shakes the view, but not while the player drives a car (R57-08).
pub(in crate::app) fn melee_hit_feels(hits: u32, riding_car: bool) -> bool {
    hits > 0 && !riding_car
}

/// Noises that waited out a hit pause go first, then this frame's (R57-08).
pub(in crate::app) fn keep_waiting_noises(mut waiting: Vec<Noise>, mut fresh: Vec<Noise>) -> Vec<Noise> {
    waiting.append(&mut fresh);
    waiting
}

/// Steps melee combat, first-person weapon sway/motion, melee audio, and player respawn.
/// Returns any weapon swing that landed this frame for tree felling.
pub(in crate::app) fn step_melee_and_respawn(
    dt: f32,
    hit_paused: bool,
    attack: bool,
    attack_held: bool,
    downed: bool,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    audio: &mut Option<audio::Audio>,
) -> Option<(game::WeaponDef, Vec3)> {
    if hit_paused {
        return None;
    }
    let (Some(p), Some(rig)) = (actors.player_ctrl.as_mut(), actors.camera_rig.as_ref()) else {
        return None;
    };
    let mut swung = None;
    if let (Some(c), Some(z)) = (actors.combat.as_mut(), actors.zombies.as_mut()) {
        let animal_bonus = play
            .play
            .as_ref()
            .map_or(0.0, |pl| pl.camp.skills.get_bonus("animalDamage"));
        let mut prey = wildlife::Prey {
            zombies: z,
            animals: actors.wildlife.as_mut().map(|w| &mut w.sim),
            animal_bonus,
            horses: actors.horses.as_mut(),
            raiders: play.raiders.as_mut(),
            nests: Some(&mut play.nests),
        };
        let melee_mult = play.play.as_ref().map_or(1.0, |pl| {
            game::melee_damage_mult(pl.equipped_condition(), &pl.wear_config)
                * (1.0 + pl.camp.skills.get_bonus("meleeDamage"))
        });
        // Noises from a paused stretch (gunshots, grenades) wait in the list until the sim reads them;
        // the melee update below clears the list, so keep them and put them back after it (R57-08)
        let waiting = std::mem::take(&mut c.noises);
        c.set_aim_pitch(rig.pitch);
        // C5: melee mods on the equipped weapon set this frame's bleed chance (nail wrap).
        let bleed = play.play.as_ref().map_or(0.0, |pl| {
            c.weapon_id()
                .map_or(0.0, |id| game::bleed_chance(pl.equipped_mods(), id, &pl.attachments))
        });
        c.set_bleed_chance(bleed);
        let can_swing = !downed && !actors.guard.is_blocking();
        let ev = c.update_with_charge(
            dt,
            attack && can_swing,
            attack_held && can_swing,
            p,
            &mut prey,
            &world.physics,
            melee_mult,
        );
        c.noises = keep_waiting_noises(waiting, std::mem::take(&mut c.noises));
        swung = ev.swung.clone();
        if melee_hit_feels(c.hits, actors.riding.car_id().is_some()) {
            actors.hit_pause.trigger(&actors.hit_feel_cfg);
            actors.melee_shake.trigger(&actors.hit_feel_cfg);
        }
        if ev.swing_started.is_some() {
            actors.fp_sway.trigger_swing();
        }
        actors.fp_sway.update(dt, p.horizontal_speed());
        update_fp_view(dt, p, rig, c, play, &mut actors.fp_motion, &mut actors.fp_sway);
        play_melee_audio(audio, c, &ev, p.position);
        apply_melee_hit_wear(play, c);
        let swing_speed = if ev.swing_speed > 0.0 {
            ev.swing_speed
        } else {
            1.0
        };
        if let (Some(clip), Some(pv)) = (ev.swing_started, actors.player_visual.as_mut()) {
            pv.animator.play_action(&clip, swing_speed);
        }
        if ev.respawn {
            respawn_player(
                &mut actors.downed,
                &mut actors.player_visual,
                play,
                world,
                p,
                rig,
            );
        }
    }
    // V10 V7: a swing from the saddle also hits the zombies beside the horse, but never the ones
    // the normal swing already hit this frame
    if let Some((def, _)) = swung.as_ref()
        && actors.riding.horse_id().is_some()
        && let Some(z) = actors.zombies.as_mut()
    {
        let already_hit: &[u64] = actors.combat.as_ref().map_or(&[], |c| c.hit_ids.as_slice());
        crate::horse_ride::weapon::mounted_swing(true, Some(def), p.position, already_hit, z);
    }
    swung
}

/// Updates the first-person weapon motion from the player, camera and combat state.
fn update_fp_view(
    dt: f32,
    p: &Player,
    rig: &game::CameraRig,
    c: &Combat,
    play: &PlaySide,
    fp_motion: &mut game::FpMotion,
    fp_sway: &mut FpSway,
) {
    static FP_MOTION_CFG: std::sync::OnceLock<game::FpMotionConfig> =
        std::sync::OnceLock::new();
    let fp_cfg = FP_MOTION_CFG
        .get_or_init(|| game::FpMotionConfig::from_repo().unwrap_or_default());
    let weapon_key = c.weapon_id().map_or(0, |id| {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        id.hash(&mut h);
        h.finish().max(1)
    });
    let stamina_frac = if p.stamina.max > 0.0 {
        p.stamina.current / p.stamina.max
    } else {
        1.0
    };
    let reloading = play.play.as_ref().is_some_and(|pl| pl.gun_reloading());
    let fp_in = game::FpMotionInput {
        yaw: rig.yaw,
        pitch: rig.pitch,
        horizontal_speed: p.horizontal_speed(),
        vertical_velocity: p.velocity.y,
        on_floor: p.on_floor,
        sprinting: p.is_sprinting,
        crouching: p.crouching,
        reloading,
        weapon_key,
        stamina_frac,
    };
    fp_motion.update(dt, &fp_in, fp_cfg);
    fp_sway.motion_offset = fp_motion.offset();
    fp_sway.motion_rot_deg = fp_motion.rot_deg();
}

/// Plays this frame's melee swing and hit sounds.
fn play_melee_audio(
    audio: &mut Option<audio::Audio>,
    c: &Combat,
    ev: &CombatEvents,
    position: Vec3,
) {
    if let Some(a) = audio.as_mut() {
        if ev.swing_started.is_some()
            && let Some(sound) = c
                .weapon_id()
                .and_then(|w| a.data.weapon_sound(w, "swing"))
                .map(str::to_string)
        {
            a.play_at(&sound, position);
        }
        if c.hits > 0 {
            a.event("meleeHit", Some(position));
        }
    }
}

/// Wears the equipped weapon after a melee hit (never for a gun).
fn apply_melee_hit_wear(play: &mut PlaySide, c: &Combat) {
    if c.hits > 0
        && let Some(play_state) = play.play.as_mut()
        && play_state.gun.is_none()
    {
        play_state.apply_equipped_hit_wear();
    }
}

/// Wakes the player at the last visited settlement after a melee death.
fn respawn_player(
    downed: &mut crate::downed_play::DownedPlay,
    player_visual: &mut Option<PlayerVisual>,
    play: &mut PlaySide,
    world: &WorldState,
    p: &mut Player,
    rig: &game::CameraRig,
) {
    downed.reset();
    // Clear the death pose, or it stays mixed into the legs after waking up
    if let Some(pv) = player_visual.as_mut() {
        pv.animator.reset_alive();
    }
    if let Some(play_state) = play.play.as_mut() {
        play_state.needs_respawn();
    }
    // Wake up at the camp (Godot respawns at the last settlement visited)
    if let Some(w) = world.world_gen.as_ref() {
        let spawn = play
            .play
            .as_ref()
            .and_then(|pl| {
                pl.camp
                    .settlements
                    .try_respawn_point(w.settlements(), w.config())
            })
            .unwrap_or_else(|| w.settlements()[0].respawn_point(w.config()));
        *p = Player::new(spawn);
        // Face where the camera looks, not the default direction
        p.yaw = rig.yaw;
    }
}
