use glam::Vec3;

use super::super::state::{AudioState, PlaySide};
use crate::zombies::ZombieEvent;
use crate::zombies::types::{ToxicBurst, ZombieFrame};

/// Body warmth lost when bitten by a frozen zombie. // new: DECISIONS 2026-11-25
const FROZEN_BITE_CHILL: f32 = 8.0;

/// Side-effects from one frame of zombie simulation for the caller to route to player/world systems.
pub(crate) struct ZombieStepOut {
    pub hit_from: Option<Vec3>,
    pub big_knock: Vec3,
    pub chill: f32,
    pub toxic_bursts: Vec<ToxicBurst>,
    /// V10 Z1: acid splashes that landed this frame, for the puddle view.
    pub acid_splashes: Vec<game::zombie::AcidSplash>,
    pub acid_player_dps: f32,
    pub acid_player_hit: f32,
}

/// Runs the zombie simulation, processes screams, guard blocks, knockback, and horde/director HUD events.
pub(crate) fn step_zombies_and_events(
    dt: f32,
    z: &mut crate::zombies::Zombies,
    alive: bool,
    player: Vec3,
    combat: Option<&crate::combat::Combat>,
    mut player_ctrl: Option<&mut game::Player>,
    player_visual: Option<&mut crate::player_visual::PlayerVisual>,
    guard: &mut game::GuardState,
    heard_scratch: &mut Vec<game::zombie::Noise>,
    scream_noises: &mut Vec<game::zombie::Noise>,
    player_unreachable: bool,
    player_in_safe_zone: bool,
    world_gen: Option<&world::WorldGenerator>,
    physics: &physics::PhysicsWorld,
    play: &mut PlaySide,
    hud: &mut crate::hud::Hud,
    audio: &mut AudioState,
    bites: &mut Vec<f32>,
    noise_rings: &mut crate::app::minimap_noise::MinimapRings,
) -> ZombieStepOut {
    z.camp_center = world_gen.and_then(|g| g.settlements().first().map(|s| s.center));
    z.camp_wall_radius = hud.config.horde_events.camp_wall_radius_m;
    let mut heard = take_heard(heard_scratch, combat, scream_noises);
    // V10 W6 Z6: the night chase (heat from loud acts, faster zombies, calls and runners).
    let gunshot = combat.is_some_and(|c| {
        c.noises
            .iter()
            .any(|n| n.radius >= crate::night_chase_play::gunshot_radius_m())
    });
    let indoors = world_gen.is_some_and(|g| g.indoors(player.x, player.z));
    let sprinting = player_ctrl.as_deref().is_some_and(|p| p.is_sprinting);
    let hour = play.hour;
    if let Some(call) = z.step_night_chase(
        dt,
        hour,
        player,
        sprinting,
        indoors,
        gunshot,
        physics,
        &mut play.night_chase,
        &mut play.rot_adapt,
        &play.region_play,
    ) {
        heard.push(call);
    }
    // Lake water depth for wading. No lake in this world: no water limit (None).
    let lake = world_gen.and_then(|g| g.lake());
    let lake_depth = |p: Vec3| lake.map_or(0.0, |l| l.depth_at(glam::Vec2::new(p.x, p.z)));
    let water: Option<&dyn Fn(Vec3) -> f32> = lake.is_some().then_some(&lake_depth);
    z.player_facing = player_ctrl
        .as_deref()
        .map_or(glam::Vec3::ZERO, |p| glam::Vec3::new(-p.yaw.sin(), 0.0, -p.yaw.cos()));
    let terrain_h = |x: f32, z_pos: f32| world_gen.map(|g| g.height(x, z_pos));
    let terrain_sampler: Option<&dyn Fn(f32, f32) -> Option<f32>> =
        world_gen.is_some().then_some(&terrain_h);
    // R88: wind and rain for the smell and sound of this frame
    let (wind, muffle) = play.weather.as_ref().map_or((glam::Vec2::ZERO, 0.0), |w| (w.wind(), w.noise_mask()));
    z.wind = wind;
    z.noise_muffle = muffle;
    let frame = z.update_world(
        dt,
        alive.then_some(player),
        &heard,
        physics,
        player_unreachable,
        player_in_safe_zone,
        water,
        terrain_sampler,
    );
    *heard_scratch = heard;
    scream_noises.extend(frame.noises.iter().cloned());
    // Every zombie noise this frame is a scream (R61-13: the mini-map scream rings)
    for n in &frame.noises {
        noise_rings.push_scream(n.position, n.radius);
    }
    if let Some(a) = audio.audio.as_mut() {
        for at in &frame.screams {
            a.play_at("zombie_groan", *at);
        }
    }
    let mut chill = frame.chill;
    apply_bite_damage(z, &frame, &mut player_ctrl, guard, player_visual, &mut chill, bites);
    bites.extend(frame.special_hits.iter().map(|h| h.amount));
    if let (true, Some(pc)) = (alive, player_ctrl) {
        for h in &frame.special_hits {
            pc.push(h.knockback);
        }
    }
    let (hit_from, big_knock) = hit_feedback(z, &frame, alive, hud);
    handle_zombie_events(&frame.events, z, player, hud);
    handle_director_events(play, hud);

    ZombieStepOut {
        hit_from,
        big_knock,
        chill,
        toxic_bursts: frame.toxic_bursts,
        acid_splashes: frame.acid_splashes,
        acid_player_dps: frame.acid_player_dps,
        acid_player_hit: frame.acid_player_hit,
    }
}

/// Moves the player's and the screaming zombies' noises into the frame's heard list.
fn take_heard(
    heard_scratch: &mut Vec<game::zombie::Noise>,
    combat: Option<&crate::combat::Combat>,
    scream_noises: &mut Vec<game::zombie::Noise>,
) -> Vec<game::zombie::Noise> {
    let mut heard = std::mem::take(heard_scratch);
    heard.clear();
    if let Some(c) = combat {
        heard.extend(c.noises.iter().cloned());
    }
    heard.append(scream_noises);
    heard
}

/// Applies guard blocks and armless/frozen bite modifiers to this frame's bites.
fn apply_bite_damage(
    z: &crate::zombies::Zombies,
    frame: &ZombieFrame,
    player_ctrl: &mut Option<&mut game::Player>,
    guard: &mut game::GuardState,
    player_visual: Option<&mut crate::player_visual::PlayerVisual>,
    chill: &mut f32,
    bites: &mut Vec<f32>,
) {
    static GUARD_CFG: std::sync::OnceLock<game::GuardConfig> = std::sync::OnceLock::new();
    let guard_cfg = GUARD_CFG.get_or_init(|| game::GuardConfig::from_repo().unwrap_or_default());
    // frame.bites are pushed in z.list order, so the biters line up with them
    let mut biters = z
        .list
        .iter()
        .filter(|zz| zz.last_out.as_ref().is_some_and(|o| o.attack_hit.is_some()))
        .map(|zz| (zz.position, zz.kind.as_str(), z.gore.armless(zz.id)));
    let mut blocked_any = false;
    for b in &frame.bites {
        let (attacker, attacker_kind, armless) = match biters.next() {
            Some((pos, kind, armless)) => (Some(pos), Some(kind), armless),
            None => (None, None, false),
        };
        // R87: a zombie that lost an arm bites weaker (`armlessBiteMul` in data/gore.json).
        let raw = if armless { b.damage * z.gore.cfg.armless_bite_mul } else { b.damage };
        let dmg = if let Some(pc) = player_ctrl.as_deref_mut() {
            let (d, blocked) = guard.filter_bite(
                raw,
                pc.position,
                pc.yaw,
                attacker,
                &mut pc.stamina,
                guard_cfg,
            );
            blocked_any |= blocked;
            d
        } else {
            raw
        };
        if dmg > 0.0 && attacker_kind == Some("frozen") {
            *chill += FROZEN_BITE_CHILL;
        }
        bites.push(dmg);
    }
    if blocked_any && let Some(pv) = player_visual {
        pv.animator.play_action(&guard_cfg.block.hit_clip, 1.0);
    }
}

/// Collects the hit direction and the biggest knockback for the caller.
fn hit_feedback(
    z: &crate::zombies::Zombies,
    frame: &ZombieFrame,
    alive: bool,
    hud: &mut crate::hud::Hud,
) -> (Option<Vec3>, Vec3) {
    let mut hit_from: Option<Vec3> = None;
    let big_knock = frame
        .special_hits
        .iter()
        .map(|h| h.knockback)
        .max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
        .unwrap_or(Vec3::ZERO);
    if alive {
        for z_actor in &z.list {
            if z_actor.last_out.as_ref().is_some_and(|o| o.attack_hit.is_some()) {
                hud.on_damage(z_actor.position);
                hit_from.get_or_insert(z_actor.position);
            }
        }
    }
    (hit_from, big_knock)
}

/// Process zombie simulation events for HUD notifications.
fn handle_zombie_events(
    events: &[ZombieEvent],
    z: &crate::zombies::Zombies,
    player: Vec3,
    hud: &mut crate::hud::Hud,
) {
    for event in events {
        match event {
            ZombieEvent::HordeNear { .. } => {
                let cd = hud.config.horde_events.cooldown_horde_near_s;
                if hud.cooldowns.try_trigger(crate::hud::EventKind::HordeNear, hud.last_time, cd) {
                    let horde_pos = z
                        .tracker
                        .last_near_horde_pos
                        .unwrap_or(player + Vec3::new(0.0, 0.0, -60.0));
                    let dir = crate::hud::direction_word_to_target(player, horde_pos);
                    hud.notify(
                        format!("A horde is coming from the {}", dir),
                        crate::hud::NotificationKind::Horde,
                    );
                    hud.on_horde_near(horde_pos);
                }
            }
            ZombieEvent::HordeFormed { .. } => {}
            ZombieEvent::SpecialSeen { kind } => {
                let cd = hud.config.horde_events.cooldown_special_seen_s;
                if hud.cooldowns.try_trigger(crate::hud::EventKind::SpecialSeen, hud.last_time, cd) {
                    let name = match kind.as_str() {
                        "brute" => "Brute",
                        "screamer" => "Screamer",
                        "crawler" => "Crawler",
                        "frozen" => "Frozen",
                        "husk" => "Husk",
                        "bloater" => "Bloater",
                        "spitter" => "Spitter",
                        "riot" => "Riot",
                        other => other,
                    };
                    hud.notify(
                        format!("{} nearby!", name),
                        crate::hud::NotificationKind::Warning,
                    );
                }
            }
            ZombieEvent::CampAttacked => {
                let cd = hud.config.horde_events.cooldown_camp_attack_s;
                if hud.cooldowns.try_trigger(crate::hud::EventKind::CampAttack, hud.last_time, cd) {
                    hud.notify(
                        "The camp is under attack!",
                        crate::hud::NotificationKind::Danger,
                    );
                }
            }
        }
    }
}

/// Process director horde and wave events from PlayState.
fn handle_director_events(play: &mut PlaySide, hud: &mut crate::hud::Hud) {
    if let Some(pl) = play.play.as_mut() {
        let horde_events = std::mem::take(&mut pl.pending_horde_events);
        for event in horde_events {
            match event {
                game::director::HordeEvent::CampAttack { .. } => {
                    let cd = hud.config.horde_events.cooldown_camp_attack_s;
                    if hud.cooldowns.try_trigger(crate::hud::EventKind::CampAttack, hud.last_time, cd) {
                        hud.notify("The camp is under attack!", crate::hud::NotificationKind::Danger);
                    }
                }
                game::director::HordeEvent::HordeIncoming { .. } => {
                    let cd = hud.config.horde_events.cooldown_wave_s;
                    if hud.cooldowns.try_trigger(crate::hud::EventKind::WaveIncoming, hud.last_time, cd) {
                        hud.notify("Wave incoming", crate::hud::NotificationKind::Horde);
                    }
                }
                game::director::HordeEvent::PhaseChange { from, to } => {
                    let cd = hud.config.horde_events.cooldown_phase_s;
                    if hud.cooldowns.try_trigger(crate::hud::EventKind::PhaseChange, hud.last_time, cd) {
                        match to {
                            game::director::DirectorState::Wave => {
                                hud.notify("Wave incoming", crate::hud::NotificationKind::Horde);
                            }
                            game::director::DirectorState::Building => {
                                hud.notify("Tension is rising...", crate::hud::NotificationKind::Warning);
                            }
                            game::director::DirectorState::Calm if from == game::director::DirectorState::Relax => {
                                hud.notify("The area has calmed down", crate::hud::NotificationKind::Info);
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }
}
