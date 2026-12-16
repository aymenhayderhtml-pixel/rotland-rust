//! Update simulation step for Animals.
// Godot: AnimalSpawner.cs, Animal.cs

use glam::Vec3;
use physics::{CharacterMover, PhysicsWorld};
use super::combat::AnimalAttackHit;
use super::player_push::push_out_of_player;
use super::config::AnimalBehaviourData;
use super::instance::AnimalInstance;
use super::manager::{AnimalFrame, AnimalUpdateContext, Animals};
use super::zombie_sense::flee_from_zombies;
use super::motion::AnimalMotion;
use super::spawner::{pick_spawn_spot, plan_herd};

/// Per-tick values shared by every animal in the update loop.
struct AnimalStep<'a, 'ctx> {
    dt: f32,
    ctx: &'a AnimalUpdateContext<'ctx>,
    behaviour: &'a AnimalBehaviourData,
    physics: &'a PhysicsWorld,
    mover: &'a CharacterMover,
}

/// Events collected while updating animals.
#[derive(Default)]
struct AnimalEvents {
    attacks: Vec<AnimalAttackHit>,
    alarms: Vec<(u64, Vec3)>,
    sounds: Vec<(String, Vec3)>,
}

impl Animals {
    // Godot: AnimalSpawner.cs _PhysicsProcess & Animal.cs _PhysicsProcess
    pub fn update(
        &mut self,
        dt: f32,
        ctx: &AnimalUpdateContext,
        physics: &PhysicsWorld,
    ) -> AnimalFrame {
        let mut events = AnimalEvents::default();

        // 1. Spawning & Despawning
        self.spawn_and_despawn(dt, ctx, physics);

        // 2. Process noises
        let b = self.config.behaviour.clone();
        self.process_noises(ctx, &b, &mut events);

        // 2b. R93: deer and other `fleesZombies` species run from live zombies nearby
        self.flee_zombies(ctx, &b, &mut events);

        // 3. Animal AI, combat, and movement
        let step = AnimalStep {
            dt,
            ctx,
            behaviour: &b,
            physics,
            mover: &self.mover,
        };
        for animal in &mut self.list {
            update_animal(animal, &step, &mut events);
        }

        // 4. Herd alarms broadcast
        self.broadcast_alarms(events.alarms, &b);

        AnimalFrame {
            draws: self.draw_states(),
            attacks: events.attacks,
            sounds: events.sounds,
        }
    }

    /// Spawns new animals and retires the ones far from the player.
    fn spawn_and_despawn(
        &mut self,
        dt: f32,
        ctx: &AnimalUpdateContext,
        physics: &PhysicsWorld,
    ) {
        if self.enabled && let Some(player_pos) = ctx.player_position {
            self.despawn_far(player_pos);
            self.play_time += dt;
            if self.play_time >= self.config.spawn.start_delay {
                self.timer -= dt;
                if self.timer <= 0.0 {
                    self.timer = self.config.spawn.interval;
                    let cap = if ctx.is_night {
                        self.config.spawn.night_cap
                    } else {
                        self.config.spawn.day_cap
                    };
                    let room = cap.saturating_sub(self.live_count());
                    if room > 0 {
                        let biome = ctx.biome_name.unwrap_or("forest");
                        let no_spawn = |p| ctx.in_no_spawn_zone.is_some_and(|f| f(p));
                        if let Some((species_id, feet)) = pick_spawn_spot(
                            player_pos,
                            ctx.player_forward,
                            &self.config,
                            biome,
                            &mut self.rng,
                            physics,
                            no_spawn,
                        ) && let Some(sp) = self.config.species(&species_id).cloned() {
                            let herd_spots = plan_herd(
                                &species_id,
                                feet,
                                room,
                                &sp,
                                &mut self.rng,
                                physics,
                                no_spawn,
                            );
                            let herd_id = if herd_spots.len() > 1 {
                                let hid = self.next_herd_id;
                                self.next_herd_id += 1;
                                Some(hid)
                            } else {
                                None
                            };
                            for (pos, model) in herd_spots {
                                self.spawn_at(&species_id, pos, herd_id, Some(&model));
                            }
                        }
                    }
                }
            }
        }
    }

    /// Lets every living animal react to the noises heard this tick.
    fn process_noises(
        &mut self,
        ctx: &AnimalUpdateContext,
        b: &AnimalBehaviourData,
        events: &mut AnimalEvents,
    ) {
        for animal in &mut self.list {
            if animal.is_valid_and_alive() {
                for &(noise_pos, noise_radius) in ctx.noises {
                    if let Some(out) = animal.ai.on_noise(
                        noise_pos,
                        noise_radius,
                        animal.position,
                        &animal.species_data,
                        b,
                    ) {
                        if let Some(threat) = out.herd_alarm
                            && let Some(hid) = animal.herd_id {
                                events.alarms.push((hid, threat));
                            }
                        if let Some(snd) = out.sound_id {
                            events.sounds.push((snd, animal.position));
                        }
                    }
                }
            }
        }
    }

    /// Makes `fleesZombies` species run from live zombies nearby.
    fn flee_zombies(
        &mut self,
        ctx: &AnimalUpdateContext,
        b: &AnimalBehaviourData,
        events: &mut AnimalEvents,
    ) {
        for animal in &mut self.list {
            if animal.is_valid_and_alive()
                && let Some(out) = flee_from_zombies(&mut animal.ai, animal.position, &animal.species_data, b, ctx.zombies)
            {
                if let Some(threat) = out.herd_alarm
                    && let Some(hid) = animal.herd_id {
                        events.alarms.push((hid, threat));
                    }
                if let Some(snd) = out.sound_id {
                    events.sounds.push((snd, animal.position));
                }
            }
        }
    }

    /// Broadcasts herd alarms to every member of the alarmed herd.
    fn broadcast_alarms(&mut self, alarms: Vec<(u64, Vec3)>, b: &AnimalBehaviourData) {
        for (hid, threat) in alarms {
            for animal in &mut self.list {
                if animal.herd_id == Some(hid) && animal.is_valid_and_alive() {
                    let _ = animal.ai.react(threat, true, &animal.species_data, b);
                }
            }
        }
    }
}

/// Updates one animal: death, combat, AI and movement.
fn update_animal(animal: &mut AnimalInstance, step: &AnimalStep, events: &mut AnimalEvents) {
    if animal.is_dead() {
        update_dead_animal(animal, step.mover, step.physics, step.dt);
        return;
    }

    // Zombie combat for boars
    if animal.species_data.danger
        && let Some(c) = &mut animal.ai.combat
    {
        let z_hits = c.fight_zombies(animal.id, animal.position, step.ctx.zombies, &animal.species_data);
        if !z_hits.is_empty() {
            events.attacks.extend(z_hits);
            animal.play_once("attack", 0.8);
        }
    }

    if !animal.ai_paused {
        update_animal_ai(animal, step, events);
    }
    if let Some(p) = step.ctx.player_position {
        animal.position = push_out_of_player(animal.position, animal.species_data.body_radius, p);
    }

    animal.tick_visual(step.dt);
}

/// Lets a dead animal fall, slide and finish its death animation.
fn update_dead_animal(
    animal: &mut AnimalInstance,
    mover: &CharacterMover,
    physics: &PhysicsWorld,
    dt: f32,
) {
    animal.ai.body_left -= dt;
    animal.tick_visual(dt);
    let moved = AnimalMotion::move_and_slide(
        mover,
        physics,
        animal.position,
        Vec3::ZERO,
        Vec3::ZERO,
        animal.velocity.y,
        animal.on_floor,
        dt,
    );
    animal.position = moved.position;
    animal.velocity = moved.velocity;
    animal.on_floor = moved.on_floor;
}

/// Runs the AI think step, combat strike and movement for one living animal.
fn update_animal_ai(
    animal: &mut AnimalInstance,
    step: &AnimalStep,
    events: &mut AnimalEvents,
) {
    let ctx = step.ctx;
    let b = step.behaviour;
    let player_info = ctx.player_position.map(|pos| {
        (
            pos,
            ctx.player_is_crouching,
            ctx.player_is_sprinting,
            ctx.player_is_dead,
            ctx.player_hunting_stealth_bonus,
        )
    });
    let out = animal.ai.think(
        step.dt,
        animal.position,
        animal.yaw,
        player_info,
        &animal.species_data,
        b,
    );

    if let Some(threat) = out.herd_alarm
        && let Some(hid) = animal.herd_id {
            events.alarms.push((hid, threat));
        }
    if let Some(snd) = out.sound_id {
        events.sounds.push((snd, animal.position));
    }
    if let Some((clip, dur)) = out.one_shot {
        animal.play_once(clip, dur);
    } else {
        animal.set_locomotion(out.locomotion);
    }
    if out.attack_strike
        && let (Some(p_pos), Some(c)) = (ctx.player_position, &mut animal.ai.combat)
    {
        let hit = c.strike(animal.id, animal.position, animal.yaw, p_pos, &animal.species_data);
        events.attacks.push(hit);
    }

    // Movement
    let walk_vel = if let Some((target, speed)) = out.wanted_target {
        let (vel, yaw, still_moving) = animal.motion.step(animal.position, animal.yaw, target, speed);
        if still_moving {
            animal.yaw = yaw;
        }
        vel
    } else {
        Vec3::ZERO
    };
    if let Some(wanted_yaw) = out.wanted_yaw {
        animal.yaw = wanted_yaw;
    }
    animal.knock *= (1.0 - 6.0 * step.dt).max(0.0);
    let moved = AnimalMotion::move_and_slide(
        step.mover,
        step.physics,
        animal.position,
        walk_vel,
        animal.knock,
        animal.velocity.y,
        animal.on_floor,
        step.dt,
    );
    animal.position = moved.position;
    animal.velocity = moved.velocity;
    animal.on_floor = moved.on_floor;
}
