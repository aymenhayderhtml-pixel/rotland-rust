//! Map pins for accepted jobs that have a place on the map (R60-04).
//!
//! Explore pins the town place. Clear pins the nearest KNOWN building of the type.
//! Distress pins the rescue spot. Kill and Fetch jobs have no pin (they are not in the sources).
//! A pin is never placed on a guessed spot: a missing place or building gives a notice instead.

use glam::{Vec2, Vec3};

use super::markers::{MapMarker, MapMarkerKind};
use super::state::MapBuilding;

/// Everything the job pins are made from. Built by the game each frame.
pub struct JobPinSources<'a> {
    /// The player's position on the ground (x, z).
    pub player_xz: Vec2,
    /// Town places for guild Explore tasks: (name, position).
    pub explore_places: &'a [(String, Vec3)],
    /// Names of accepted guild Explore tasks.
    pub explore_names: &'a [String],
    /// Building types of accepted guild Clear tasks.
    pub clear_building_types: &'a [String],
    /// Buildings the map has seen.
    pub found: &'a [MapBuilding],
    /// Accepted distress call positions (x, y, z); y is ignored.
    pub distress_spots: &'a [[f32; 3]],
}

/// Pure: the job pins to draw, and the notices for jobs that could not be pinned.
/// Order: explore, clear, distress.
pub fn job_pin_markers(src: &JobPinSources) -> (Vec<MapMarker>, Vec<String>) {
    let mut pins = Vec::new();
    let mut notices = Vec::new();
    explore_pins(src, &mut pins, &mut notices);
    clear_pins(src, &mut pins, &mut notices);
    distress_pins(src, &mut pins);
    (pins, notices)
}

fn job_pin(position: Vec2) -> MapMarker {
    MapMarker::new(MapMarkerKind::Job, position, "", false)
}

/// One pin per Explore job, at the place of that name nearest the player (R60-11: a place such as
/// "the lake" has several spots, and the first one could be kilometres away).
fn explore_pins(src: &JobPinSources, pins: &mut Vec<MapMarker>, notices: &mut Vec<String>) {
    for name in src.explore_names {
        let nearest = src
            .explore_places
            .iter()
            .filter(|(place, _)| place == name)
            .min_by(|(_, a), (_, b)| {
                let da = Vec2::new(a.x, a.z).distance_squared(src.player_xz);
                let db = Vec2::new(b.x, b.z).distance_squared(src.player_xz);
                da.total_cmp(&db)
            });
        match nearest {
            Some((_, pos)) => pins.push(job_pin(Vec2::new(pos.x, pos.z))),
            None => notices.push(format!("Place {name} is not on the map")),
        }
    }
}

fn clear_pins(src: &JobPinSources, pins: &mut Vec<MapMarker>, notices: &mut Vec<String>) {
    for building_type in src.clear_building_types {
        let nearest = src
            .found
            .iter()
            .filter(|b| &b.building_type == building_type)
            .min_by(|a, b| {
                let da = a.position.distance_squared(src.player_xz);
                let db = b.position.distance_squared(src.player_xz);
                da.total_cmp(&db)
            });
        match nearest {
            Some(building) => pins.push(job_pin(building.position)),
            None => notices.push(format!("No known {} on the map yet", building_label(building_type))),
        }
    }
}

/// Size words dropped from the end of a building id ("house_small" reads as "house").
const SIZE_WORDS: &[&str] = &["small", "large", "big"];

/// Pure: a readable name for a building id, e.g. "gas_station" -> "gas station",
/// "house_small" -> "house". Used in notices, so the player never sees a raw id.
pub fn building_label(building_type: &str) -> String {
    let words: Vec<&str> = building_type.split('_').filter(|w| !w.is_empty()).collect();
    let kept = match words.split_last() {
        Some((last, rest)) if !rest.is_empty() && SIZE_WORDS.contains(last) => rest,
        _ => &words[..],
    };
    kept.join(" ")
}

fn distress_pins(src: &JobPinSources, pins: &mut Vec<MapMarker>) {
    for spot in src.distress_spots {
        pins.push(job_pin(Vec2::new(spot[0], spot[2])));
    }
}
