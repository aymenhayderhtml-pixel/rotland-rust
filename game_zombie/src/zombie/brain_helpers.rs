//! Helper transitions, hit reaction, herd check, and walk steering for `ZombieBrain`.

use glam::{Vec2, Vec3};
use physics::PhysicsWorld;

use super::brain::{BrainInput, Step, ZombieBrain};
use super::herd::find_chasing_near;
use super::senses::hears;
use super::state::ZombieState;
use game_core::damage::DamageInfo;

impl ZombieBrain {
    pub(super) fn on_hit(
        &mut self,
        info: &DamageInfo,
        target: Option<Vec3>,
        feet_y: f32,
        ctx_leg_hit: bool,
    ) -> bool {
        let strong = info.amount >= self.numbers.strong_hit_damage;
        if strong {
            self.stagger_timer = self.stagger_timer.max(self.numbers.stagger_seconds);
        }
        if let Some(spot) = target {
            self.senses.notice_at(spot);
        }

        let is_leg = ctx_leg_hit
            || info.leg_hit
            || (info.hit_point != Vec3::ZERO && (info.hit_point.y - feet_y) < self.numbers.leg_hit_height);
        if is_leg && !self.crawler {
            self.leg_hits += 1;
            if self.leg_hits >= self.numbers.leg_hits_to_crawl || info.amount >= self.numbers.strong_hit_damage {
                self.crawler = true;
            }
        }

        self.alert();
        !strong
    }

    fn alert(&mut self) {
        if matches!(
            self.state,
            ZombieState::Chase | ZombieState::Attack | ZombieState::Dead
        ) {
            return;
        }
        self.enter_chase();
    }

    pub(super) fn last_audible(&self, ctx: &BrainInput<'_>) -> Option<Vec3> {
        ctx.heard
            .iter()
            .rev()
            .find(|n| hears(ctx.position, n, self.numbers.hearing_multiplier))
            .map(|n| n.position)
    }

    pub(super) fn hear_noise(&mut self, spot: Vec3) {
        if self.state.ignores_noise() {
            return;
        }
        self.enter_investigate(spot, false);
    }

    pub(super) fn spot_player(&mut self, target: Option<Vec3>) {
        if self.is_screamer && !self.has_screamed {
            self.has_screamed = true;
            self.enter_scream(target);
        } else if self.rng.range(0.0, 1.0) < self.scream_chance {
            self.enter_scream(target);
        } else {
            self.enter_chase();
        }
    }

    pub(super) fn check_herd(&mut self, ctx: &BrainInput<'_>, dt: f32) -> bool {
        if self.effective_safe_zone(ctx) {
            return false;
        }
        self.herd_timer -= dt;
        if self.herd_timer > 0.0 {
            return false;
        }
        self.herd_timer = self.numbers.herd_check_seconds;
        if let Some(leader) = find_chasing_near(ctx.position, ctx.nearby_zombies, self.numbers.herd_radius) {
            self.senses.notice_at(leader.last_seen);
            self.enter_chase();
            return true;
        }
        false
    }

    pub(super) fn should_eat(&mut self, ctx: &BrainInput<'_>) -> bool {
        if let Some(forced) = self.eat_chance_override {
            return self.rng.range(0.0, 1.0) < forced;
        }
        let near_corpse = ctx
            .corpses
            .iter()
            .any(|c| Vec2::new(c.x - ctx.position.x, c.z - ctx.position.z).length() <= self.numbers.corpse_spot_radius);
        let chance = if near_corpse {
            self.numbers.eat_near_corpse_chance
        } else {
            self.numbers.eat_random_chance
        };
        self.rng.range(0.0, 1.0) < chance
    }

    /// R53: chase a lure point (the owned horse). Never attacks: the horse's hits are dealt by the
    /// horse danger pass, so a lured zombie cannot bite the player.
    pub(super) fn think_lured(&mut self, ctx: &BrainInput<'_>, spot: Vec3, dt: f32) -> Step {
        if self.state != ZombieState::Chase {
            self.enter_chase();
        }
        let speed = if self.crawler {
            self.numbers.crawler_speed
        } else {
            self.numbers.chase_speed
        };
        let wish = self.walk_to_ctx(ctx, spot, speed, dt).0;
        Step { wish, hit: None }
    }

    pub(super) fn walk_to_ctx(
        &mut self,
        ctx: &BrainInput<'_>,
        goal: Vec3,
        speed: f32,
        dt: f32,
    ) -> (Vec3, bool) {
        if self.far_kinematic {
            return crate::far_lod::walk_direction_kinematic(
                ctx.position,
                goal,
                speed,
                ctx.water_depth,
            );
        }
        self.walk_to(ctx.position, goal, speed, ctx.world, dt, ctx.water_depth)
    }

    pub(super) fn walk_to(
        &mut self,
        from: Vec3,
        goal: Vec3,
        speed: f32,
        world: &PhysicsWorld,
        dt: f32,
        water: Option<&dyn Fn(Vec3) -> f32>,
    ) -> (Vec3, bool) {
        self.steering.set_target(goal);
        self.steering.follow(from, speed, dt, world, water)
    }
}

pub(super) fn horizontal_distance(a: Vec3, b: Vec3) -> f32 {
    Vec3::new(a.x - b.x, 0.0, a.z - b.z).length()
}
