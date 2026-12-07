//! Camp sides, camp-local conversion, wall spots and corner waypoints.

use std::f32::consts::{FRAC_PI_2, PI};

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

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

/// Counts attackers by nearest camp side `[North, East, South, West]`.
pub fn count_by_side(positions: &[Vec3], camp_center: Vec3, camp_yaw: f32) -> [usize; 4] {
    let mut counts = [0usize; 4];
    for &p in positions {
        let side = CampSide::from_local(to_camp_local(camp_center, camp_yaw, p));
        counts[side.index()] += 1;
    }
    counts
}
