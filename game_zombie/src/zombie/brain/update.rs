//! The per-frame brain update: damage, senses, state thinking, motion and animation.

use glam::Vec3;

use super::super::state::ZombieState;
use super::{AnimClip, BrainInput, BrainOutput, Step, ZombieBrain};

pub(super) const MOVING_SPEED: f32 = 0.1;

impl ZombieBrain {
    pub fn update(&mut self, ctx: &BrainInput<'_>, dt: f32) -> BrainOutput {
        self.just_screamed = false;
        if ctx.is_dead || self.state == ZombieState::Dead {
            self.enter_dead();
            return BrainOutput {
                velocity: Vec3::ZERO,
                yaw: ctx.yaw,
                state: ZombieState::Dead,
                attack_hit: None,
                anim: AnimClip::Die,
                staggered: false,
                scream: false,
                teleport: None,
            };
        }

        let effective_target = if self.effective_safe_zone(ctx) {
            None
        } else {
            ctx.target
        };

        self.stagger_timer = (self.stagger_timer - dt).max(0.0);
        let flinched = match &ctx.took_damage {
            Some(info) => self.on_hit(info, effective_target, ctx.position.y, ctx.leg_hit),
            None => false,
        };
        if let Some(spot) = self.last_audible(ctx) {
            self.hear_noise(spot);
        }
        self.senses
            .update(dt, ctx.position, forward(ctx.yaw), effective_target, ctx.world);

        let step = if self.is_staggered() {
            Step::default()
        } else if let Some(target) = effective_target
            && let Some(stalk) = self.stalker_think(ctx, target, dt)
        {
            stalk
        } else {
            self.think(ctx, dt)
        };

        self.walk_velocity = self.next_walk_velocity(ctx, &step, dt);
        let yaw = self.next_yaw(ctx, dt);
        let teleport = self.steering.take_teleport();
        BrainOutput {
            velocity: self.walk_velocity,
            yaw,
            state: self.state,
            attack_hit: step.hit,
            anim: self.anim_clip(flinched, step.wish),
            staggered: self.is_staggered(),
            scream: self.just_screamed,
            teleport,
        }
    }

    pub(super) fn think(&mut self, ctx: &BrainInput<'_>, dt: f32) -> Step {
        self.time_in_state += dt;
        let effective_target = if self.effective_safe_zone(ctx) {
            None
        } else {
            ctx.target
        };
        if effective_target.is_none() && matches!(self.state, ZombieState::Chase | ZombieState::Attack) {
            self.enter_wander(ctx.position);
            return Step::default();
        }
        if let Some(spot) = self.lure {
            return self.think_lured(ctx, spot, dt);
        }
        match self.state {
            ZombieState::Idle => self.think_idle(ctx, dt),
            ZombieState::Wander => self.think_wander(ctx, dt),
            ZombieState::Investigate => self.think_investigate(ctx, dt),
            ZombieState::Chase => self.think_chase(ctx, dt),
            ZombieState::Attack => self.think_attack(ctx, dt),
            ZombieState::Scream => self.think_scream(ctx, dt),
            ZombieState::Eat => self.think_eat(ctx, dt),
            ZombieState::Bang => self.think_bang(ctx, dt),
            ZombieState::Dead => Step::default(),
        }
    }

    fn anim_clip(&self, flinched: bool, wish: Vec3) -> AnimClip {
        if self.state == ZombieState::Dead {
            return AnimClip::Die;
        }
        if self.is_staggered() || flinched {
            return AnimClip::Hit;
        }
        if self.state == ZombieState::Attack {
            return AnimClip::Attack;
        }
        if self.crawler {
            return AnimClip::Crawl;
        }
        let moving = self.walk_velocity.length() > MOVING_SPEED || wish.length() > MOVING_SPEED;
        match self.state {
            ZombieState::Dead => AnimClip::Die,
            ZombieState::Attack => AnimClip::Attack,
            ZombieState::Scream => AnimClip::Scream,
            ZombieState::Eat => AnimClip::Eat,
            ZombieState::Bang => AnimClip::Bang,
            ZombieState::Chase if moving => AnimClip::Run,
            ZombieState::Wander | ZombieState::Investigate if moving => AnimClip::Walk,
            _ => AnimClip::Idle,
        }
    }
}

fn forward(yaw: f32) -> Vec3 {
    Vec3::new(-yaw.sin(), 0.0, -yaw.cos())
}
