//! Camp resident state and movement (port of scripts/Settlement/CampResident.cs).

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::camp::chat::CampChatBubble;
use crate::camp::math::CampMath;
use crate::camp::types::{CampEvent, CampJob, CampNext, CampState};

/// Per-frame visual output for drawing a resident via humanoid animator.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResidentOutput {
    pub id: String,
    pub role: String,
    pub model_name: String,
    pub position: Vec3,
    pub yaw: f32,
    pub animation: String,
    pub chat_line: Option<String>,
    pub visible: bool,
}

/// One camp resident's own state (Godot: CampResident.cs).
#[derive(Debug, Clone, PartialEq)]
pub struct CampResident {
    pub index: usize,
    pub id: String,
    pub role: String,
    pub model_name: String,
    pub position: Vec3,
    pub yaw: f32,
    pub state: CampState,
    pub next: CampNext,
    pub goal: Vec3,
    pub timer: f32,
    pub job: CampJob,
    pub work_left: f32,
    pub carry_spot: usize,
    pub seat: Option<usize>,
    pub chat_id: Option<usize>,
    pub last_greet_day: i32,
    pub greets: u32,
    pub greet_target: Vec3,
    pub greet_left: f32,
    pub walk_speed: f32,
    pub tempo_scale: f32,
    pub animation: String,
    pub aim_pose: Option<String>,
    pub bubble: CampChatBubble,
    pub visible: bool,
    pub nav_path: game_core::nav::NavPathFollower,
    /// V10 N3: job speed from morale, profession and traits (1.0 = normal).
    pub work_mult: f32,
}

impl CampResident {
    pub const ARRIVE_DISTANCE: f32 = 0.15;

    #[allow(clippy::too_many_arguments)] // one value per CampResident field, as in Godot
    pub fn new(
        index: usize,
        id: impl Into<String>,
        role: impl Into<String>,
        model_name: impl Into<String>,
        position: Vec3,
        yaw: f32,
        walk_speed: f32,
        tempo_scale: f32,
    ) -> Self {
        Self {
            index,
            id: id.into(),
            role: role.into(),
            model_name: model_name.into(),
            position,
            yaw,
            state: CampState::Idle,
            next: CampNext::Idle,
            goal: position,
            timer: 0.0,
            job: CampJob::None,
            work_left: 0.0,
            carry_spot: 0,
            seat: None,
            chat_id: None,
            last_greet_day: -1,
            greets: 0,
            greet_target: Vec3::ZERO,
            greet_left: 0.0,
            walk_speed,
            tempo_scale,
            animation: "idle".to_string(),
            aim_pose: None,
            bubble: CampChatBubble::new(),
            visible: true,
            nav_path: game_core::nav::NavPathFollower::default(),
            work_mult: 1.0,
        }
    }

    pub fn can_interact(&self) -> bool {
        matches!(self.role.as_str(), "trader" | "banker" | "gunsmith")
    }

    pub fn is_greeting(&self) -> bool {
        self.greet_left > 0.0
    }

    /// Starts a walk to a goal on the ground.
    // Godot: CampResident.cs Walk
    pub fn walk(&mut self, goal: Vec3, next: CampNext, pose: Option<String>) {
        self.goal = goal;
        self.next = next;
        self.state = CampState::Walk;
        self.aim_pose = pose.clone();
        self.animation = pose.unwrap_or_else(|| "walk".to_string());
    }

    /// Stands still for the given seconds.
    // Godot: CampResident.cs Stand
    pub fn stand(
        &mut self,
        state: CampState,
        seconds: f32,
        pose: Option<String>,
        face: Option<Vec3>,
    ) {
        self.state = state;
        self.timer = seconds;
        self.aim_pose = pose.clone();
        if let Some(target) = face {
            self.face_world(target);
        }
        self.set_still(pose);
    }

    /// Sits on the ground facing the fire.
    // Godot: CampResident.cs SitAtFire
    pub fn sit_at_fire(&mut self, fire: Vec3, seconds: f32) {
        self.state = CampState::Fire;
        self.timer = seconds;
        self.aim_pose = None;
        self.face_world(fire);
        self.animation = "sit_ground".to_string();
    }

    /// Hides the body (a resident in bed).
    // Godot: CampResident.cs Hide
    pub fn hide(&mut self) {
        self.state = CampState::Hidden;
        self.aim_pose = None;
        self.visible = false;
        self.bubble.left = 0.0;
        self.animation = "hidden".to_string();
    }

    /// Shows the body again in the morning.
    // Godot: CampResident.cs Show
    pub fn show(&mut self) {
        self.visible = true;
        self.state = CampState::Idle;
        self.timer = 0.0;
        self.animation = "idle".to_string();
    }

    /// Waves once and turns to the player for a short time.
    // Godot: CampResident.cs Greet
    pub fn greet(&mut self, player_pos: Vec3, seconds: f32) {
        self.greet_target = player_pos;
        self.greet_left = seconds;
        self.greets += 1;
        self.animation = "wave".to_string();
    }

    /// Talker or listener pose for a chat.
    // Godot: CampResident.cs SetChatPose
    pub fn set_chat_pose(&mut self, talker: bool) {
        let pose = if talker { "talk" } else { "listen" };
        self.aim_pose = Some(pose.to_string());
        self.animation = pose.to_string();
    }

    /// Ends a fire sit.
    // Godot: CampResident.cs LeaveFire
    pub fn leave_fire(&mut self) {
        self.animation = "idle".to_string();
    }

    /// Speaks a line with speech bubble.
    pub fn say(&mut self, line: impl Into<String>, seconds: f32, fade_seconds: f32) {
        self.bubble.say(line, seconds, fade_seconds);
    }

    /// Advances resident by dt seconds and reports what finished.
    // Godot: CampResident.cs Update
    pub fn update(&mut self, dt: f32) -> CampEvent {
        self.update_with_nav(dt, None, None)
    }

    /// Advances resident with optional navmesh pathing when their goal line is blocked.
    pub fn update_with_nav(
        &mut self,
        dt: f32,
        nav: Option<&dyn game_core::nav::NavQuery>,
        physics: Option<&physics::PhysicsWorld>,
    ) -> CampEvent {
        if self.greet_left > 0.0 {
            self.greet_left -= dt;
            self.face_world(self.greet_target);
            self.animation = "wave".to_string();
            return CampEvent::None;
        }

        match self.state {
            CampState::Walk => {
                if self.move_to_goal(dt, nav, physics) {
                    self.nav_path.reset();
                    CampEvent::Arrived
                } else {
                    CampEvent::None
                }
            }
            CampState::Idle | CampState::Fire | CampState::Work => {
                self.nav_path.reset();
                self.timer -= dt;
                if self.state == CampState::Work && self.job == CampJob::Carrier {
                    self.work_left -= dt * self.work_mult;
                }
                if self.timer <= 0.0 {
                    CampEvent::TimerDone
                } else {
                    CampEvent::None
                }
            }
            _ => {
                self.nav_path.reset();
                CampEvent::None
            }
        }
    }

    /// Turns the body to face a world point (yaw only).
    // Godot: CampResident.cs FaceWorld
    pub fn face_world(&mut self, target: Vec3) {
        self.yaw = CampMath::yaw_toward(self.position, target);
    }

    fn move_to_goal(
        &mut self,
        dt: f32,
        nav: Option<&dyn game_core::nav::NavQuery>,
        physics: Option<&physics::PhysicsWorld>,
    ) -> bool {
        let p = self.position;
        let d = Vec2::new(self.goal.x - p.x, self.goal.z - p.z);
        let dist = d.length();
        if dist <= Self::ARRIVE_DISTANCE {
            self.set_still(self.aim_pose.clone());
            return true;
        }

        let use_nav_check = self.next != CampNext::Hide;
        let blocked = use_nav_check
            && physics.is_some_and(|pw| game_core::nav::ray_blocked_wide_xz(p, self.goal, pw));
        let (steer_target, using_nav) = if use_nav_check
            && nav.is_some()
            && (blocked || self.nav_path.active_polyline(p).is_some())
        {
            let out = self.nav_path.steer_towards(p, self.goal, dt, blocked, nav);
            // Ignore snapped nav paths whose destination falls outside the resident's real goal
            // (e.g., camp spots tucked under awning/canopy colliders).
            let reached_real_goal = out.waypoints.last().is_some_and(|w| {
                // new: DECISIONS 2026-12-06
                Vec2::new(w.x - self.goal.x, w.z - self.goal.z).length() <= 1.2
            });
            if out.using_nav_path && reached_real_goal {
                (out.steer_target, true)
            } else {
                self.nav_path.reset();
                (self.goal, false)
            }
        } else {
            self.nav_path.reset();
            (self.goal, false)
        };

        let sd = Vec2::new(steer_target.x - p.x, steer_target.z - p.z);
        let sdist = sd.length();
        let (dir, move_len) = if sdist > 1e-4 {
            (sd / sdist, dist.min(self.walk_speed * dt))
        } else {
            (d / dist, dist.min(self.walk_speed * dt))
        };
        let delta = Vec3::new(dir.x * move_len, 0.0, dir.y * move_len);
        self.position = if let Some(pw) = physics
            && dt > 0.0
            && using_nav
        {
            // new: DECISIONS 2026-12-06 (human capsule radius 0.3, height 0.8 matching companion mover)
            let mover = physics::CharacterMover::new(0.3, 0.8);
            let moved = mover.move_and_slide(pw, p, delta / dt, dt).position;
            match pw.ground_height(moved.x, moved.z) {
                Some(gy) => Vec3::new(moved.x, gy, moved.z),
                None => moved,
            }
        } else {
            p + delta
        };
        self.face_world(steer_target);
        self.animation = self.aim_pose.clone().unwrap_or_else(|| "walk".to_string());
        false
    }

    fn set_still(&mut self, pose: Option<String>) {
        self.animation = pose.unwrap_or_else(|| "idle".to_string());
    }

    /// Produces the render state for drawing this frame.
    pub fn render_output(&self, player_near: bool) -> ResidentOutput {
        ResidentOutput {
            id: self.id.clone(),
            role: self.role.clone(),
            model_name: self.model_name.clone(),
            position: self.position,
            yaw: self.yaw,
            animation: self.animation.clone(),
            chat_line: if player_near && self.bubble.is_saying() {
                Some(self.bubble.text.clone())
            } else {
                None
            },
            visible: self.visible,
        }
    }
}
