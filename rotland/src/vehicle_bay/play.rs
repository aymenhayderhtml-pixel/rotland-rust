//! The open vehicle bay: which car it works on and the panel state.

use game::{ArmorKind, Car, Inventory, PartKind, VehicleArmorConfig};
use rotland_ui::hud::vehicle::VehicleBayUiState;

/// One open vehicle bay screen.
#[derive(Clone, Debug)]
pub struct VehicleBayPlay {
    /// Id of the car being worked on.
    pub car_id: String,
    /// Picked row and status line.
    pub screen: VehicleBayUiState,
}

impl VehicleBayPlay {
    pub fn new(car_id: impl Into<String>) -> Self {
        Self {
            car_id: car_id.into(),
            screen: VehicleBayUiState::new(),
        }
    }
}

/// Uses the picked row. Rows come first for the five wear parts, then the five armor pieces.
/// Returns the status line (also kept on the screen).
pub fn apply(play: &mut VehicleBayPlay, car: &mut Car, bag: &mut Inventory, row: usize) -> String {
    let status = match PartKind::ALL.get(row) {
        Some(&kind) => {
            let name = kind.name();
            match car.use_part_item(kind, bag) {
                Some(_) => format!("Fitted {name}"),
                None => format!("Nothing to fit: no {name} part in the bag, or it is new"),
            }
        }
        None => {
            let Some(&kind) = row
                .checked_sub(PartKind::ALL.len())
                .and_then(|i| ArmorKind::ALL.get(i))
            else {
                return String::new();
            };
            let name = VehicleArmorConfig::shared().upgrade(kind).name;
            if car.fit_armor(kind, bag) {
                format!("Fitted {name}")
            } else {
                format!("No {name} in the bag")
            }
        }
    };
    play.screen.status = status.clone();
    status
}
