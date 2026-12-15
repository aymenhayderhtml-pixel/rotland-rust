//! Zombie spawning around the player: Godot's spawner rules, director waves and the test horde.

use super::PlayState;
use glam::{Vec2, Vec3};
use game::spawner::SpawnContext;
use physics::PhysicsWorld;
use world::WorldGenerator;

use crate::zombies::Zombies;
use game::zombie::pick_or_repick;


mod waves;
impl PlayState {
    fn tier_zombie_mult(&self, tier: u8) -> f32 {
        if tier == 0 {
            return 1.0; // new: DECISIONS 2026-11-25
        }
        self.tier_zombie_mults
            .get((tier - 1) as usize)
            .copied()
            .unwrap_or(1.0) // new: DECISIONS 2026-11-25
    }

    /// Zombies appear and leave around the player by Godot's spawner rules and director waves.
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_tick(
        &mut self,
        dt: f32,
        player: Vec3,
        forward: Vec3,
        night: bool,
        zombies: &mut Zombies,
        physics: &PhysicsWorld,
        world_gen: &WorldGenerator,
        noise_events: usize,
        adapt: &mut crate::rot_adapt_play::RotAdaptPlay,
        region: &crate::region_play::RegionPlay,
    ) {
        if !self.horde_test_spawned && std::env::args().any(|a| a == "--horde-test") {
            self.horde_test_spawned = true;
            self.spawn_test_horde(player, forward, zombies, physics);
        }

        // V10 W6 W5: a night world event makes zombies faster and spawns more of them.
        let event_fx = self.world_events.effects();
        let (event_speed, event_spawn) = event_fx.night_zombie(night);
        zombies.event_speed_mult = event_speed;

        let alive_non_herd = waves::active_non_herd(zombies);
        let p = Vec2::new(player.x, player.z);
        let in_city = world_gen.city().is_some_and(|c| c.contains(p));
        let in_city_core = world_gen.city().is_some_and(|c| c.district_at(p) == Some(world::District::Core));
        let (dir_out, prev_dir_state, cur_dir_state) =
            waves::director_frame(self, dt, night, noise_events, player, zombies, world_gen, in_city);

        let tier = world_gen.tier(player.x, player.z);
        let tier_mult = self.tier_zombie_mult(tier);
        let in_town = world_gen.town_at(player.x, player.z).is_some();
        let metro = self.spawner.config.metro.as_ref().and_then(|cfg| {
            crate::play_metro::metro_profile_at(world_gen, player, night, cfg)
        });
        let metro_ground = |p: Vec3| crate::play_metro::metro_spawn_ground(world_gen, physics, p);
        let in_metro = metro.is_some();
        let ctx = SpawnContext {
            player_position: player,
            player_forward: forward,
            is_night: night,
            alive_zombies: &alive_non_herd,
            settlements: world_gen.settlements(),
            settlement_config: Some(world_gen.config()),
            physics,
            ground_check: if in_metro { Some(&metro_ground) } else { None },
            zombie_amount: self.camp.difficulty.zombie_amount * event_spawn,
            biome_name: Some(world_gen.biome(player.x, player.z).key()),
            tier_mult,
            in_city,
            in_city_core,
            in_town,
            spawn_rate_multiplier: dir_out.spawn_rate_multiplier * event_spawn,
            max_active_multiplier: dir_out.max_active_multiplier * event_spawn,
            special_chance: dir_out.special_chance,
            metro,
        };
        let orders = self.spawner.update(dt, &ctx);
        zombies.despawn(&orders.despawns);
        // V3 W4: forgotten zombies also leave the adapt bookkeeping.
        for id in &orders.despawns {
            zombies.adapt.remove(id);
            adapt.forget(*id);
        }
        for order in orders.spawns {
            let kind = pick_or_repick(&order.type_id, zombies.kind_allowed(&order.type_id, night));
            // V3 W4: the Rot picks this territory's variant: tinted look, resists and keen senses.
            let variant = adapt.spawn_variant(region, order.position, zombies.adapt_roll());
            let model = crate::rot_adapt_play::variant_look(variant);
            let Some(id) = zombies.spawn_kind_look(kind, order.position, model) else {
                continue;
            };
            if variant != game::adapt::Variant::Normal {
                adapt.note_spawn(id, variant);
                zombies.adapt.insert(id, adapt.traits(variant));
            }
        }

        waves::steer_hordes(zombies, world_gen, player);
        waves::handle_director_events(
            self,
            dir_out,
            prev_dir_state,
            cur_dir_state,
            &ctx,
            zombies,
            world_gen,
            physics,
            forward,
            player,
            night,
        );
    }

    /// Spawns a test horde of 12 zombies 60m away for testing/benchmarking.
    pub fn spawn_test_horde(&mut self, player: Vec3, forward: Vec3, zombies: &mut Zombies, physics: &PhysicsWorld) {
        let count = 12;
        let dist = 60.0;
        let mut flat_fwd = Vec3::new(forward.x, 0.0, forward.z);
        if flat_fwd.length_squared() < 1e-4 { flat_fwd = Vec3::NEG_Z; }
        let rot = glam::Quat::from_rotation_y(std::f32::consts::PI);
        let center = player + (rot * flat_fwd.normalize()) * dist;
        let mut spawned = Vec::with_capacity(count);
        for i in 0..count {
            let offset_angle = i as f32 * 2.4;
            let offset_dist = (i as f32).sqrt() * 1.5;
            let pt = center + Vec3::new(offset_angle.cos() * offset_dist, 0.0, offset_angle.sin() * offset_dist);
            let ground_pt = physics.ground_height(pt.x, pt.z).map(|y| Vec3::new(pt.x, y + 0.1, pt.z)).unwrap_or(pt);
            if let Some(id) = zombies.spawn_kind("walker", ground_pt) {
                spawned.push(id);
            }
        }
        if !spawned.is_empty() {
            let leader_id = spawned[0];
            let members = spawned[1..].to_vec();
            let mut horde = game::horde::Horde::new(leader_id, members);
            horde.set_leader_pos(center);
            horde.set_target_pos(Some(player));
            zombies.hordes.hordes.push(horde);
            for &id in &spawned {
                if let Some(z) = zombies.list.iter_mut().find(|z| z.id == id) {
                    z.brain.alert_chase(player);
                }
            }
        }
    }

    /// Spawns camp-night attackers around `camp_center` at distance `spawn_dist`, biased toward
    /// `focus_side` (if any) and assigned S15 tactical routes (`siege_routes`). Returns their IDs.
    #[allow(clippy::too_many_arguments)]
    pub fn spawn_camp_night_attack(
        &mut self,
        size: usize,
        brutes: usize,
        specials: &[String],
        spawn_dist: f32,
        camp_center: Vec3,
        camp_yaw: f32,
        wall_radius: f32,
        spot_out: f32,
        focus_side: Option<game::horde_tactics::CampSide>,
        weakest_side: game::horde_tactics::CampSide,
        zombies: &mut Zombies,
        physics: &PhysicsWorld,
    ) -> Vec<u64> {
        let count = (size + brutes).min(self.spawner_hard_cap().saturating_sub(zombies.alive()));
        if count == 0 {
            return Vec::new();
        }
        let tactics_cfg = zombies.tactics_cfg.clone();
        let side_counts = if spawn_dist > 0.0 {
            game::horde_tactics::siege_side_counts(count, focus_side, &tactics_cfg)
        } else {
            [count, 0, 0, 0]
        };
        let main_side = focus_side.unwrap_or_else(|| {
            let a = self.spawner.rng.range(0.0, std::f32::consts::TAU);
            game::horde_tactics::CampSide::from_local(Vec2::new(a.cos(), a.sin()))
        });
        let mut spawn_sides = Vec::with_capacity(count);
        for (idx, &n) in side_counts.iter().enumerate() {
            let side = game::horde_tactics::CampSide::from_index(idx);
            for _ in 0..n {
                spawn_sides.push(side);
            }
        }

        let mut spawned_ids = Vec::with_capacity(count);
        for (i, side) in spawn_sides.into_iter().enumerate() {
            let ground_pt = if spawn_dist <= 0.0 {
                let offset_angle = i as f32 * 2.4;
                let offset_dist = (i as f32).sqrt() * 1.5;
                let pt = camp_center
                    + Vec3::new(offset_angle.cos() * offset_dist, 0.0, offset_angle.sin() * offset_dist);
                physics
                    .ground_height(pt.x, pt.z)
                    .map(|y| Vec3::new(pt.x, y + 0.1, pt.z))
                    .unwrap_or(pt)
            } else {
                let local_angle = side.local_angle() + self.spawner.rng.range(-0.42, 0.42);
                let dist = spawn_dist + self.spawner.rng.range(-4.0, 4.0);
                let local_x = local_angle.cos() * dist;
                let local_z = local_angle.sin() * dist;
                let pt = game::horde_tactics::to_camp_world(camp_center, camp_yaw, local_x, local_z);
                physics
                    .ground_height(pt.x, pt.z)
                    .map(|y| Vec3::new(pt.x, y + 0.1, pt.z))
                    .unwrap_or(pt)
            };
            let kind = if i < brutes {
                "brute"
            } else if let Some(kind) = specials.get(i - brutes) {
                kind.as_str()
            } else {
                self.spawner
                    .config
                    .pick_type_id_core(&mut self.spawner.rng, true, false)
            };
            if let Some(id) = zombies.spawn_kind(kind, ground_pt) {
                if spawn_dist > 0.0 {
                    let route = game::horde_tactics::plan_attacker_route(
                        id,
                        kind,
                        ground_pt,
                        camp_center,
                        camp_yaw,
                        wall_radius,
                        spot_out,
                        main_side,
                        weakest_side,
                        &tactics_cfg,
                    );
                    zombies.siege_routes.insert(id, route);
                }
                spawned_ids.push(id);
            }
        }
        spawned_ids
    }

    /// Picks a core zombie kind id from `spawner` (used by `setup.siege_count`).
    pub fn pick_core_zombie_kind(&mut self, night: bool) -> &str {
        self.spawner
            .config
            .pick_type_id_core(&mut self.spawner.rng, night, false)
    }
}
