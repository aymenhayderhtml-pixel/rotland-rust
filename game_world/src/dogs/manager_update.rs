//! Simulation update and stray spawning step for Dogs manager.
// Godot: DogManager.cs _PhysicsProcess & StrayDogSpawner.cs Refresh

use glam::Vec3;
use physics::PhysicsWorld;

use super::manager::Dogs;
use super::mode::DogMode;
use super::motion::DogMotion;
use super::stray::{DogPoiSite, StrayDogSpawner};
use super::types::{DogDrawState, DogFrame, DogUpdateContext};
use super::combat::DogBite;
use crate::animals::push_out_of_player;

impl Dogs {
    /// Advances simulation by dt and returns draw states, bites, sounds, toasts.
    // Godot: DogManager.cs _PhysicsProcess
    pub fn update(
        &mut self,
        dt: f32,
        ctx: &DogUpdateContext,
        physics: &PhysicsWorld,
    ) -> DogFrame {
        let mut bites = Vec::new();
        let mut sounds = Vec::new();
        let mut toasts = Vec::new();

        // On player death: pet dog retreats to camp
        // Godot: DogManager.cs OnPlayerDied
        if ctx.player_dead && let Some(dog) = self.dog.as_mut() && !dog.is_dead() {
            dog.set_mode(DogMode::Home);
        }

        if let Some(dog_name) = self.tick_pet_dog(dt, ctx, physics, &mut bites, &mut sounds) {
            self.dead_count += 1;
            toasts.push(format!("{dog_name} died. It is gone for good."));
        }
        // V10 N4: a specialty unlocked this frame changes bite reach, cooldown or pack size.
        self.apply_specialty();

        // Clean up body after bodySeconds
        if let Some(dog) = &self.dog
            && dog.is_dead() && dog.body_left <= 0.0 {
                self.dog = None;
            }

        self.maybe_refresh_strays(dt, ctx);
        self.tick_strays(dt, ctx, physics);

        DogFrame {
            draws: self.collect_draws(ctx.now_hours),
            bites,
            sounds,
            toasts,
        }
    }

    /// Ticks the pet dog; returns its name when it just died.
    fn tick_pet_dog(
        &mut self,
        dt: f32,
        ctx: &DogUpdateContext,
        physics: &PhysicsWorld,
        bites: &mut Vec<DogBite>,
        sounds: &mut Vec<(String, Vec3)>,
    ) -> Option<String> {
        let dog = self.dog.as_mut()?;
        let was_alive = !dog.is_dead();
        // R59-05: a Kennel dog walks to the kennel point instead of the camp
        let walk_to = if dog.mode() == DogMode::Kennel { self.kennel_centre } else { ctx.camp_position };
        let bites_before = dog.bite_count();
        dog.tick(
            dt,
            ctx.player_position,
            ctx.player_forward,
            walk_to,
            &self.config,
            &self.mover,
            physics,
            ctx.zombies,
            ctx.animals,
            bites,
            sounds,
            ctx.nav,
        );
        if let Some(p) = ctx.player_position {
            // new: DECISIONS 2026-12-16 (dog radius 0.4 m, same as the melee target radius)
            dog.position = push_out_of_player(dog.position, 0.4, p);
        }
        // V10 N4: bites train the dog; level 5 unlocks its specialty.
        let new_bites = dog.bite_count().saturating_sub(bites_before) as u32;
        if new_bites > 0 {
            let xp = new_bites * self.orders_cfg.dog_xp_per_bite;
            let seed = dog.id();
            dog.progress_mut().add_xp(xp, seed, &self.orders_cfg);
        }
        if was_alive && dog.is_dead() {
            Some(dog.name.clone())
        } else {
            None
        }
    }

    /// Refreshes stray spawns on a timer while the spawner is enabled.
    fn maybe_refresh_strays(&mut self, dt: f32, ctx: &DogUpdateContext) {
        if self.spawner_enabled && let Some(p_pos) = ctx.player_position {
            self.stray_timer -= dt;
            if self.stray_timer <= 0.0 {
                self.stray_timer = 0.5;
                self.refresh_strays(p_pos, ctx.world_seed, ctx.poi_sites);
            }
        }
    }

    fn tick_strays(&mut self, dt: f32, ctx: &DogUpdateContext, physics: &PhysicsWorld) {
        for stray in &mut self.strays {
            stray.tick(
                dt,
                ctx.player_position,
                ctx.player_sprinting,
                ctx.player_velocity,
                &self.config,
                &self.mover,
                physics,
            );
            if let Some(p) = ctx.player_position {
                stray.position = push_out_of_player(stray.position, 0.4, p);
            }
        }
    }

    /// Builds this frame's draw states for the pet dog and every stray.
    fn collect_draws(&self, now_hours: f64) -> Vec<DogDrawState> {
        let mut draws = Vec::new();
        if let Some(dog) = &self.dog {
            draws.push(DogDrawState {
                id: dog.id,
                model: dog.model.clone(),
                position: dog.position,
                yaw: dog.yaw,
                clip: dog.current_clip.clone(),
                alive: !dog.is_dead(),
                scale: dog.current_scale(now_hours, &self.config),
                is_stray: false,
            });
        }
        for stray in &self.strays {
            draws.push(DogDrawState {
                id: stray.id,
                model: stray.model.clone(),
                position: stray.position,
                yaw: stray.yaw,
                clip: if stray.fleeing { "run".to_string() } else { "sit".to_string() },
                alive: true,
                scale: 1.0,
                is_stray: true,
            });
        }
        draws
    }

    // Godot: StrayDogSpawner.cs Refresh
    pub(super) fn refresh_strays(&mut self, player_pos: Vec3, world_seed: i32, poi_sites: &[DogPoiSite]) {
        // Despawn far strays
        let despawn_sq = self.config.stray_despawn_range * self.config.stray_despawn_range;
        self.strays.retain(|s| DogMotion::flat(s.position - player_pos).length_squared() <= despawn_sq);

        // Spawn for eligible buildings
        let spawn_sq = self.config.stray_spawn_range * self.config.stray_spawn_range;
        for site in poi_sites {
            if self.is_tamed(&site.poi_id) || self.strays.iter().any(|s| s.lot_id == site.poi_id) {
                continue;
            }
            if DogMotion::flat(site.position - player_pos).length_squared() > spawn_sq {
                continue;
            }
            if !StrayDogSpawner::rolls_stray(world_seed, &site.poi_id, &site.building_id, &self.config) {
                continue;
            }
            let sit = StrayDogSpawner::sit_point(site.position, site.yaw, site.half_depth);
            self.spawn_stray_at(&site.poi_id, sit);
        }
    }
}
