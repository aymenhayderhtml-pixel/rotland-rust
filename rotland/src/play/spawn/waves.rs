//! The spawn tick's pieces: the director frame, active-zombie list, herd steering and wave spawning.

use glam::Vec3;
use game::director::{DirectorEvent, DirectorInput, DirectorOutput, DirectorState, HordeEvent};
use game::spawner::SpawnContext;
use game::spawner_config::ActiveZombie;
use game::zombie::pick_or_repick;
use physics::PhysicsWorld;
use world::WorldGenerator;

use crate::play::PlayState;
use crate::zombies::Zombies;

/// The active zombies that are not in a herd, for the spawner's context.
pub(super) fn active_non_herd(zombies: &Zombies) -> Vec<ActiveZombie> {
    zombies
        .list
        .iter()
        .filter(|z| !z.health.is_dead() && z.herd_route.is_none())
        .map(|z| {
            let mut a = game::spawner_config::ActiveZombie::new(z.id, z.position);
            a.is_chasing = matches!(
                z.brain.state(),
                game::zombie::ZombieState::Chase | game::zombie::ZombieState::Attack
            );
            a
        })
        .collect()
}

/// Runs the director for this frame; returns its output and the state before and after.
#[allow(clippy::too_many_arguments)]
pub(super) fn director_frame(
    play: &mut PlayState,
    dt: f32,
    night: bool,
    noise_events: usize,
    player: Vec3,
    zombies: &Zombies,
    world_gen: &WorldGenerator,
    in_city: bool,
) -> (DirectorOutput, DirectorState, DirectorState) {
    let player_in_camp = world_gen
        .settlements()
        .first()
        .is_some_and(|s| s.contains(player, 0.0, world_gen.config()));
    let zombies_near = zombies.active().iter().filter(|z| (z.position - player).length_squared() < 900.0).count();
    let kills_since = (zombies.total_kills - play.last_total_kills) as u32;
    play.last_total_kills = zombies.total_kills;

    let dir_input = DirectorInput {
        dt,
        is_night: night,
        player_health: play.player_health,
        recent_kills: kills_since,
        zombies_near,
        in_city,
        player_in_camp,
        noise_events,
    };
    let prev_dir_state = play.director.state();
    let dir_out = play.director.update(&dir_input);
    let cur_dir_state = play.director.state();
    (dir_out, prev_dir_state, cur_dir_state)
}

/// Street herds steer themselves (play_metro.rs); only director hordes hunt the player here.
pub(super) fn steer_hordes(zombies: &mut Zombies, world_gen: &WorldGenerator, player: Vec3) {
    let herd_ids: std::collections::HashSet<u64> =
        zombies.list.iter().filter(|z| z.herd_route.is_some()).map(|z| z.id).collect();
    for horde in zombies.hordes.hordes_mut() {
        if horde.target_pos.is_some() && !herd_ids.contains(&horde.leader) {
            let near_camp = world_gen.settlements().iter().any(|s| {
                horde.target_pos.is_some_and(|t| (t - s.center).length_squared() < 900.0)
            });
            if !near_camp {
                horde.set_target_pos(Some(player));
            }
        }
    }
}

/// Turns this frame's director events into HUD notices and spawned wave hordes.
#[allow(clippy::too_many_arguments)]
pub(super) fn handle_director_events(
    play: &mut PlayState,
    dir_out: DirectorOutput,
    prev_dir_state: DirectorState,
    cur_dir_state: DirectorState,
    ctx: &SpawnContext<'_>,
    zombies: &mut Zombies,
    world_gen: &WorldGenerator,
    physics: &PhysicsWorld,
    forward: Vec3,
    player: Vec3,
    night: bool,
) {
    if prev_dir_state != cur_dir_state {
        let phase_evt = HordeEvent::PhaseChange { from: prev_dir_state, to: cur_dir_state };
        play.pending_horde_events.push(phase_evt);
    }
    let special_chance = dir_out.special_chance;
    for event in dir_out.events {
        let (event_size, is_camp_attack, hud_event) = match event {
            DirectorEvent::WaveStart { size, .. } => (size, false, HordeEvent::HordeIncoming { size }),
            DirectorEvent::CampAttack { size } => (size, true, HordeEvent::CampAttack { size }),
        };
        play.pending_horde_events.push(hud_event);
        spawn_wave(
            play,
            &event,
            event_size,
            is_camp_attack,
            special_chance,
            ctx,
            zombies,
            world_gen,
            physics,
            forward,
            player,
            night,
        );
    }
}

/// Spawns one director wave around the player (or at the camp gate) and alerts its horde.
#[allow(clippy::too_many_arguments)]
fn spawn_wave(
    play: &mut PlayState,
    event: &DirectorEvent,
    event_size: usize,
    is_camp_attack: bool,
    special_chance: f32,
    ctx: &SpawnContext<'_>,
    zombies: &mut Zombies,
    world_gen: &WorldGenerator,
    physics: &PhysicsWorld,
    forward: Vec3,
    player: Vec3,
    night: bool,
) {
    let cap = play.spawner.calculate_cap(ctx);
    let current_alive = zombies.alive();
    let available_slots = cap.saturating_sub(current_alive);
    let count = event_size.min(available_slots);

    if count > 0 {
        let target = if is_camp_attack {
            let camp_gate = world_gen.settlements().first().map(|site| {
                let half = world_gen.config().safe_zone_half;
                site.center + site.local(0.0, 0.0, -half)
            }).unwrap_or(player);
            Some(camp_gate)
        } else {
            Some(player)
        };

        let angle_mag = play.spawner.rng.range(play.spawner.config.out_of_view_angle_deg, 180.0);
        let sign = if play.spawner.rng.next_bool() { 1.0 } else { -1.0 };
        let angle = angle_mag * sign;
        let dist = play.spawner.rng.range(70.0, 90.0);
        let mut flat_fwd = Vec3::new(forward.x, 0.0, forward.z);
        if flat_fwd.length_squared() < 1e-4 { flat_fwd = Vec3::NEG_Z; }
        let rot = glam::Quat::from_rotation_y(angle.to_radians());
        let spawn_center = player + (rot * flat_fwd.normalize()) * dist;

        let mut spawned_ids = Vec::with_capacity(count);
        for i in 0..count {
            let offset_angle = i as f32 * 2.4;
            let offset_dist = (i as f32).sqrt() * 1.5;
            let pt = spawn_center + Vec3::new(offset_angle.cos() * offset_dist, 0.0, offset_angle.sin() * offset_dist);
            let ground_pt = physics.ground_height(pt.x, pt.z).map(|y| Vec3::new(pt.x, y + 0.1, pt.z)).unwrap_or(pt);

            let kind = if (night || ctx.in_city)
                && special_chance > 0.0
                && play.spawner.rng.range(0.0, 1.0) < special_chance
            {
                let specials = ["brute", "screamer", "crawler"];
                let idx = (play.spawner.rng.next_f32() * specials.len() as f32).min(specials.len() as f32 - 1.0) as usize;
                specials[idx]
            } else {
                play.spawner.config.pick_type_id_core(&mut play.spawner.rng, night, ctx.in_city_core)
            };
            let kind = pick_or_repick(kind, zombies.kind_allowed(kind, night));

            if let Some(id) = zombies.spawn_kind(kind, ground_pt) {
                spawned_ids.push(id);
            }
        }

        if !spawned_ids.is_empty() {
            let leader_pos = spawn_center;
            if let Some(h_idx) = zombies.hordes.create_from_wave(event, &spawned_ids, leader_pos)
                && let Some(h) = zombies.hordes.hordes_mut().get_mut(h_idx)
            {
                h.set_target_pos(target);
            }
            for &id in &spawned_ids {
                if let Some(z) = zombies.list.iter_mut().find(|z| z.id == id)
                    && let Some(t) = target
                {
                    z.brain.alert_chase(t);
                }
            }
        }
    }
}
