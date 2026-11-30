//! F1 dev panel "Lake" boat row. Each button reuses the `--boat=<spot>` pose code
//! (`app::test_flags::boat_flag_pose`), so no coordinates are typed in here.

use engine::egui;
use glam::Vec3;

use crate::app::state::WorldState;
use crate::app::test_flags::{boat_flag_pose, BoatFlag};

use super::actions::DevAction;

/// Button label -> `--boat=` spot name, in the order the buttons appear.
pub const LAKE_BOAT_BUTTONS: &[(&str, &str)] = &[
    ("Lake dock", "dock"),
    ("Boat spot", "rowing"),
    ("Lake shore", "shore"),
    ("Dock exit", "getout"),
    ("Shallow wade", "wade"),
    ("Motor wreck", "motorwreck"),
    ("Motor afloat", "motor"),
    ("Motor exit", "motorout"),
    ("Island cabin", "island"),
    ("Island wreck", "wreck"),
];

/// One lake boat teleport target, ready for the teleport action.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoatSpot {
    pub label: &'static str,
    /// World position (the teleport finds the ground, as the `--boat=` flag does).
    pub pos: Vec3,
    /// Godot yaw the player faces on arrival.
    pub yaw: f32,
}

/// Builds the lake boat buttons from the current world. Empty while the world or lake is not loaded.
pub fn boat_spots(world: &WorldState) -> Vec<BoatSpot> {
    let Some(generator) = world.world_gen.as_ref() else {
        return Vec::new();
    };
    let Some(lake) = generator.lake() else {
        return Vec::new();
    };
    let ground = |x: f32, z: f32| {
        world
            .physics
            .ground_height(x, z)
            .unwrap_or_else(|| world.height(x, z))
    };
    LAKE_BOAT_BUTTONS
        .iter()
        .filter_map(|&(label, name)| {
            let flag = BoatFlag::parse(name)?;
            let pose = boat_flag_pose(lake, flag, &ground)?;
            Some(BoatSpot {
                label,
                pos: pose.pos,
                yaw: pose.yaw,
            })
        })
        .collect()
}

/// Draws the row of lake boat buttons. Draws nothing when there are none.
pub fn draw_row(ui: &mut egui::Ui, spots: &[BoatSpot], actions: &mut Vec<DevAction>) {
    if spots.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for spot in spots {
            if ui.button(spot.label).clicked() {
                actions.push(DevAction::TeleportPose {
                    pos: spot.pos,
                    yaw: spot.yaw,
                    y: None,
                });
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boat_flags_buttons_map_to_known_spots() {
        for (label, name) in LAKE_BOAT_BUTTONS {
            assert!(BoatFlag::parse(name).is_some(), "{label} -> {name} is not a --boat spot");
        }
    }

    #[test]
    fn boat_flags_row_has_the_five_island_spots() {
        for name in ["motorwreck", "motor", "motorout", "island", "wreck"] {
            assert!(
                LAKE_BOAT_BUTTONS.iter().any(|(_, n)| *n == name),
                "F1 row misses {name}"
            );
        }
        assert_eq!(LAKE_BOAT_BUTTONS.len(), 10);
    }

    #[test]
    fn boat_flags_button_labels_are_unique() {
        for (i, (a, _)) in LAKE_BOAT_BUTTONS.iter().enumerate() {
            assert!(LAKE_BOAT_BUTTONS[i + 1..].iter().all(|(b, _)| a != b), "duplicate {a}");
        }
    }
}
