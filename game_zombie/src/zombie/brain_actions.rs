//! State execution for ZombieBrain (port of ZombieAI.cs, ZombieAI.Actions.cs and ZombieWounds.cs).

use glam::Vec3;

use super::brain::{BrainInput, Step, ZombieBrain};
use super::brain_helpers::horizontal_distance;
use super::hideouts::is_under_roof;

const INVESTIGATE_SPEED_FACTOR: f32 = 0.7;
const LOOK_TURN_RATE: f32 = 1.2;
const MAX_WANDER_TIME: f32 = 15.0;

impl ZombieBrain {
    pub(super) fn think_idle(&mut self, ctx: &BrainInput<'_>, dt: f32) -> Step {
        if !self.effective_safe_zone(ctx) && self.senses.can_see() {
            self.spot_player(ctx.target);
            return Step::default();
        }
        if self.check_herd(ctx, dt) {
            return Step::default();
        }
        self.timer -= dt;
        if self.timer <= 0.0 {
            if self.should_eat(ctx) {
                self.enter_eat();
            } else if let Some(goal) = self.hunt_goal
                && self.rng.range(0.0, 1.0) < self.numbers.hunt_chance
            {
                // R79: no sight of the player, but a smell or sound leads somewhere
                self.walk_to_spot(goal);
            } else {
                self.enter_wander(ctx.position);
            }
        }
        Step::default()
    }

    pub(super) fn think_wander(&mut self, ctx: &BrainInput<'_>, dt: f32) -> Step {
        if !self.effective_safe_zone(ctx) && self.senses.can_see() {
            self.spot_player(ctx.target);
            return Step::default();
        }
        if self.check_herd(ctx, dt) {
            return Step::default();
        }
        let speed = if self.crawler {
            self.numbers.crawler_speed
        } else {
            self.numbers.wander_speed
        };
        let (wish, arrived) = self.walk_to_ctx(ctx, self.goal, speed, dt);
        if arrived || self.time_in_state > MAX_WANDER_TIME {
            if let Some(horde_arc) = &self.horde
                && let Ok(mut horde) = horde_arc.lock()
            {
                horde.wander_target = None;
            }
            self.enter_idle();
        }
        Step { wish, hit: None }
    }

    pub(super) fn think_investigate(&mut self, ctx: &BrainInput<'_>, dt: f32) -> Step {
        if !self.effective_safe_zone(ctx) && self.senses.can_see() && !self.bang_on_arrive && !ctx.target_unreachable {
            self.spot_player(ctx.target);
            return Step::default();
        }
        if !self.looking_around {
            let speed = if self.crawler {
                self.numbers.crawler_speed
            } else {
                self.numbers.chase_speed * INVESTIGATE_SPEED_FACTOR
            };
            let (wish, mut arrived) = self.walk_to_ctx(ctx, self.goal, speed, dt);
            if self.bang_on_arrive && horizontal_distance(ctx.position, self.goal) <= 1.5 {
                arrived = true;
            }
            if arrived {
                if self.bang_on_arrive {
                    self.enter_bang();
                    return Step::default();
                }
                self.looking_around = true;
                self.timer = self.numbers.look_around_seconds;
            }
            return Step { wish, hit: None };
        }
        let turned = (self.numbers.look_around_seconds - self.timer) * LOOK_TURN_RATE;
        self.look_point = Some(ctx.position + Vec3::new(turned.sin(), 0.0, turned.cos()));
        self.timer -= dt;
        if self.timer <= 0.0 {
            self.enter_wander(ctx.position);
        }
        Step::default()
    }

    pub(super) fn think_chase(&mut self, ctx: &BrainInput<'_>, dt: f32) -> Step {
        if self.effective_safe_zone(ctx) {
            self.enter_wander(ctx.position);
            return Step::default();
        }
        let Some(target) = ctx.target else {
            return Step::default();
        };
        let tracking = self.senses.can_see() && !ctx.target_unreachable;
        if ctx.target_unreachable || (!tracking && self.senses.memory_expired()) {
            let hidden = self.hideout_override.unwrap_or_else(|| {
                ctx.target_unreachable || is_under_roof(target, ctx.world)
            });
            let spot = if self.senses.last_seen() != Vec3::ZERO {
                self.senses.last_seen()
            } else {
                target
            };
            if ctx.target_unreachable && horizontal_distance(ctx.position, spot) <= 1.5 {
                self.enter_bang();
                return Step::default();
            }
            self.enter_investigate(spot, hidden);
            return Step::default();
        }
        if tracking && horizontal_distance(ctx.position, target) <= self.numbers.attack_range {
            self.enter_attack();
            return Step::default();
        }

        let speed = if self.crawler {
            self.numbers.crawler_speed
        } else {
            self.numbers.chase_speed
        };
        // R79: near a crowd, a chaser walks to its own spot on the ring round the target
        let near_crowd = !ctx.nearby_zombies.is_empty()
            && horizontal_distance(ctx.position, target) <= self.numbers.ring_zone;
        let wish = if let Some(dir) = self.horde_steer {
            dir
        } else {
            match (tracking, ctx.flow_dir) {
                (true, _) if near_crowd => {
                    let spot = target + Vec3::new(self.ring_angle.cos(), 0.0, self.ring_angle.sin()) * self.numbers.ring_radius;
                    self.walk_to_ctx(ctx, spot, speed, dt).0
                }
                (true, Some(dir)) => Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero() * speed,
                (true, None) => self.walk_to_ctx(ctx, target, speed, dt).0,
                (false, _) => {
                    let spot = self.senses.last_seen();
                    self.walk_to_ctx(ctx, spot, speed, dt).0
                }
            }
        };
        Step { wish, hit: None }
    }

    pub(super) fn think_attack(&mut self, ctx: &BrainInput<'_>, dt: f32) -> Step {
        let Some(target) = ctx.target else {
            return Step::default();
        };
        self.look_point = Some(target);
        let hit = self
            .attack
            .update(dt, horizontal_distance(ctx.position, target));
        if !self.attack.is_active() {
            self.enter_chase();
        }
        // R79: hold near the bite reach (a pull back toward the target when the crowd pushes us out)
        let to_target = Vec3::new(target.x - ctx.position.x, 0.0, target.z - ctx.position.z);
        let dist = to_target.length();
        let pull = crate::crowd::hold_pull(
            dist,
            self.numbers.attack_range,
            self.motion.hold_fraction,
            self.motion.pull_per_metre,
            self.numbers.chase_speed,
        );
        let wish = if dist > 1e-3 { to_target / dist * pull } else { Vec3::ZERO };
        Step { wish, hit }
    }

    pub(super) fn think_scream(&mut self, ctx: &BrainInput<'_>, dt: f32) -> Step {
        self.look_point = ctx.target;
        self.timer -= dt;
        if self.timer <= 0.0 {
            self.enter_chase();
        }
        Step::default()
    }

    pub(super) fn think_eat(&mut self, ctx: &BrainInput<'_>, dt: f32) -> Step {
        if !self.effective_safe_zone(ctx) && self.senses.can_see() {
            self.spot_player(ctx.target);
            return Step::default();
        }
        self.timer -= dt;
        if self.timer <= 0.0 {
            self.enter_idle();
        }
        Step::default()
    }

    pub(super) fn think_bang(&mut self, ctx: &BrainInput<'_>, dt: f32) -> Step {
        if !self.effective_safe_zone(ctx) && self.senses.can_see() && !ctx.target_unreachable {
            self.spot_player(ctx.target);
            return Step::default();
        }
        self.timer -= dt;
        if self.timer <= 0.0 {
            self.enter_wander(ctx.position);
            return self.think_wander(ctx, dt);
        }
        Step::default()
    }
}
