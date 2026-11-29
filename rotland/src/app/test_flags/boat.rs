//! `--boat=<spot>` picture poses on the lake: dock, boat spot, dock exit, shore and shallow wade.
//! Pure geometry. No boat is spawned here (R49-01).

use glam::{Vec2, Vec3};
use world::LakeLayout;

use crate::app::metro_flags::yaw_facing;

/// `--boat=<spot>` picture spots on the first lake dock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoatFlag {
    Dock,
    Rowing,
    Shore,
    GetOut,
    Wade,
    /// Gets in at the first dock and rows across the lake to the far shore (R49-06b).
    Trip,
}

impl BoatFlag {
    /// Parses `dock|rowing|shore|getout|wade` (case-insensitive). Anything else is None.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "dock" => Some(Self::Dock),
            "rowing" => Some(Self::Rowing),
            "shore" => Some(Self::Shore),
            "getout" => Some(Self::GetOut),
            "wade" => Some(Self::Wade),
            "trip" => Some(Self::Trip),
            _ => None,
        }
    }

    /// The flag name as typed on the command line.
    pub fn key(self) -> &'static str {
        match self {
            Self::Dock => "dock",
            Self::Rowing => "rowing",
            Self::Shore => "shore",
            Self::GetOut => "getout",
            Self::Wade => "wade",
            Self::Trip => "trip",
        }
    }
}

/// Where the player stands for one boat flag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoatFlagPose {
    pub pos: Vec3,
    pub yaw: f32,
}

// new: DECISIONS 2026-11-29 (R49-01: same spot as the old moored rowboat)
const BOAT_SPOT_SIDE_M: f32 = 6.0;
// new: DECISIONS 2026-11-29 (R49-01: picture spot on the dock, one metre in from the water end)
const GET_OUT_IN_FROM_END_M: f32 = 1.0;
// new: DECISIONS 2026-11-29 (R49-01: picture spot 3 m inland)
const SHORE_INLAND_M: f32 = 3.0;
// new: DECISIONS 2026-11-29 (R49-01: picture spot 6 m out in the shallows)
const WADE_OUT_M: f32 = 6.0;

/// Pose for one boat flag, using the lake's first dock. None when the lake has no dock.
/// `ground_y` gives the ground height at (x, z) for land and lake-bed spots.
pub fn boat_flag_pose(
    lake: &LakeLayout,
    flag: BoatFlag,
    ground_y: &dyn Fn(f32, f32) -> f32,
) -> Option<BoatFlagPose> {
    let dock = lake.docks.first()?;
    let dir = dock.forward();
    let perp = Vec2::new(-dir.y, dir.x);
    let dock_mid = dock.start + dir * (dock.length() * 0.5);
    let boat_xz = dock.end + perp * BOAT_SPOT_SIDE_M;
    let pose = match flag {
        BoatFlag::Dock | BoatFlag::Trip => BoatFlagPose {
            pos: Vec3::new(dock_mid.x, dock.deck_y, dock_mid.y),
            yaw: yaw_facing(dir),
        },
        BoatFlag::Rowing => BoatFlagPose {
            pos: Vec3::new(boat_xz.x, lake.water_level, boat_xz.y),
            yaw: yaw_facing((dock_mid - boat_xz).normalize_or_zero()),
        },
        BoatFlag::GetOut => {
            // On the dock edge on the boat's side: the boat is then in get-in reach (R49-10)
            let side = if (boat_xz - dock.end).dot(perp) >= 0.0 { 1.0 } else { -1.0 };
            let xz = dock.end - dir * GET_OUT_IN_FROM_END_M + perp * side * (lake.config.docks.width * 0.5);
            BoatFlagPose {
                pos: Vec3::new(xz.x, dock.deck_y, xz.y),
                yaw: yaw_facing((boat_xz - xz).normalize_or_zero()),
            }
        }
        BoatFlag::Shore | BoatFlag::Wade => {
            let shore = nearest_shore(lake, dock.start)?;
            let outward = (shore - lake.center).normalize_or_zero();
            let offset = match flag {
                BoatFlag::Shore => outward * SHORE_INLAND_M,
                _ => -outward * WADE_OUT_M,
            };
            let xz = shore + offset;
            BoatFlagPose {
                pos: Vec3::new(xz.x, ground_y(xz.x, xz.y), xz.y),
                yaw: yaw_facing((lake.center - xz).normalize_or_zero()),
            }
        }
    };
    Some(pose)
}

/// The shore sample closest to `p`. None when the lake has no shore samples.
fn nearest_shore(lake: &LakeLayout, p: Vec2) -> Option<Vec2> {
    lake.shore
        .iter()
        .copied()
        .min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)))
}
