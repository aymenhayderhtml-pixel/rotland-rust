//! Pure calendar, ring-geometry, away-damage, and wall-repair helpers.

use std::collections::HashMap;

use glam::{Vec2, Vec3};

use super::config::CampNightsConfig;
use super::state::{CampNightInput, NightZombie};

/// True during camp-night hours (20:00..06:00), matching `frame_world.rs`.
pub fn is_night_hour(hour: f32) -> bool {
    // new: DECISIONS 2026-12-04 (night is 20:00-06:00, matches frame_world.rs)
    !(6.0..20.0).contains(&hour)
}

/// Night index belonging to the evening it started (`hour < 6` belongs to `day - 1`).
pub fn night_day(day: i32, hour: f32) -> i32 {
    // new: DECISIONS 2026-12-04 (night runs 20:00-06:00 and belongs to start day)
    if hour < 6.0 { day - 1 } else { day }
}

/// Smallest multiple of `every.max(1)` that is at least `day.max(1)`.
pub fn first_siege_day(day: i32, every: i32) -> i32 {
    let step = every.max(1);
    let d = day.max(1);
    let rem = d % step;
    if rem == 0 { d } else { d + (step - rem) }
}

/// Hours remaining from `(day, hour)` until nightfall (20:00) of `next_siege_day`.
pub fn hours_until_siege(day: i32, hour: f32, next_siege_day: i32) -> f32 {
    // new: DECISIONS 2026-12-04 (24h day, nightfall at 20:00)
    (next_siege_day - day) as f32 * 24.0 + (20.0 - hour)
}

/// Converts a world point into camp-local XZ coordinates (inverse of `SettlementSite::local`).
pub fn to_local(center: Vec3, yaw: f32, p: Vec3) -> Vec2 {
    let dx = p.x - center.x;
    let dz = p.z - center.z;
    let c = yaw.cos();
    let s = yaw.sin();
    Vec2::new(c * dx - s * dz, s * dx + c * dz)
}

/// Converts camp-local XZ coordinates back into world space at `center.y`.
pub fn to_world(center: Vec3, yaw: f32, x: f32, z: f32) -> Vec3 {
    let c = yaw.cos();
    let s = yaw.sin();
    center + Vec3::new(c * x + s * z, 0.0, -s * x + c * z)
}

/// True when `p` lies strictly inside the square wall ring of half-extent `radius`.
pub fn inside_ring(center: Vec3, yaw: f32, radius: f32, p: Vec3) -> bool {
    let l = to_local(center, yaw, p);
    l.x.abs() < radius && l.y.abs() < radius
}

/// Unsigned distance from `p` to the square wall ring boundary (inside or outside).
pub fn ring_distance(center: Vec3, yaw: f32, radius: f32, p: Vec3) -> f32 {
    let l = to_local(center, yaw, p);
    let ax = l.x.abs();
    let az = l.y.abs();
    if ax < radius && az < radius {
        radius - ax.max(az)
    } else {
        Vec2::new((ax - radius).max(0.0), (az - radius).max(0.0)).length()
    }
}

/// Nearest point `out_m` outside the wall face closest to `from`, clamped 1 m from corners.
pub fn wall_attack_spot(center: Vec3, yaw: f32, radius: f32, from: Vec3, out_m: f32) -> Vec3 {
    let l = to_local(center, yaw, from);
    // new: DECISIONS 2026-12-04 (1 m corner margin so attackers spread along walls)
    let margin = (radius - 1.0).max(0.0);
    let out = radius + out_m;
    if l.x.abs() >= l.y.abs() {
        let sx = if l.x >= 0.0 { out } else { -out };
        let sz = l.y.clamp(-margin, margin);
        to_world(center, yaw, sx, sz)
    } else {
        let sx = l.x.clamp(-margin, margin);
        let sz = if l.y >= 0.0 { out } else { -out };
        to_world(center, yaw, sx, sz)
    }
}

/// Point `inset` meters inside the north gate where Guard teammates hold during attacks.
pub fn guard_anchor_point(center: Vec3, yaw: f32, radius: f32, inset: f32) -> Vec3 {
    to_world(center, yaw, 0.0, -(radius - inset))
}

/// Wall HP lost from an away siege (can reach 0 HP).
pub fn away_siege_damage(hp: f32, max: f32, frac: f32) -> f32 {
    (max.max(0.0) * frac.max(0.0)).min(hp).max(0.0)
}

/// Selects up to `per_press` repair items in `order` needed to restore `missing_hp`.
pub fn repair_take(
    have: &dyn Fn(&str) -> u32,
    missing_hp: f32,
    hp_per_item: &HashMap<String, f32>,
    order: &[String],
    per_press: u32,
) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    let mut missing = missing_hp;
    let mut presses_left = per_press;
    for id in order {
        if missing <= 0.0 || presses_left == 0 {
            break;
        }
        let Some(&hp) = hp_per_item.get(id.as_str()) else {
            continue;
        };
        if hp <= 0.0 {
            continue;
        }
        let bag_count = have(id.as_str());
        if bag_count == 0 {
            continue;
        }
        let need = (missing / hp).ceil().max(0.0) as u32;
        let take = bag_count.min(need).min(presses_left);
        if take > 0 {
            out.push((id.clone(), take));
            missing -= take as f32 * hp;
            presses_left -= take;
        }
    }
    out
}

/// Wall HP per second from one attacker this frame. 0 unless it is banging within reach of the
/// outside of the wall. `bangers` counts the banging attackers so far (capped at `max_wall_attackers`).
pub fn bang_wall_damage(
    cfg: &CampNightsConfig,
    input: &CampNightInput<'_>,
    z: &NightZombie<'_>,
    dt: f32,
    mult: f32,
    bangers: &mut usize,
) -> f32 {
    let near = !inside_ring(input.camp_center, input.camp_yaw, input.wall_radius, z.position)
        && ring_distance(input.camp_center, input.camp_yaw, input.wall_radius, z.position) <= cfg.wall_reach_m;
    if !z.banging || *bangers >= cfg.max_wall_attackers || !near {
        return 0.0;
    }
    *bangers += 1;
    cfg.wall_dps_for(z.kind) * dt * mult
}
