//! Simulation tick, locomotion, and player following for Dog.
// Godot: Dog.cs

use glam::Vec3;
use physics::{CharacterMover, PhysicsWorld};

use super::combat::DogBite;
use super::config::DogConfigData;
use super::dog::Dog;
use super::mode::DogMode;
use super::motion::DogMotion;

impl Dog {
    /// Runs one simulation tick of the dog.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn tick(
        &mut self,
        dt: f32,
        player_pos: Option<Vec3>,
        player_forward: Vec3,
        camp_pos: Option<Vec3>,
        cfg: &DogConfigData,
        mover: &CharacterMover,
        physics: &PhysicsWorld,
        zombies: &[(u64, Vec3, bool)],
        animals: &[(u64, Vec3, bool)],
        bites: &mut Vec<DogBite>,
        sounds: &mut Vec<(String, Vec3)>,
        nav: Option<&dyn game_core::nav::NavQuery>,
    ) {
        if self.busy > 0.0 {
            self.busy = (self.busy - dt).max(0.0);
        }

        if self.is_dead() {
            self.body_left -= dt;
            let moved = DogMotion::move_and_slide(
                mover,
                physics,
                self.position,
                Vec3::ZERO,
                Vec3::ZERO,
                self.velocity.y,
                self.on_floor,
                dt,
            );
            self.position = moved.position;
            self.velocity = moved.velocity;
            self.on_floor = moved.on_floor;
            return;
        }

        self.regenerate(dt, cfg);

        let mut one_shot = None;
        self.combat.step(
            self.id,
            self.position,
            &mut self.health,
            dt,
            cfg,
            zombies,
            animals,
            bites,
            sounds,
            &mut one_shot,
        );
        if let Some((clip, dur)) = one_shot {
            self.play_once(clip, dur);
        }

        // Movement towards combat target or following orders
        let walk_vel = if let Some(fight) = self.combat.fight_point(self.position, cfg) {
            self.walk_toward(fight, cfg.run_speed, dt, cfg, mover, physics, nav)
        } else if !self.combat.is_engaged() {
            self.mode_step(dt, player_pos, player_forward, camp_pos, cfg, mover, physics, nav)
        } else {
            self.nav_path.reset();
            self.motion.idle(dt);
            self.speed = 0.0;
            Vec3::ZERO
        };

        self.knock *= (1.0 - 6.0 * dt).max(0.0);
        let moved = DogMotion::move_and_slide(
            mover,
            physics,
            self.position,
            walk_vel,
            self.knock,
            self.velocity.y,
            self.on_floor,
            dt,
        );
        self.position = moved.position;
        self.velocity = moved.velocity;
        self.on_floor = moved.on_floor;

        self.update_visual(cfg);
    }

    #[allow(clippy::too_many_arguments)]
    fn walk_toward(
        &mut self,
        target: Vec3,
        speed: f32,
        dt: f32,
        cfg: &DogConfigData,
        _mover: &CharacterMover,
        physics: &PhysicsWorld,
        nav: Option<&dyn game_core::nav::NavQuery>,
    ) -> Vec3 {
        let blocked = game_core::nav::ray_blocked_xz(self.position, target, physics);
        let nav_out = self.nav_path.steer_towards(self.position, target, dt, blocked, nav);
        let goal_dist = DogMotion::flat(target - self.position).length();
        // Intermediate waypoints can lie closer than `cfg.stop_distance`; project along direction
        // until the final goal is unobstructed and within stop range.
        let motion_target = if nav_out.using_nav_path && (goal_dist > cfg.stop_distance || blocked) {
            let dir = DogMotion::flat(nav_out.steer_target - self.position);
            if let Some(d) = dir.try_normalize() {
                // new: DECISIONS 2026-12-06 (keep stepping smoothly across short intermediate nav waypoints)
                self.position + d * (cfg.stop_distance + 2.0)
            } else {
                nav_out.steer_target
            }
        } else {
            nav_out.steer_target
        };

        let steering = (!nav_out.using_nav_path).then_some(&mut self.steering);
        let (vel, yaw, still_moving) = self.motion.step(
            self.position,
            self.yaw,
            motion_target,
            speed,
            dt,
            cfg,
            steering,
            physics,
        );
        if still_moving {
            self.yaw = yaw;
            self.speed = speed;
        } else {
            self.speed = 0.0;
        }
        vel
    }

    #[allow(clippy::too_many_arguments)]
    fn mode_step(
        &mut self,
        dt: f32,
        player_pos: Option<Vec3>,
        player_forward: Vec3,
        camp_pos: Option<Vec3>,
        cfg: &DogConfigData,
        mover: &CharacterMover,
        physics: &PhysicsWorld,
        nav: Option<&dyn game_core::nav::NavQuery>,
    ) -> Vec3 {
        match self.mode {
            DogMode::Follow => {
                if let Some(goal) = self.order_goal {
                    // V10 N4: an order (Scout ahead, Loot nearby) sends the dog to a point first.
                    let dist = DogMotion::flat(goal - self.position).length();
                    if dist <= cfg.stop_distance.max(1.0) {
                        self.order_goal = None;
                        self.nav_path.reset();
                        self.motion.idle(dt);
                        self.speed = 0.0;
                        Vec3::ZERO
                    } else {
                        let speed = if dist > cfg.catch_up_distance {
                            cfg.run_speed
                        } else {
                            cfg.walk_speed
                        };
                        self.walk_toward(goal, speed, dt, cfg, mover, physics, nav)
                    }
                } else if let Some(p_pos) = player_pos {
                    self.follow_player(p_pos, player_forward, dt, cfg, mover, physics, nav)
                } else {
                    self.nav_path.reset();
                    self.motion.idle(dt);
                    self.speed = 0.0;
                    Vec3::ZERO
                }
            }
            DogMode::Home => self.go_home(camp_pos, dt, cfg, mover, physics, nav),
            DogMode::Kennel => self.go_kennel(camp_pos, dt, cfg, mover, physics, nav),
            DogMode::Stay => {
                self.nav_path.reset();
                self.motion.idle(dt);
                self.speed = 0.0;
                Vec3::ZERO
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn follow_player(
        &mut self,
        player_pos: Vec3,
        player_forward: Vec3,
        dt: f32,
        cfg: &DogConfigData,
        mover: &CharacterMover,
        physics: &PhysicsWorld,
        nav: Option<&dyn game_core::nav::NavQuery>,
    ) -> Vec3 {
        let behind = Self::behind_player(player_pos, player_forward, cfg.follow_distance);
        let from_player = DogMotion::flat(self.position - player_pos).length();

        if from_player > cfg.teleport_distance {
            self.nav_path.reset();
            self.place_at(behind);
            return Vec3::ZERO;
        }

        let speed = if from_player > cfg.catch_up_distance {
            cfg.run_speed
        } else {
            cfg.walk_speed
        };
        self.walk_toward(behind, speed, dt, cfg, mover, physics, nav)
    }

    fn go_home(
        &mut self,
        camp_pos: Option<Vec3>,
        dt: f32,
        cfg: &DogConfigData,
        mover: &CharacterMover,
        physics: &PhysicsWorld,
        nav: Option<&dyn game_core::nav::NavQuery>,
    ) -> Vec3 {
        let Some(camp) = camp_pos else {
            self.mode = DogMode::Stay;
            self.nav_path.reset();
            self.motion.idle(dt);
            self.speed = 0.0;
            return Vec3::ZERO;
        };

        let dist = DogMotion::flat(camp - self.position).length();
        if dist <= cfg.home_arrive_distance {
            self.mode = DogMode::Stay;
            self.nav_path.reset();
            self.motion.idle(dt);
            self.speed = 0.0;
            return Vec3::ZERO;
        }

        let speed = if dist > cfg.catch_up_distance {
            cfg.run_speed
        } else {
            cfg.walk_speed
        };
        self.walk_toward(camp, speed, dt, cfg, mover, physics, nav)
    }

    /// R59-05: walks to the kennel point (passed in as `camp_pos`) and sits there. Keeps the Kennel mode.
    fn go_kennel(
        &mut self,
        kennel_pos: Option<Vec3>,
        dt: f32,
        cfg: &DogConfigData,
        mover: &CharacterMover,
        physics: &PhysicsWorld,
        nav: Option<&dyn game_core::nav::NavQuery>,
    ) -> Vec3 {
        let Some(kennel) = kennel_pos else {
            self.nav_path.reset();
            self.motion.idle(dt);
            self.speed = 0.0;
            return Vec3::ZERO;
        };
        let dist = DogMotion::flat(kennel - self.position).length();
        if dist <= cfg.kennel_arrive_distance {
            self.nav_path.reset();
            self.motion.idle(dt);
            self.speed = 0.0;
            return Vec3::ZERO;
        }
        let speed = if dist > cfg.catch_up_distance { cfg.run_speed } else { cfg.walk_speed };
        self.walk_toward(kennel, speed, dt, cfg, mover, physics, nav)
    }

    pub fn behind_player(player_pos: Vec3, player_forward: Vec3, follow_dist: f32) -> Vec3 {
        let flat_fwd = DogMotion::flat(player_forward);
        let fwd = if flat_fwd.length_squared() < 1e-4 {
            Vec3::NEG_Z
        } else {
            flat_fwd.normalize()
        };
        player_pos - fwd * follow_dist
    }
}
