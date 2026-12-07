//! Stateful path follower with smoothing, corner skip-ahead, repath triggers, and stuck fallback.

use glam::{Vec2, Vec3};

use super::config::NavConfig;
use super::system::NavQuery;

/// Steering result produced by `NavPathFollower::steer_towards`.
#[derive(Clone, Debug, PartialEq)]
pub struct NavAgentOutput {
    /// Immediate target point to steer toward this tick (either a smoothed waypoint or `goal`).
    pub steer_target: Vec3,
    /// True when following a multi-point navmesh detour rather than pure straight-line movement.
    pub using_nav_path: bool,
    /// Active smoothed path waypoints remaining (for debug drawing).
    pub waypoints: Vec<Vec3>,
}

/// Reusable path-following state embedded in dogs, squad companions, and camp survivors.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NavPathFollower {
    waypoints: Vec<Vec3>,
    cursor: usize,
    cached_goal: Vec3,
    cached_revision: u64,
    repath_timer: f32,
    stuck_timer: f32,
    stuck_anchor: Vec3,
    fallback_timer: f32,
    fallback_sign: f32,
    has_initialized: bool,
}

impl NavPathFollower {
    /// Clears cached waypoints (for example when an agent stops moving or changes goal mode).
    pub fn reset(&mut self) {
        self.waypoints.clear();
        self.cursor = 0;
        self.repath_timer = 0.0;
        self.stuck_timer = 0.0;
        self.fallback_timer = 0.0;
        self.has_initialized = false;
    }

    /// Returns the remaining smoothed waypoints ahead of `pos` (including `pos` as start when pathing).
    pub fn active_polyline(&self, pos: Vec3) -> Option<Vec<Vec3>> {
        if self.cursor >= self.waypoints.len() {
            return None;
        }
        let mut pts = Vec::with_capacity(self.waypoints.len() - self.cursor + 1);
        pts.push(pos);
        pts.extend_from_slice(&self.waypoints[self.cursor..]);
        Some(pts)
    }

    /// Computes steering toward `goal`, using `nav` when far or when direct XZ segment isn't trivial,
    /// with corner smoothing, automatic re-pathing, and stuck recovery.
    pub fn steer_towards(
        &mut self,
        pos: Vec3,
        goal: Vec3,
        dt: f32,
        direct_blocked: bool,
        nav: Option<&dyn NavQuery>,
    ) -> NavAgentOutput {
        let Some(nav) = nav else {
            self.reset();
            return NavAgentOutput {
                steer_target: goal,
                using_nav_path: false,
                waypoints: Vec::new(),
            };
        };

        let cfg = nav.config();
        if !self.has_initialized {
            self.stuck_anchor = pos;
            self.has_initialized = true;
            self.fallback_sign = 1.0;
        }

        let flat_dist = Vec2::new(goal.x - pos.x, goal.z - pos.z).length();
        // Open ground with short unobstructed target keeps existing direct movement intact.
        if !direct_blocked && flat_dist <= cfg.direct_distance_m && self.waypoints.is_empty() {
            self.stuck_timer = 0.0;
            self.stuck_anchor = pos;
            self.fallback_timer = 0.0;
            return direct_output(goal);
        }

        self.update_stuck(pos, dt, cfg);

        if let Some(out) = self.fallback_output(pos, goal, dt) {
            return out;
        }

        self.update_path(pos, goal, dt, direct_blocked, nav, cfg);

        self.advance_cursor(pos, cfg);
        let Some(&wp) = self.waypoints.get(self.cursor) else {
            return direct_output(goal);
        };

        let steer_target = self.smoothed_steer_target(pos, wp, cfg);
        let remaining = self.waypoints[self.cursor..].to_vec();
        NavAgentOutput {
            steer_target,
            using_nav_path: true,
            waypoints: remaining,
        }
    }

    /// Lateral probe output while stuck recovery is active.
    fn fallback_output(&mut self, pos: Vec3, goal: Vec3, dt: f32) -> Option<NavAgentOutput> {
        if self.fallback_timer <= 0.0 {
            return None;
        }
        self.fallback_timer = (self.fallback_timer - dt).max(0.0);
        let dir = Vec2::new(goal.x - pos.x, goal.z - pos.z).normalize_or(Vec2::X);
        let perp = Vec2::new(-dir.y, dir.x) * self.fallback_sign;
        let detour = (dir * 0.4 + perp * 0.9).normalize_or(perp);
        // new: DECISIONS 2026-12-06 (short 2.5 m lateral probe during stuck fallback)
        let target = pos + Vec3::new(detour.x, 0.0, detour.y) * 2.5;
        Some(NavAgentOutput {
            steer_target: target,
            using_nav_path: false,
            waypoints: vec![target],
        })
    }

    /// Re-paths when the goal moved, the navmesh changed, the path ran out or the timer expired.
    fn update_path(
        &mut self,
        pos: Vec3,
        goal: Vec3,
        dt: f32,
        direct_blocked: bool,
        nav: &dyn NavQuery,
        cfg: &NavConfig,
    ) {
        self.repath_timer -= dt;
        let goal_moved = Vec2::new(goal.x - self.cached_goal.x, goal.z - self.cached_goal.z).length()
            >= cfg.target_move_repath_m;
        let nav_changed = self.cached_revision != nav.revision();
        let need_repath = self.waypoints.is_empty()
            || self.cursor >= self.waypoints.len()
            || goal_moved
            || (nav_changed && nav.has_tile_at(pos))
            || self.repath_timer <= 0.0;

        if need_repath {
            self.repath_timer = cfg.repath_interval_s;
            self.cached_goal = goal;
            self.cached_revision = nav.revision();
            if let Some(raw) = nav.find_path(pos, goal) {
                self.waypoints = smooth_collinear_waypoints(&raw);
                self.cursor = 0;
            } else if direct_blocked {
                // Keep previous path if still valid; clear only if cursor reached end.
                if self.cursor >= self.waypoints.len() {
                    self.waypoints.clear();
                }
            } else {
                self.waypoints.clear();
            }
        }
    }

    /// Blends slightly toward the following waypoint as we approach the corner.
    fn smoothed_steer_target(&self, pos: Vec3, wp: Vec3, cfg: &NavConfig) -> Vec3 {
        let Some(&next_wp) = self.waypoints.get(self.cursor + 1) else {
            return wp;
        };
        let d = Vec2::new(wp.x - pos.x, wp.z - pos.z).length();
        let blend_zone = cfg.waypoint_reach_m * 2.0;
        if d < blend_zone {
            let t = (1.0 - d / blend_zone).clamp(0.0, 0.5);
            wp.lerp(next_wp, t)
        } else {
            wp
        }
    }

    fn update_stuck(&mut self, pos: Vec3, dt: f32, cfg: &NavConfig) {
        self.stuck_timer += dt;
        if self.stuck_timer < cfg.stuck_check_interval_s {
            return;
        }
        let moved = Vec2::new(pos.x - self.stuck_anchor.x, pos.z - self.stuck_anchor.z).length();
        self.stuck_timer = 0.0;
        self.stuck_anchor = pos;
        if moved < cfg.stuck_min_move_m {
            self.waypoints.clear();
            self.cursor = 0;
            self.repath_timer = 0.0;
            if self.fallback_timer <= 0.0 {
                self.fallback_sign = -self.fallback_sign;
                self.fallback_timer = cfg.fallback_timeout_s.min(1.0);
            }
        }
    }

    fn advance_cursor(&mut self, pos: Vec3, cfg: &NavConfig) {
        while let Some(&wp) = self.waypoints.get(self.cursor) {
            let dist = Vec2::new(wp.x - pos.x, wp.z - pos.z).length();
            let reach = if self.cursor + 1 == self.waypoints.len() {
                cfg.waypoint_reach_m * 0.65
            } else {
                cfg.waypoint_reach_m
            };
            if dist <= reach {
                self.cursor += 1;
            } else {
                break;
            }
        }
    }
}

/// Straight-line steering output toward `goal`.
fn direct_output(goal: Vec3) -> NavAgentOutput {
    NavAgentOutput {
        steer_target: goal,
        using_nav_path: false,
        waypoints: Vec::new(),
    }
}

/// Drops redundant near-collinear interior points so movement stays crisp between corners.
pub fn smooth_collinear_waypoints(raw: &[Vec3]) -> Vec<Vec3> {
    if raw.len() <= 2 {
        return raw.to_vec();
    }
    let mut out = Vec::with_capacity(raw.len());
    out.push(raw[0]);
    for i in 1..raw.len() - 1 {
        let prev = out[out.len() - 1];
        let curr = raw[i];
        let next = raw[i + 1];
        let a = Vec2::new(curr.x - prev.x, curr.z - prev.z);
        let b = Vec2::new(next.x - curr.x, next.z - curr.z);
        if a.length_squared() < 1e-4 {
            continue;
        }
        if b.length_squared() < 1e-4 {
            continue;
        }
        // new: DECISIONS 2026-12-06 (drop interior vertices diverging < ~5.7 deg from straight segment)
        let cos_angle = a.normalize().dot(b.normalize());
        if cos_angle > 0.995 && (curr.y - prev.y).abs() < 0.15 && (next.y - curr.y).abs() < 0.15 {
            continue;
        }
        out.push(curr);
    }
    if let Some(&last) = raw.last() {
        out.push(last);
    }
    out
}

/// Checks if a horizontal physics ray at chest height (`+0.90 m`, above low benches/campfires,
/// cleanly hitting building walls, closed doors, and fences) hits solid geometry before `target`.
pub fn ray_blocked_xz(pos: Vec3, target: Vec3, physics: &physics::PhysicsWorld) -> bool {
    ray_blocked_offset_xz(pos, target, Vec3::ZERO, physics)
}

/// Wide blocking check requiring both the center line and a `±0.35 m` shoulder probe to hit,
/// avoiding deflections from thin `0.15 m` awning posts in open camp layouts while detecting all walls/doors.
pub fn ray_blocked_wide_xz(pos: Vec3, target: Vec3, physics: &physics::PhysicsWorld) -> bool {
    let flat = Vec2::new(target.x - pos.x, target.z - pos.z);
    let Some(dir) = flat.try_normalize() else {
        return false;
    };
    if !ray_blocked_offset_xz(pos, target, Vec3::ZERO, physics) {
        return false;
    }
    // new: DECISIONS 2026-12-06 (0.35 m shoulder width matches human body aperture against posts vs walls)
    let right = Vec3::new(-dir.y, 0.0, dir.x) * 0.35;
    ray_blocked_offset_xz(pos, target, right, physics)
        || ray_blocked_offset_xz(pos, target, -right, physics)
}

fn ray_blocked_offset_xz(
    pos: Vec3,
    target: Vec3,
    offset: Vec3,
    physics: &physics::PhysicsWorld,
) -> bool {
    let flat = Vec2::new(target.x - pos.x, target.z - pos.z);
    let dist = flat.length();
    // new: DECISIONS 2026-12-06 (short clearance + 0.90 m height skips low camp props while hitting walls/doors)
    if dist < 0.6 {
        return false;
    }
    let dir = Vec3::new(flat.x / dist, 0.0, flat.y / dist);
    let origin = pos + offset + Vec3::Y * 0.90;
    if let Some(hit) = physics.raycast(origin, dir, dist) {
        return hit.distance + 0.55 < dist;
    }
    false
}
