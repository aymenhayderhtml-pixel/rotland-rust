//! Sleeping zombie groups for each New Halden subway station (R46a). Pure: built from `SubwayStation`.
//!
//! One group per room: hall, platform and train. The counts, models and the wake height (3 m)
//! live in `data/poi.json` under the same ids (`metro_subway_<room>_<station>`).

use glam::{Vec2, Vec3};

use crate::metro::subway::SubwayStation;

/// One sleeping group. `id` is the POI id in `data/poi.json`.
#[derive(Clone, Debug, PartialEq)]
pub struct SubwayZombieGroup {
    pub id: String,
    pub position: Vec3,
    pub yaw: f32,
    /// Spawn points relative to `position` in the station frame (see `group_spawn_offsets`).
    pub spawn_offsets: Vec<Vec3>,
}

/// The three groups of one station: hall, platform, train (train at the mean of its car centres).
pub fn station_zombie_groups(st: &SubwayStation) -> Vec<SubwayZombieGroup> {
    let train_at = mean(&st.train_car_centres).unwrap_or(st.platform_centre);
    vec![
        group("hall", st, st.hall_centre, st.hall_floor_y),
        group("platform", st, st.platform_centre, st.platform_floor_y),
        // The car floor sits `CAR_FLOOR_LIFT_M` above the platform floor: spawn on it, not inside it.
        group("train", st, train_at, st.platform_floor_y + CAR_FLOOR_LIFT_M),
    ]
}

/// Car floor lift above the platform floor (same as `subway_walk.rs` CAR_FLOOR_LIFT_M).
const CAR_FLOOR_LIFT_M: f32 = 0.1; // new: DECISIONS 2026-11-28 (R46a-07: car floor step, spawn height)

/// Spawn points of a group in the station frame (x along the platform, z toward the kiosk side),
/// relative to the group centre. The zombies of a group stand at these points.
fn group_spawn_offsets(room: &str) -> Vec<Vec3> {
    let points: [(f32, f32); 4] = match room {
        "hall" => HALL_SPOTS,
        "platform" => PLATFORM_SPOTS,
        _ => TRAIN_SPOTS,
    };
    points.iter().map(|&(x, z)| Vec3::new(x, 0.0, z)).collect()
}

// new: DECISIONS 2026-11-28 (R46a-07: four spots per room, inside the room's footprint)
const HALL_SPOTS: [(f32, f32); 4] = [(-5.0, -3.0), (5.0, -3.0), (-2.0, 3.0), (2.0, 3.0)]; // new: DECISIONS 2026-11-29 (R48: clear of the shaft walls and the booth)
const PLATFORM_SPOTS: [(f32, f32); 4] = [(-20.0, -1.5), (-8.0, 1.5), (8.0, -1.5), (20.0, 1.5)]; // new: DECISIONS 2026-11-28 (R46a-07 platform spots)
const TRAIN_SPOTS: [(f32, f32); 4] = [(-16.0, 0.0), (-6.0, 0.0), (6.0, 0.0), (16.0, 0.0)]; // new: DECISIONS 2026-11-28 (R46a-07 train spots)

fn group(room: &str, st: &SubwayStation, at: Vec2, floor_y: f32) -> SubwayZombieGroup {
    SubwayZombieGroup {
        id: format!("metro_subway_{room}_{}", st.id),
        position: Vec3::new(at.x, floor_y, at.y),
        yaw: st.yaw,
        spawn_offsets: group_spawn_offsets(room),
    }
}

fn mean(points: &[Vec2]) -> Option<Vec2> {
    if points.is_empty() {
        return None;
    }
    Some(points.iter().copied().sum::<Vec2>() / points.len() as f32)
}
