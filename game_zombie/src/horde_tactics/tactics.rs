//! Pure S15 camp-side routing, runner flanking, brute weak-wall targeting, defence inputs,
//! crawler far-shot evasion, and siege spawn side distribution.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

use super::config::{CrawlerTacticsConfig, DefenceWeightsConfig, HordeTacticsConfig};
use crate::influence::CampSectors;

/// Four cardinal sides of the square camp wall ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CampSide {
    North = 0,
    East = 1,
    South = 2,
    West = 3,
}

impl CampSide {
    pub const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

    /// Parses `"north"`, `"east"`, `"south"`, or `"west"` (case-insensitive).
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "north" => Some(Self::North),
            "east" => Some(Self::East),
            "south" => Some(Self::South),
            "west" => Some(Self::West),
            _ => None,
        }
    }

    /// Lowercase side key (`"north"`, `"east"`, `"south"`, `"west"`).
    pub fn key(self) -> &'static str {
        match self {
            Self::North => "north",
            Self::East => "east",
            Self::South => "south",
            Self::West => "west",
        }
    }

    /// Index in `0..4`.
    pub fn index(self) -> usize {
        self as usize
    }

    /// Converts a `0..4` index back to `CampSide`.
    pub fn from_index(idx: usize) -> Self {
        Self::ALL[idx % 4]
    }

    /// Outward unit normal in camp-local XZ (`North = (0, -1)`).
    pub fn local_normal(self) -> Vec2 {
        match self {
            Self::North => Vec2::new(0.0, -1.0),
            Self::East => Vec2::new(1.0, 0.0),
            Self::South => Vec2::new(0.0, 1.0),
            Self::West => Vec2::new(-1.0, 0.0),
        }
    }

    /// Camp-local angle (radians, `0 = +X`, `-PI/2 = -Z` North).
    pub fn local_angle(self) -> f32 {
        match self {
            Self::North => -FRAC_PI_2,
            Self::East => 0.0,
            Self::South => FRAC_PI_2,
            Self::West => PI,
        }
    }

    /// Nearest camp side to a camp-local `(x, z)` offset.
    pub fn from_local(local: Vec2) -> Self {
        if local.x.abs() >= local.y.abs() {
            if local.x >= 0.0 { Self::East } else { Self::West }
        } else if local.y >= 0.0 {
            Self::South
        } else {
            Self::North
        }
    }

    /// Left and right adjacent wall sides (90 degrees around the perimeter).
    pub fn adjacent_sides(self) -> (Self, Self) {
        let i = self.index();
        (Self::from_index((i + 3) % 4), Self::from_index((i + 1) % 4))
    }
}

/// Converts a world point into camp-local XZ (`Vec2(x, z)`).
pub fn to_camp_local(center: Vec3, yaw: f32, p: Vec3) -> Vec2 {
    let dx = p.x - center.x;
    let dz = p.z - center.z;
    let (s, c) = yaw.sin_cos();
    Vec2::new(c * dx - s * dz, s * dx + c * dz)
}

/// Converts camp-local XZ back into world space at `center.y`.
pub fn to_camp_world(center: Vec3, yaw: f32, x: f32, z: f32) -> Vec3 {
    let (s, c) = yaw.sin_cos();
    center + Vec3::new(c * x + s * z, 0.0, -s * x + c * z)
}

/// Target point `out_m` outside a specific `CampSide` with signed lateral offset along the wall.
pub fn side_wall_spot(
    center: Vec3,
    yaw: f32,
    wall_radius: f32,
    side: CampSide,
    lateral: f32,
    out_m: f32,
) -> Vec3 {
    // new: DECISIONS 2026-12-06 (1 m corner margin matches camp_nights wall_attack_spot)
    let margin = (wall_radius - 1.0).max(0.0);
    let lat = lateral.clamp(-margin, margin);
    let out = wall_radius + out_m;
    let (lx, lz) = match side {
        CampSide::North => (lat, -out),
        CampSide::East => (out, lat),
        CampSide::South => (lat, out),
        CampSide::West => (-out, lat),
    };
    to_camp_world(center, yaw, lx, lz)
}

/// Outer corner waypoint `(±(R + margin), ±(R + margin))` for routing around camp from `from_side` to `to_side`.
pub fn outer_corner_waypoint(
    center: Vec3,
    yaw: f32,
    wall_radius: f32,
    from_side: CampSide,
    to_side: CampSide,
    margin_m: f32,
    go_clockwise: bool,
) -> Option<Vec3> {
    if from_side == to_side {
        return None;
    }
    let d = wall_radius + margin_m;
    let (l, r) = from_side.adjacent_sides();
    let corner_side = if to_side == l || to_side == r {
        to_side
    } else if go_clockwise {
        r
    } else {
        l
    };
    let n = from_side.local_normal() + corner_side.local_normal();
    let cx = if n.x >= 0.0 { d } else { -d };
    let cz = if n.y >= 0.0 { d } else { -d };
    Some(to_camp_world(center, yaw, cx, cz))
}

/// Guard defence input for [`compute_sector_defences`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DefenceGuard {
    pub position: Vec3,
    pub is_tower: bool,
}

/// Snapshot of camp defences used to populate `CampSectors` and choose the weakest wall.
#[derive(Clone, Debug, Default)]
pub struct DefenceInputs<'a> {
    pub camp_center: Vec3,
    pub camp_yaw: f32,
    pub wall_radius: f32,
    pub walls_level: u8,
    pub wall_hp_frac: f32,
    pub guards: &'a [DefenceGuard],
    pub base_part_positions: &'a [Vec3],
}

/// Maps sector index `0..count` of `CampSectors` to its camp-local direction `(cos, sin)`.
pub fn sector_local_dir(sector: usize, count: usize) -> Vec2 {
    let n = count.max(1) as f32;
    let angle = ((sector as f32 + 0.5) / n) * TAU - PI;
    Vec2::new(angle.cos(), angle.sin())
}

/// Maps a sector index `0..count` to the nearest `CampSide`.
pub fn sector_to_side(sector: usize, count: usize) -> CampSide {
    CampSide::from_local(sector_local_dir(sector, count))
}

/// Computes defence score for each sector in `sectors` from wall HP, guards/towers, and base parts.
pub fn compute_sector_defences(
    sectors: &mut CampSectors,
    input: &DefenceInputs<'_>,
    cfg: &DefenceWeightsConfig,
) {
    let count = sectors.count();
    let wall_base = if input.walls_level > 0 {
        cfg.wall_health_weight * input.wall_hp_frac.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let cover_range = cfg.guard_cover_range_m.max(1.0);
    let part_range = cfg.base_part_range_m.max(1.0);

    for s in 0..count {
        let dir = sector_local_dir(s, count);
        let wall_pt = to_camp_world(
            input.camp_center,
            input.camp_yaw,
            dir.x * input.wall_radius,
            dir.y * input.wall_radius,
        );
        let wall_xz = Vec2::new(wall_pt.x, wall_pt.z);
        let mut def = wall_base;

        for g in input.guards {
            let d = Vec2::new(g.position.x, g.position.z).distance(wall_xz);
            if d <= cover_range {
                let falloff = 1.0 - (d / cover_range) * 0.5;
                let w = if g.is_tower {
                    cfg.tower_guard_weight
                } else {
                    cfg.guard_weight
                };
                def += w * falloff;
            }
        }
        for &p in input.base_part_positions {
            let d = Vec2::new(p.x, p.z).distance(wall_xz);
            if d <= part_range {
                def += cfg.base_part_weight;
            }
        }
        sectors.set_defence(s, def);
    }
}

/// Returns `[North, East, South, West]` aggregated defence scores from `CampSectors`.
pub fn side_defences_from_sectors(sectors: &CampSectors) -> [f32; 4] {
    let (_, defs) = sectors.sector_scores();
    let count = sectors.count();
    let mut totals = [0.0_f32; 4];
    let mut counts = [0usize; 4];
    for (i, &d) in defs.iter().enumerate() {
        let s = sector_to_side(i, count).index();
        totals[s] += d;
        counts[s] += 1;
    }
    for i in 0..4 {
        if counts[i] > 0 {
            totals[i] /= counts[i] as f32;
        }
    }
    totals
}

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

    if kind == "runner" && roll < cfg.runner.flank_share.clamp(0.0, 1.0) {
        let (left, right) = spawn_side.adjacent_sides();
        let go_cw = zombie_id.is_multiple_of(2);
        let flank_side = if go_cw { right } else { left };
        let lateral = spread_roll * cfg.runner.flank_spread_m;
        let wall_spot = side_wall_spot(
            camp_center,
            camp_yaw,
            wall_radius,
            flank_side,
            lateral,
            attack_spot_out_m,
        );
        let waypoint = outer_corner_waypoint(
            camp_center,
            camp_yaw,
            wall_radius,
            spawn_side,
            flank_side,
            cfg.runner.flank_waypoint_out_m,
            go_cw,
        );
        return AttackerRoute {
            role: RouteRole::Flank,
            target_side: flank_side,
            waypoint,
            wall_spot,
        };
    }

    if kind == "brute" && cfg.brute.target_weakest {
        let target_side = weakest_side;
        let lateral = spread_roll * 2.0;
        let wall_spot = side_wall_spot(
            camp_center,
            camp_yaw,
            wall_radius,
            target_side,
            lateral,
            attack_spot_out_m,
        );
        let waypoint = outer_corner_waypoint(
            camp_center,
            camp_yaw,
            wall_radius,
            spawn_side,
            target_side,
            cfg.brute.route_margin_m,
            zombie_id.is_multiple_of(2),
        );
        return AttackerRoute {
            role: RouteRole::WeakWall,
            target_side,
            waypoint,
            wall_spot,
        };
    }

    let target_side = if spawn_side == main_side { main_side } else { spawn_side };
    let lateral = match target_side {
        CampSide::North | CampSide::South => local.x,
        CampSide::East | CampSide::West => local.y,
    };
    let wall_spot = side_wall_spot(
        camp_center,
        camp_yaw,
        wall_radius,
        target_side,
        lateral,
        attack_spot_out_m,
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

/// Deterministic check for whether a crawler's low profile causes a distant guard shot to miss.
pub fn crawler_evades_far_shot(
    dist_m: f32,
    roll_0_to_1: f32,
    cfg: &CrawlerTacticsConfig,
) -> bool {
    // new: DECISIONS 2026-12-06 (crawlers gain low-profile evasion past 8 m)
    if dist_m <= 8.0 {
        return false;
    }
    roll_0_to_1 < cfg.guard_miss_bonus.clamp(0.0, 0.9)
}

/// Counts attackers by nearest camp side `[North, East, South, West]`.
pub fn count_by_side(positions: &[Vec3], camp_center: Vec3, camp_yaw: f32) -> [usize; 4] {
    let mut counts = [0usize; 4];
    for &p in positions {
        let side = CampSide::from_local(to_camp_local(camp_center, camp_yaw, p));
        counts[side.index()] += 1;
    }
    counts
}
