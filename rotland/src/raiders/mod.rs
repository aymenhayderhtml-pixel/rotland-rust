//! Armed human raiders in the world: road checkpoint groups, roaming bands,
//! their shots at the player and zombies, and the loot and reputation of a kill.
//!
//! The rules and the AI state machine are pure and live in `game::raiders`
//! (`game_world/src/raiders/`). This file only wires them to the running world.

mod models;

pub use models::RaiderModels;

use game::raiders::{RaiderConfig, RaiderDeath, RaiderTarget, RaiderWorld, Raiders};
use glam::Vec3;

use crate::app::state::{AudioState, WorldState};
use crate::hud::{Hud, NotificationKind};
use crate::play::PlayState;
use crate::shields::held::{block_bullet, HeldShield};
use crate::zombies::Zombies;

/// Rifle shot sound (`data/sounds.json` weapon table).
const SHOT_SOUND: &str = "rifle_shot";
/// How far around a raider cover points are probed.
const COVER_PROBE_M: f32 = 6.0;
/// Directions probed for cover, degrees.
const COVER_ANGLES_DEG: [f32; 8] = [0.0, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0];

/// One raider frame: spawn/sync, step, apply shots, then hand out deaths.
#[allow(clippy::too_many_arguments)]
pub fn step_raiders(
    dt: f32,
    z: &mut Zombies,
    player: Vec3,
    alive: bool,
    world: &WorldState,
    raiders: &mut Option<Raiders>,
    models: Option<&mut RaiderModels>,
    play_state: Option<&mut PlayState>,
    hud: &mut Hud,
    audio: &mut AudioState,
    bites: &mut Vec<f32>,
    zombie_status: &[(u64, Vec3, bool)],
    shield: &mut Option<HeldShield>,
    forward: [f32; 2],
) {
    let Some(world_gen) = world.world_gen.as_deref() else {
        return;
    };
    if raiders.is_none() {
        match Raiders::from_repo(world_gen.seed() as u64) {
            Ok(squad) => *raiders = Some(squad),
            Err(e) => {
                log::warn!("data/raiders.json: {e}");
                return;
            }
        }
    }
    let Some(squad) = raiders.as_mut() else {
        return;
    };
    let (eye_h, chest_h) = {
        let cfg = squad.config();
        (cfg.eye_height_m, cfg.chest_height_m)
    };

    let ground = |x: f32, z: f32| {
        world
            .physics
            .ground_height(x, z)
            .or(Some(world_gen.height(x, z)))
    };
    let los = |a: Vec3, b: Vec3| {
        let d = b - a;
        let len = d.length();
        len < 0.5 || world.physics.raycast(a, d / len, len - 0.3).is_none()
    };
    let cover = |at: Vec3, threat: Vec3| cover_points(at, threat, &world.physics, eye_h, chest_h);
    let no_spawn = |at: Vec3| {
        world_gen
            .settlements()
            .iter()
            .any(|s| s.contains(at, world_gen.config().safe_zone_padding, world_gen.config()))
    };

    squad.sync(player, world_gen.roads().roads(), &ground, &no_spawn);
    let frame = squad.tick(
        dt,
        &RaiderWorld {
            player,
            player_alive: alive,
            player_visibility: z.player_visibility,
            zombies: zombie_status,
            ground: &ground,
            los: &los,
            cover: &cover,
        },
    );

    for shot in &frame.shots {
        if let Some(a) = audio.audio.as_mut() {
            a.play_at(SHOT_SOUND, shot.from);
        }
        if !shot.hit {
            continue;
        }
        match shot.target {
            RaiderTarget::Player => {
                if alive {
                    hud.on_damage(shot.from);
                    // V10 P3 RG: a raised shield blocks raider bullets from the front (riot stops part).
                    let to = [shot.from.x - player.x, shot.from.z - player.z];
                    let damage = block_bullet(shield, crate::shields::config::shared(), forward, to, shot.damage);
                    bites.push(damage);
                }
            }
            RaiderTarget::Zombie(id) => {
                let mut damage = game::DamageInfo::new(shot.damage);
                damage.hit_point = shot.to;
                damage.damage_type = "raider".to_string();
                let knockback = (shot.to - shot.from).normalize_or_zero() * 1.5;
                z.hit_unclaimed(id, damage, knockback);
            }
        }
    }

    if let Some(m) = models {
        m.advance(dt, Some(&*squad));
    }
    let deaths = squad.take_deaths();
    let cfg = squad.config();
    if let Some(play_state) = play_state {
        for death in &deaths {
            apply_death(death, cfg, play_state, hud);
        }
    }
}

/// Drops a dead raider's loot and moves reputation when the player did it.
fn apply_death(death: &RaiderDeath, cfg: &RaiderConfig, play_state: &mut PlayState, hud: &mut Hud) {
    for (item, count) in &death.loot {
        play_state.drop_on_ground(item, *count, death.position);
    }
    if !death.killed_by_player {
        return;
    }
    play_state
        .camp
        .factions
        .on_npc_killed(&cfg.scrap_raider_faction, &play_state.camp.factions_config);
    let others: Vec<String> = play_state
        .camp
        .factions_config
        .factions
        .iter()
        .map(|f| f.id.clone())
        .filter(|id| id != &cfg.scrap_raider_faction)
        .collect();
    for id in others {
        play_state
            .camp
            .factions
            .add_rep(&id, cfg.other_rep, &play_state.camp.factions_config);
    }
    hud.notify(
        "Scrap Raiders rep down; other factions approve".to_string(),
        NotificationKind::Warning,
    );
}

/// Points around `at` where the threat at `threat` has no line of sight.
fn cover_points(
    at: Vec3,
    threat: Vec3,
    physics: &physics::PhysicsWorld,
    eye_h: f32,
    chest_h: f32,
) -> Vec<Vec3> {
    // Stop just short of the wall so the wall itself is the first hit.
    const WALL_MARGIN_M: f32 = 0.3; // new: DECISIONS 2026-12-10
    let chest = threat + Vec3::Y * chest_h;
    let mut out = Vec::with_capacity(COVER_ANGLES_DEG.len());
    for deg in COVER_ANGLES_DEG {
        let a = deg.to_radians();
        let point = at + Vec3::new(a.cos(), 0.0, a.sin()) * COVER_PROBE_M;
        let eye = point + Vec3::Y * eye_h;
        let d = chest - eye;
        let len = d.length();
        if len > 1.0 && physics.raycast(eye, d / len, len - WALL_MARGIN_M).is_some() {
            out.push(point);
        }
    }
    out
}
