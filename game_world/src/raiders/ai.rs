//! The raider AI state machine: patrol -> alert -> combat -> cover, with zombie fights.
//! Pure math and state changes only: the world is passed in as positions and closures,
//! so the whole machine is unit tested without a game running.

use std::f32::consts::TAU;

use glam::Vec3;

use super::config::RaiderConfig;
use super::rng::RaiderRng;
use super::state::{Raider, RaiderAnim, RaiderState, RaiderTarget};

/// The world as one raider sees it this tick.
pub struct AiInput<'a> {
    pub player: Vec3,
    pub player_alive: bool,
    /// 0..1 stealth visibility: a low value shortens the sight range.
    pub player_visibility: f32,
    /// Living and dead zombies as (id, feet position, dead).
    pub zombies: &'a [(u64, Vec3, bool)],
    /// Points where the current threat cannot see the raider (empty when none were checked).
    pub cover_points: &'a [Vec3],
    /// True when nothing solid blocks the straight line.
    pub los: &'a dyn Fn(Vec3, Vec3) -> bool,
    /// Terrain height at (x, z), if the raider stands on loaded ground.
    pub ground: &'a dyn Fn(f32, f32) -> Option<f32>,
    pub cfg: &'a RaiderConfig,
    pub rng: &'a mut RaiderRng,
}

/// What one raider decided this tick.
#[derive(Clone, Debug, Default)]
pub struct AiOutput {
    /// A shot fired this tick.
    pub shot: Option<RaiderShot>,
    /// Damage a zombie bit out of the raider this tick.
    pub bite_damage: f32,
}

/// One shot: from the raider's eye toward the target's chest. `hit` is the loose accuracy roll.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaiderShot {
    pub raider_id: u64,
    pub from: Vec3,
    pub to: Vec3,
    pub target: RaiderTarget,
    pub damage: f32,
    pub hit: bool,
}

/// Horizontal part of a vector.
fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

/// Flat distance between two points.
fn flat_distance(a: Vec3, b: Vec3) -> f32 {
    flat(a - b).length()
}

/// The yaw that faces from `from` toward `to` (Godot: forward = (-sin yaw, 0, -cos yaw)).
fn yaw_to(from: Vec3, to: Vec3) -> f32 {
    let d = to - from;
    if d.x.abs() + d.z.abs() < 1e-6 {
        return 0.0;
    }
    (-d.x).atan2(-d.z)
}

fn face(r: &mut Raider, target: Vec3) {
    r.yaw = yaw_to(r.position, target);
}

fn face_dir(r: &mut Raider, dir: Vec3) {
    if dir.x.abs() + dir.z.abs() > 1e-6 {
        r.yaw = (-dir.x).atan2(-dir.z);
    }
}

/// Moves the raider on the ground and keeps it on the terrain height.
fn move_raider(r: &mut Raider, velocity: Vec3, dt: f32, ground: &dyn Fn(f32, f32) -> Option<f32>) {
    let step = flat(velocity);
    if step.length_squared() <= 0.0 || dt <= 0.0 {
        return;
    }
    r.position += step * dt;
    if let Some(y) = ground(r.position.x, r.position.z) {
        r.position.y = y;
    }
}

/// Nearest live zombie within `range` of `pos`.
fn nearest_live_zombie(pos: Vec3, range: f32, zombies: &[(u64, Vec3, bool)]) -> Option<u64> {
    zombies
        .iter()
        .filter(|(_, p, dead)| !*dead && flat_distance(*p, pos) <= range)
        .min_by(|a, b| flat_distance(a.1, pos).total_cmp(&flat_distance(b.1, pos)))
        .map(|z| z.0)
}

/// Where a live zombie stands, if it still exists.
fn zombie_position(id: u64, zombies: &[(u64, Vec3, bool)]) -> Option<Vec3> {
    zombies
        .iter()
        .find(|(zid, _, dead)| *zid == id && !*dead)
        .map(|(_, p, _)| *p)
}

/// Whether the raider notices the player: inside the stealth-shortened sight range,
/// inside the view cone, and with an open line to the player's chest.
fn sees_player(r: &Raider, input: &AiInput) -> bool {
    if !input.player_alive {
        return false;
    }
    let cfg = input.cfg;
    let to = flat(input.player - r.position);
    let dist = to.length();
    let visibility = input
        .player_visibility
        .clamp(0.0, 1.0)
        .max(cfg.min_visibility.clamp(0.0, 1.0));
    if dist > cfg.sight_range_m * visibility {
        return false;
    }
    if dist > 1.5 {
        let forward = game_core::dir::yaw_forward(r.yaw);
        let cos_half = (cfg.sight_front_deg.to_radians() * 0.5).cos();
        if forward.dot(to / dist) < cos_half {
            return false;
        }
    }
    let eye = r.position + Vec3::Y * cfg.eye_height_m;
    let chest = input.player + Vec3::Y * cfg.chest_height_m;
    (input.los)(eye, chest)
}

/// Runs one tick of one raider and returns its shot and any bite it took.
pub fn step_ai(r: &mut Raider, dt: f32, input: &mut AiInput) -> AiOutput {
    let mut out = AiOutput::default();
    if r.state == RaiderState::Dead {
        r.death_timer += dt;
        r.anim = RaiderAnim::Die;
        return out;
    }
    let cfg = input.cfg;
    let sees = sees_player(r, input);
    let nearest_zombie = nearest_live_zombie(r.position, cfg.zombie_engage_range_m, input.zombies);

    // A zombie in reach bites on its own clock, whatever the raider is doing.
    if nearest_live_zombie(r.position, cfg.zombie_bite_range_m, input.zombies).is_some() {
        r.bite_timer -= dt;
        if r.bite_timer <= 0.0 {
            r.bite_timer = cfg.zombie_bite_interval_s;
            out.bite_damage = cfg.zombie_bite_damage;
        }
    } else {
        // No zombie in reach: the next bite comes quickly once one is.
        r.bite_timer = r.bite_timer.min(cfg.zombie_bite_interval_s * 0.25);
    }

    match r.state {
        RaiderState::Patrol => step_patrol(r, dt, input, sees, nearest_zombie),
        RaiderState::Alert => step_alert(r, dt, input, sees),
        RaiderState::Combat => step_combat(r, dt, input, sees, &mut out),
        RaiderState::Cover => step_cover(r, dt, input, &mut out),
        RaiderState::Dead => {}
    }
    out
}

fn step_patrol(
    r: &mut Raider,
    dt: f32,
    input: &mut AiInput,
    sees: bool,
    nearest_zombie: Option<u64>,
) {
    let cfg = input.cfg;
    if sees {
        r.state = RaiderState::Alert;
        r.target = Some(RaiderTarget::Player);
        r.state_timer = cfg.alert_seconds;
        r.anim = RaiderAnim::Aim;
        face(r, input.player);
        return;
    }
    if let Some(zid) = nearest_zombie {
        r.state = RaiderState::Combat;
        r.target = Some(RaiderTarget::Zombie(zid));
        r.lost_timer = 0.0;
        r.fire_timer = cfg.fire_interval_s * 0.5;
        return;
    }
    let to = flat(r.patrol_point - r.position);
    if to.length() < 0.8 {
        r.anim = RaiderAnim::Idle;
        r.state_timer -= dt;
        if r.state_timer <= 0.0 {
            r.state_timer = input
                .rng
                .range_f32(cfg.patrol_pause_min_s, cfg.patrol_pause_max_s);
            let angle = input.rng.range_f32(0.0, TAU);
            let dist = input.rng.range_f32(2.0, cfg.patrol_radius_m.max(2.0));
            r.patrol_point = r.home + Vec3::new(angle.cos() * dist, 0.0, angle.sin() * dist);
        }
        return;
    }
    let dir = to.normalize_or_zero();
    move_raider(r, dir * cfg.patrol_speed_mps, dt, input.ground);
    face_dir(r, dir);
    r.anim = RaiderAnim::Walk;
}

fn step_alert(r: &mut Raider, dt: f32, input: &mut AiInput, sees: bool) {
    face(r, input.player);
    r.anim = RaiderAnim::Aim;
    r.state_timer -= dt;
    if r.state_timer > 0.0 {
        return;
    }
    if sees {
        r.state = RaiderState::Combat;
        r.lost_timer = 0.0;
        r.fire_timer = input.cfg.fire_interval_s * 0.5;
    } else {
        back_to_patrol(r);
    }
}

fn step_combat(r: &mut Raider, dt: f32, input: &mut AiInput, sees: bool, out: &mut AiOutput) {
    let cfg = input.cfg;
    let target = match r.target {
        Some(RaiderTarget::Player) if input.player_alive => {
            Some((RaiderTarget::Player, input.player))
        }
        Some(RaiderTarget::Zombie(id)) => {
            zombie_position(id, input.zombies).map(|p| (RaiderTarget::Zombie(id), p))
        }
        _ => None,
    };
    let Some((target, target_pos)) = target else {
        r.lost_timer += dt;
        if r.lost_timer > cfg.lose_target_seconds {
            back_to_patrol(r);
        }
        return;
    };

    // The player can slip out of sight; zombies are tracked by their position.
    if target == RaiderTarget::Player {
        if sees {
            r.lost_timer = 0.0;
        } else {
            r.lost_timer += dt;
            if r.lost_timer > cfg.lose_target_seconds {
                back_to_patrol(r);
                return;
            }
        }
    } else {
        r.lost_timer = 0.0;
    }

    face(r, target_pos);
    let to = flat(target_pos - r.position);
    let dist = to.length();
    let dir = to.normalize_or_zero();

    // Hurt raiders run for a point the threat cannot see.
    if r.health_fraction() < cfg.cover_below_health_frac
        && let Some(cover) = nearest_point(r.position, input.cover_points)
    {
        r.state = RaiderState::Cover;
        r.cover_point = Some(cover);
        r.cover_timer = cfg.cover_seconds;
        r.anim = RaiderAnim::Run;
        return;
    }

    if dist > cfg.preferred_range_m {
        move_raider(r, dir * cfg.chase_speed_mps, dt, input.ground);
        r.anim = RaiderAnim::Run;
    } else if dist < cfg.preferred_range_m * 0.4 {
        move_raider(r, -dir * cfg.chase_speed_mps, dt, input.ground);
        r.anim = RaiderAnim::Walk;
    } else {
        r.anim = RaiderAnim::Aim;
    }

    r.fire_timer -= dt;
    let eye = r.position + Vec3::Y * cfg.eye_height_m;
    let aim = target_pos + Vec3::Y * cfg.chest_height_m;
    if r.fire_timer <= 0.0 && dist <= cfg.fire_range_m && (input.los)(eye, aim) {
        r.fire_timer = cfg.fire_interval_s * input.rng.range_f32(0.85, 1.15);
        let hit_chance = match target {
            RaiderTarget::Player => cfg.hit_chance,
            RaiderTarget::Zombie(_) => cfg.zombie_hit_chance,
        };
        out.shot = Some(RaiderShot {
            raider_id: r.id,
            from: eye,
            to: aim,
            target,
            damage: cfg.shot_damage,
            hit: input.rng.next_f32() < hit_chance,
        });
        r.anim = RaiderAnim::Fire;
    }
}

fn step_cover(r: &mut Raider, dt: f32, input: &mut AiInput, _out: &mut AiOutput) {
    r.cover_timer -= dt;
    let Some(point) = r.cover_point else {
        r.state = RaiderState::Combat;
        return;
    };
    let to = flat(point - r.position);
    if to.length() > 0.6 {
        let dir = to.normalize_or_zero();
        move_raider(r, dir * input.cfg.chase_speed_mps, dt, input.ground);
        face_dir(r, dir);
        r.anim = RaiderAnim::Run;
    } else {
        r.anim = RaiderAnim::Aim;
    }
    if r.cover_timer <= 0.0 {
        r.state = RaiderState::Combat;
        r.cover_point = None;
    }
}

/// The nearest of the candidate points, if any.
fn nearest_point(from: Vec3, points: &[Vec3]) -> Option<Vec3> {
    points
        .iter()
        .copied()
        .min_by(|a, b| flat_distance(*a, from).total_cmp(&flat_distance(*b, from)))
}

fn back_to_patrol(r: &mut Raider) {
    r.state = RaiderState::Patrol;
    r.target = None;
    r.lost_timer = 0.0;
    r.cover_point = None;
    r.state_timer = 0.0;
    r.anim = RaiderAnim::Idle;
}
