//! F1 dev panel horse row (R51-04): one "Wild herd" button reusing `--horse=herd`.

use engine::egui;
use glam::Vec3;

use crate::app::state::WorldState;
use crate::app::test_flags::{HorseFlag, horse_flag_pose};

use super::actions::DevAction;

/// Button label -> `--horse=` spot name.
pub const HORSE_BUTTONS: &[(&str, &str)] = &[
    ("Wild herd", "herd"),
    ("Ride pose", "gaits"),
    ("Mount", "mount"),
    ("Solid", "solid"),
    ("Zombies at horse", "danger"),
    ("Badly hurt", "hurt"),
    ("Dead horse", "dead"),
    ("Fight from saddle", "fight"),
];

/// One horse teleport target, ready for `DevAction::TeleportPose`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorseSpot {
    pub label: &'static str,
    pub pos: Vec3,
    pub yaw: f32,
}

/// Builds the F1 horse buttons from the current world. Empty while the world is not loaded.
pub fn horse_spots(world: &WorldState) -> Vec<HorseSpot> {
    let Some(generator) = world.world_gen.as_ref() else {
        return Vec::new();
    };
    let ground = |x: f32, z: f32| {
        world
            .physics
            .ground_height(x, z)
            .unwrap_or_else(|| world.height(x, z))
    };
    HORSE_BUTTONS
        .iter()
        .filter_map(|&(label, name)| {
            let flag = HorseFlag::parse(name)?;
            let pose = horse_flag_pose(generator, flag, &ground)?;
            Some(HorseSpot {
                label,
                pos: pose.pos,
                yaw: pose.yaw,
            })
        })
        .collect()
}

/// Draws the row of horse buttons. Draws nothing when there are none.
pub fn draw_row(ui: &mut egui::Ui, spots: &[HorseSpot], actions: &mut Vec<DevAction>) {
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
