//! Attacker routing by role and siege spawn-side distribution.

use glam::{Vec2, Vec3};

use super::super::config::HordeTacticsConfig;
use super::camp_side::{outer_corner_waypoint, side_wall_spot, to_camp_local, CampSide};

/// Role of an attacker's tactical route (also used by F1 debug view).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteRole {
    Main,
    Flank,
    WeakWall,
}

/// Planned route for one siege attacker: optional corner waypoint then target wall spot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttackerRoute {
    pub role: RouteRole,
    pub target_side: CampSide,
    pub waypoint: Option<Vec3>,
    pub wall_spot: Vec3,
}

/// Deterministic unit hash in `[0, 1)` from `zombie_id`.
pub fn id_unit_hash(id: u64) -> f32 {
    let mut z = id.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

/// Plans an attacker's tactical route by zombie kind (`runner` flanks, `brute` hits weakest wall).
#[allow(clippy::too_many_arguments)]
pub fn plan_attacker_route(
    zombie_id: u64,
    kind: &str,
    spawn_pos: Vec3,
    camp_center: Vec3,
    camp_yaw: f32,
    wall_radius: f32,
    attack_spot_out_m: f32,
    main_side: CampSide,
    weakest_side: CampSide,
    cfg: &HordeTacticsConfig,
) -> AttackerRoute {
    let local = to_camp_local(camp_center, camp_yaw, spawn_pos);
    let spawn_side = CampSide::from_local(local);
    let roll = id_unit_hash(zombie_id);
    let spread_roll = id_unit_hash(zombie_id.wrapping_mul(31).wrapping_add(7)) * 2.0 - 1.0;
    let geom = RouteGeom { camp_center, camp_yaw, wall_radius, attack_spot_out_m };

    if let Some(route) = plan_flank_route(zombie_id, kind, roll, spread_roll, spawn_side, &geom, cfg) {
        return route;
    }

    if let Some(route) =
        plan_weak_wall_route(zombie_id, kind, spread_roll, spawn_side, weakest_side, &geom, cfg)
    {
        return route;
    }

    plan_main_route(local, spawn_side, main_side, &geom)
}

/// Camp geometry shared by the route planners.
struct RouteGeom {
    camp_center: Vec3,
    camp_yaw: f32,
    wall_radius: f32,
    attack_spot_out_m: f32,
}

#[allow(clippy::too_many_arguments)]
fn plan_flank_route(
    zombie_id: u64,
    kind: &str,
    roll: f32,
    spread_roll: f32,
    spawn_side: CampSide,
    geom: &RouteGeom,
    cfg: &HordeTacticsConfig,
) -> Option<AttackerRoute> {
    if kind != "runner" || roll >= cfg.runner.flank_share.clamp(0.0, 1.0) {
        return None;
    }
    let (left, right) = spawn_side.adjacent_sides();
    let go_cw = zombie_id.is_multiple_of(2);
    let flank_side = if go_cw { right } else { left };
    let lateral = spread_roll * cfg.runner.flank_spread_m;
    let wall_spot = side_wall_spot(
        geom.camp_center,
        geom.camp_yaw,
        geom.wall_radius,
        flank_side,
        lateral,
        geom.attack_spot_out_m,
    );
    let waypoint = outer_corner_waypoint(
        geom.camp_center,
        geom.camp_yaw,
        geom.wall_radius,
        spawn_side,
        flank_side,
        cfg.runner.flank_waypoint_out_m,
        go_cw,
    );
    Some(AttackerRoute {
        role: RouteRole::Flank,
        target_side: flank_side,
        waypoint,
        wall_spot,
    })
}

#[allow(clippy::too_many_arguments)]
fn plan_weak_wall_route(
    zombie_id: u64,
    kind: &str,
    spread_roll: f32,
    spawn_side: CampSide,
    weakest_side: CampSide,
    geom: &RouteGeom,
    cfg: &HordeTacticsConfig,
) -> Option<AttackerRoute> {
    if kind != "brute" || !cfg.brute.target_weakest {
        return None;
    }
    let target_side = weakest_side;
    let lateral = spread_roll * 2.0;
    let wall_spot = side_wall_spot(
        geom.camp_center,
        geom.camp_yaw,
        geom.wall_radius,
        target_side,
        lateral,
        geom.attack_spot_out_m,
    );
    let waypoint = outer_corner_waypoint(
        geom.camp_center,
        geom.camp_yaw,
        geom.wall_radius,
        spawn_side,
        target_side,
        cfg.brute.route_margin_m,
        zombie_id.is_multiple_of(2),
    );
    Some(AttackerRoute {
        role: RouteRole::WeakWall,
        target_side,
        waypoint,
        wall_spot,
    })
}

fn plan_main_route(
    local: Vec2,
    spawn_side: CampSide,
    main_side: CampSide,
    geom: &RouteGeom,
) -> AttackerRoute {
    let target_side = if spawn_side == main_side { main_side } else { spawn_side };
    let lateral = match target_side {
        CampSide::North | CampSide::South => local.x,
        CampSide::East | CampSide::West => local.y,
    };
    let wall_spot = side_wall_spot(
        geom.camp_center,
        geom.camp_yaw,
        geom.wall_radius,
        target_side,
        lateral,
        geom.attack_spot_out_m,
    );
    AttackerRoute {
        role: RouteRole::Main,
        target_side,
        waypoint: None,
        wall_spot,
    }
}

/// Computes the count of attackers to spawn on each side `[North, East, South, West]`
/// when `focus_side` is biased by S16 learning (capped below 100%).
pub fn siege_side_counts(
    total: usize,
    focus_side: Option<CampSide>,
    cfg: &HordeTacticsConfig,
) -> [usize; 4] {
    if total == 0 {
        return [0; 4];
    }
    let Some(focus) = focus_side else {
        let mut counts = [total / 4; 4];
        for c in counts.iter_mut().take(total % 4) {
            *c += 1;
        }
        return counts;
    };
    let share = cfg.learning.clamped_focus_share();
    let mut focus_count = ((total as f32) * share).round() as usize;
    if total >= 4 {
        focus_count = focus_count.min(total - 3).max(1);
    } else if total >= 2 {
        focus_count = focus_count.min(total - 1).max(1);
    }
    let rem = total.saturating_sub(focus_count);
    let mut counts = [0usize; 4];
    counts[focus.index()] = focus_count;
    let others = [
        (focus.index() + 1) % 4,
        (focus.index() + 2) % 4,
        (focus.index() + 3) % 4,
    ];
    for (k, &idx) in others.iter().enumerate() {
        counts[idx] = rem / 3 + usize::from(k < rem % 3);
    }
    counts
}
