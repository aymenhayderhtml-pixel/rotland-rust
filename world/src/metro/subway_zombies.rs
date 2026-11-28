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
}

/// The three groups of one station: hall, platform, train (train at the mean of its car centres).
pub fn station_zombie_groups(st: &SubwayStation) -> Vec<SubwayZombieGroup> {
    let train_at = mean(&st.train_car_centres).unwrap_or(st.platform_centre);
    vec![
        group("hall", st, st.hall_centre, st.hall_floor_y),
        group("platform", st, st.platform_centre, st.platform_floor_y),
        group("train", st, train_at, st.platform_floor_y),
    ]
}

fn group(room: &str, st: &SubwayStation, at: Vec2, floor_y: f32) -> SubwayZombieGroup {
    SubwayZombieGroup {
        id: format!("metro_subway_{room}_{}", st.id),
        position: Vec3::new(at.x, floor_y, at.y),
        yaw: st.yaw,
    }
}

fn mean(points: &[Vec2]) -> Option<Vec2> {
    if points.is_empty() {
        return None;
    }
    Some(points.iter().copied().sum::<Vec2>() / points.len() as f32)
}
