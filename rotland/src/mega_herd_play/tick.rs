//! Per-frame mega-herd tick: noise, stepping, spawn/despawn wiring, steering and HUD warnings.

use std::collections::HashMap;

use game::influence::InfluenceKind;
use game::wandering_herds::{MegaHerdManager, MegaHerdSpawn};
use game::zombie::ZombieState;
use glam::{Vec2, Vec3};
use physics::PhysicsWorld;
use world::WorldGenerator;

use crate::hud::{Hud, NotificationKind, direction_word_to_target};
use crate::zombies::Zombies;

use super::{MEGA_HERD_ROUTE_BASE, MegaHerdRuntime, NOTICE_RANGE_M};

impl MegaHerdRuntime {
    /// Per-frame tick: applies noises, steps far/near herds, spawns/merges zombies, and updates warnings.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn tick(
        &mut self,
        dt: f32,
        player: Vec3,
        player_in_safe_zone: bool,
        hard_cap: usize,
        noises: &[(Vec3, f32)],
        zombies: &mut Zombies,
        physics: &PhysicsWorld,
        world_gen: &WorldGenerator,
        seed: u64,
        hud: &mut Hud,
        adapt: &mut crate::rot_adapt_play::RotAdaptPlay,
        region: &crate::region_play::RegionPlay,
    ) {
        self.ensure_init(world_gen, seed);
        let Some(mgr) = self.manager.as_mut() else {
            return;
        };
        let player_xz = Vec2::new(player.x, player.z);

        mgr.apply_noises(noises, Some(zombies.influence.grid(InfluenceKind::Noise)));

        sync_active_centroids(mgr, zombies);

        let total_alive = zombies.alive();
        let orders = mgr.step(
            dt,
            player_xz,
            &|herd_id| {
                let route_id = MEGA_HERD_ROUTE_BASE + herd_id;
                zombies
                    .list
                    .iter()
                    .filter(|z| z.herd_route == Some(route_id) && !z.health.is_dead())
                    .count() as u32
            },
            hard_cap,
            total_alive,
            &|x, z| physics.ground_height(x, z).unwrap_or_else(|| world_gen.height(x, z)),
        );

        despawn_herds(&mut self.route_leaders, zombies, orders.despawn_herds);
        spawn_herds(&mut self.route_leaders, mgr, zombies, orders.spawns, player, adapt, region);
        steer_active_herds(
            &self.route_leaders,
            mgr,
            zombies,
            physics,
            world_gen,
            player,
            player_in_safe_zone,
        );
        update_horde_warnings(
            &mut self.last_warn_at,
            &mut self.active_banner,
            mgr,
            hud,
            player,
            player_xz,
        );
    }
}

/// Syncs active centroids from living real members before stepping.
fn sync_active_centroids(mgr: &mut MegaHerdManager, zombies: &Zombies) {
    let active_ids: Vec<u32> = mgr.herds().iter().filter(|h| h.active).map(|h| h.id).collect();
    for herd_id in active_ids {
        let route_id = MEGA_HERD_ROUTE_BASE + herd_id;
        let (mut sum, mut count) = (Vec2::ZERO, 0u32);
        for z in &zombies.list {
            if z.herd_route == Some(route_id) && !z.health.is_dead() {
                sum += Vec2::new(z.position.x, z.position.z);
                count += 1;
            }
        }
        if count > 0 {
            mgr.sync_active_centroid(herd_id, sum / count as f32, None);
        }
    }
}

/// Removes the zombies of herds the manager told us to merge back.
fn despawn_herds(
    route_leaders: &mut HashMap<u32, u64>,
    zombies: &mut Zombies,
    herd_ids: Vec<u32>,
) {
    for herd_id in herd_ids {
        let route_id = MEGA_HERD_ROUTE_BASE + herd_id;
        let ids: Vec<u64> = zombies
            .list
            .iter()
            .filter(|z| z.herd_route == Some(route_id))
            .map(|z| z.id)
            .collect();
        if !ids.is_empty() {
            zombies.despawn(&ids);
        }
        route_leaders.remove(&herd_id);
    }
}

/// Materializes the zombies of the herds the manager asked to spawn.
fn spawn_herds(
    route_leaders: &mut HashMap<u32, u64>,
    mgr: &mut MegaHerdManager,
    zombies: &mut Zombies,
    spawns: Vec<MegaHerdSpawn>,
    player: Vec3,
    adapt: &mut crate::rot_adapt_play::RotAdaptPlay,
    region: &crate::region_play::RegionPlay,
) {
    for spawn in spawns {
        let route_id = MEGA_HERD_ROUTE_BASE + spawn.herd_id;
        let requested = spawn.positions.len();
        let mut spawned_ids = Vec::with_capacity(requested);
        for (pos, kind) in spawn.positions.into_iter().zip(spawn.kinds) {
            // V3 W7: wandering herds take the territory's Rot variant too.
            let spawned = crate::rot_adapt_play::spawn_adapted(adapt, region, zombies, &kind, pos, None);
            if let Some(id) = spawned {
                if let Some(z) = zombies.list.iter_mut().find(|z| z.id == id) {
                    z.herd_route = Some(route_id);
                    z.brain.set_wander_speed(spawn.speed);
                }
                spawned_ids.push(id);
            }
        }
        mgr.reconcile_spawned(spawn.herd_id, requested, spawned_ids.len());
        if let Some((&leader, members)) = spawned_ids.split_first() {
            let leader_pos = zombies
                .list
                .iter()
                .find(|z| z.id == leader)
                .map_or(player, |z| z.position);
            let h_idx = zombies
                .hordes
                .create_horde(leader, members.to_vec(), leader_pos);
            if let Some(h) = zombies.hordes.hordes_mut().get_mut(h_idx) {
                h.speed = spawn.speed;
                h.set_target_pos(Some(spawn.target));
            }
            route_leaders.insert(spawn.herd_id, leader);
        }
    }
}

/// Steers active herds toward their route/lure target, or player when actively engaged outside camp.
fn steer_active_herds(
    route_leaders: &HashMap<u32, u64>,
    mgr: &mut MegaHerdManager,
    zombies: &mut Zombies,
    physics: &PhysicsWorld,
    world_gen: &WorldGenerator,
    player: Vec3,
    player_in_safe_zone: bool,
) {
    let chase_speed = mgr.config().chase_speed_mps;
    let active_herds: Vec<u32> = mgr.herds().iter().filter(|h| h.active).map(|h| h.id).collect();
    for herd_id in active_herds {
        let route_id = MEGA_HERD_ROUTE_BASE + herd_id;
        let chasing = !player_in_safe_zone
            && zombies.list.iter().any(|z| {
                z.herd_route == Some(route_id)
                    && !z.health.is_dead()
                    && z.position.distance(player) <= NOTICE_RANGE_M
                    && matches!(z.brain.state(), ZombieState::Chase | ZombieState::Attack)
            });
        let Some((route_tgt, route_spd)) = mgr.leader_target(herd_id) else {
            continue;
        };
        let (target, speed) = if chasing {
            (player, chase_speed)
        } else {
            let y = physics
                .ground_height(route_tgt.x, route_tgt.y)
                .unwrap_or_else(|| world_gen.height(route_tgt.x, route_tgt.y));
            (Vec3::new(route_tgt.x, y, route_tgt.y), route_spd)
        };
        let leader = route_leaders.get(&herd_id).copied();
        if let Some(lid) = leader
            && let Some(h) = zombies.hordes.hordes_mut().iter_mut().find(|h| h.leader == lid)
        {
            h.speed = speed;
            h.set_target_pos(Some(target));
        }
    }
}

/// Updates the HUD banner and notification when a mega-herd is near.
#[allow(clippy::too_many_arguments)]
fn update_horde_warnings(
    last_warn_at: &mut HashMap<u32, f64>,
    active_banner: &mut Option<String>,
    mgr: &MegaHerdManager,
    hud: &mut Hud,
    player: Vec3,
    player_xz: Vec2,
) {
    let warnings = mgr.nearby_warnings(player_xz);
    if let Some(nearest) = warnings.first() {
        *active_banner = Some(mgr.config().format_hud_banner(nearest.size));
        let world_pos = Vec3::new(nearest.position.x, player.y, nearest.position.y);
        let cd = mgr.config().warning_cooldown_s as f64;
        let last = last_warn_at.get(&nearest.herd_id).copied().unwrap_or(-1000.0);
        if hud.last_time - last >= cd {
            last_warn_at.insert(nearest.herd_id, hud.last_time);
            let dir = direction_word_to_target(player, world_pos);
            hud.notify(
                mgr.config().format_warning(nearest.size, dir),
                NotificationKind::Horde,
            );
            hud.on_horde_near(world_pos);
        }
    } else {
        *active_banner = None;
    }
}
