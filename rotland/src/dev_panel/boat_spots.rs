//! F1 dev panel boat row: the lake buttons (each reuses the `--boat=<spot>` pose code,
//! `app::test_flags::boat_flag_pose`) and the two river buttons (R50-07: the same poses as
//! `--boat=river` and `--boat=riverrow`, using the river boat that this world holds).

use engine::egui;
use game::Riding;
use game::boats::RIVER_BOAT_ID;
use glam::{Vec2, Vec3};

use crate::app::state::{ActorsState, WorldState};
use crate::app::test_flags::{BoatFlag, boat_flag_pose};
use crate::boat_ride::{rower_yaw, seat_position};
use crate::boat_river::{exit_point, yaw_for_direction};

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

/// One boat teleport target, ready for the teleport action.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoatSpot {
    pub label: &'static str,
    /// World position (the teleport finds the ground, as the `--boat=` flag does).
    pub pos: Vec3,
    /// Godot yaw the player faces on arrival.
    pub yaw: f32,
    /// True for the river "rowing" button: the player is also seated in the river boat.
    pub seat: bool,
}

/// Builds the boat buttons from the current world: the lake row, then the river row (when the world
/// has the river boat). Empty while the world or lake is not loaded.
pub fn boat_spots(world: &WorldState, actors: &ActorsState) -> Vec<BoatSpot> {
    let mut spots = lake_spots(world);
    spots.extend(river_spots(world, actors));
    spots
}

fn ground_at(world: &WorldState, x: f32, z: f32) -> f32 {
    world
        .physics
        .ground_height(x, z)
        .unwrap_or_else(|| world.height(x, z))
}

/// The lake buttons, one per `LAKE_BOAT_BUTTONS` entry that has a pose.
fn lake_spots(world: &WorldState) -> Vec<BoatSpot> {
    let Some(generator) = world.world_gen.as_ref() else {
        return Vec::new();
    };
    let Some(lake) = generator.lake() else {
        return Vec::new();
    };
    let ground = |x: f32, z: f32| ground_at(world, x, z);
    LAKE_BOAT_BUTTONS
        .iter()
        .filter_map(|&(label, name)| {
            let flag = BoatFlag::parse(name)?;
            let pose = boat_flag_pose(lake, flag, &ground)?;
            Some(BoatSpot {
                label,
                pos: pose.pos,
                yaw: pose.yaw,
                seat: false,
            })
        })
        .collect()
}

/// The river buttons: "River boat" stands on the bank beside the river boat (`--boat=river`), and
/// "River rowing" sits the player in it (`--boat=riverrow`). Empty when the world has no river boat.
fn river_spots(world: &WorldState, actors: &ActorsState) -> Vec<BoatSpot> {
    let Some((stand, boat_xz, yaw)) = river_dev_pose(world, actors) else {
        return Vec::new();
    };
    let at = |xz: Vec2| Vec3::new(xz.x, ground_at(world, xz.x, xz.y), xz.y);
    vec![
        BoatSpot {
            label: "River boat",
            pos: at(stand),
            yaw,
            seat: false,
        },
        BoatSpot {
            label: "River rowing",
            pos: at(boat_xz),
            yaw,
            seat: true,
        },
    ]
}

/// The bank stand point, the river boat's own position, and the yaw facing the boat. None when the
/// world has no river boat. Same numbers as `--boat=river` (`test_flags/river_flags.rs`).
fn river_dev_pose(world: &WorldState, actors: &ActorsState) -> Option<(Vec2, Vec2, f32)> {
    let wgen = world.world_gen.as_ref()?;
    let bw = actors.boats.as_ref()?;
    let idx = bw.river_index()?;
    let reach = bw.river.as_ref()?;
    let boat = bw.boats[idx].clone();
    let (stand, _dry) = exit_point(&boat, wgen, &reach.cfg, bw.cfg());
    let yaw = yaw_for_direction((boat.pos - stand).normalize_or_zero());
    Some((stand, boat.pos, yaw))
}

/// Seats the player in the river boat at its own place (after the teleport to it), as `--boat=riverrow`.
/// Does nothing when the world has no river boat.
pub fn seat_in_river_boat(actors: &mut ActorsState) {
    let Some(bw) = actors.boats.as_ref() else {
        return;
    };
    let Some(idx) = bw.river_index() else {
        return;
    };
    let boat = bw.boats[idx].clone();
    let seat = seat_position(&boat, bw.cfg(), bw.river_level);
    let yaw = rower_yaw(&boat);
    if let Some(p) = actors.player_ctrl.as_mut() {
        p.position = seat;
        p.yaw = yaw;
        p.velocity = Vec3::ZERO;
    }
    actors.riding = Riding::Boat(RIVER_BOAT_ID.to_string());
}

/// Draws the row of boat buttons. Draws nothing when there are none.
pub fn draw_row(ui: &mut egui::Ui, spots: &[BoatSpot], actions: &mut Vec<DevAction>) {
    if spots.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for spot in spots {
            if ui.button(spot.label).clicked() {
                actions.push(if spot.seat {
                    DevAction::RiverRow {
                        pos: spot.pos,
                        yaw: spot.yaw,
                    }
                } else {
                    DevAction::TeleportPose {
                        pos: spot.pos,
                        yaw: spot.yaw,
                        y: None,
                    }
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

    #[test]
    fn boat_flags_river_buttons_are_the_river_flags() {
        // The river rows use the same two flags as the command line
        assert!(BoatFlag::parse("river").is_some() && BoatFlag::parse("riverrow").is_some());
        assert!(LAKE_BOAT_BUTTONS.iter().all(|(_, n)| !n.starts_with("river")));
    }
}
