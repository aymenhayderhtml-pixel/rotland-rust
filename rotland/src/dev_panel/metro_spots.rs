//! F1 dev panel "New Halden" teleport row. Each button reuses the `--metro=<spot>` pose code
//! (`app::metro_flags::metro_pose`), so no coordinates are typed in here.

use engine::egui::{self, RichText};
use glam::Vec3;

use crate::app::metro_flags::{self, MetroSpot};
use crate::app::state::WorldState;

use super::actions::DevAction;

/// Button label -> `--metro=` spot name, in the order the buttons appear.
pub const NEW_HALDEN_BUTTONS: &[(&str, &str)] = &[
    ("NH edge", "edge"),
    ("NH centre", "core"),
    ("Highway", "highway"),
    ("Hospital", "hospital"),
    ("Police", "police"),
    ("Fire stn", "fire"),
    ("Army line", "armyline"),
    ("Climb tower", "climb"),
    ("Radio mast", "radio"),
    ("Safe house", "safehouse"),
    ("Roof camp", "rooftop_camp"),
    ("Park", "park"),
    ("Stadium", "stadium"),
    ("Subway", "subway"),
    ("Platform", "subway_platform"),
    ("Tunnel", "tunnel"),
];

/// One New Halden teleport target, ready for the teleport action.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NewHaldenSpot {
    pub label: &'static str,
    /// World XZ (y is 0; the teleport finds the ground unless `y` is set).
    pub pos: Vec3,
    /// Godot yaw the player faces on arrival.
    pub yaw: f32,
    /// Roof or underground floor height when the pose has one.
    pub y: Option<f32>,
}

/// Builds the New Halden buttons from the current world. None while the world is not loaded yet
/// (the caller retries next frame). Some(empty) when the world has no New Halden.
pub fn new_halden_spots(world: &WorldState, eye_height: f32) -> Option<Vec<NewHaldenSpot>> {
    let generator = world.world_gen.as_ref()?;
    let Some(metro) = generator.metro_world() else {
        return Some(Vec::new());
    };
    // Same town rule as `--metro=`: the town at the highway's start.
    let town_center = generator
        .towns()
        .iter()
        .find(|t| t.key.eq_ignore_ascii_case(&metro.highway.from_town))
        .map(|t| t.center);
    let mut spots = Vec::new();
    for &(label, name) in NEW_HALDEN_BUTTONS {
        let Some(spot) = MetroSpot::parse(name) else { continue };
        // town_distance is unused by every spot listed here (only town_view reads it).
        let Some(pose) = metro_flags::metro_pose(spot, metro, town_center, 0.0, eye_height) else {
            continue;
        };
        spots.push(NewHaldenSpot {
            label,
            pos: Vec3::new(pose.pos.x, 0.0, pose.pos.y),
            yaw: pose.yaw,
            y: pose.y,
        });
    }
    Some(spots)
}

/// Draws the "New Halden" title and the wrapped row of buttons. Draws nothing when there are none.
pub fn draw_row(ui: &mut egui::Ui, spots: &[NewHaldenSpot], actions: &mut Vec<DevAction>) {
    if spots.is_empty() {
        return;
    }
    ui.label(RichText::new("New Halden").strong());
    ui.horizontal_wrapped(|ui| {
        for spot in spots {
            if ui.button(spot.label).clicked() {
                actions.push(DevAction::TeleportPose {
                    pos: spot.pos,
                    yaw: spot.yaw,
                    y: spot.y,
                });
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_button_maps_to_a_known_spot() {
        for (label, name) in NEW_HALDEN_BUTTONS {
            assert!(MetroSpot::parse(name).is_some(), "{label} -> {name} is not a --metro spot");
        }
    }

    #[test]
    fn button_labels_are_unique() {
        for (i, (a, _)) in NEW_HALDEN_BUTTONS.iter().enumerate() {
            assert!(NEW_HALDEN_BUTTONS[i + 1..].iter().all(|(b, _)| a != b), "duplicate {a}");
        }
    }
}
