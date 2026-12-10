//! The open vehicle bay: which car it works on and the panel state.

use game::{ArmorKind, Car, VehicleArmorConfig};
use game::Inventory;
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

/// Uses the picked row: fits that armor piece from the bag. Returns the status line.
pub fn apply(play: &mut VehicleBayPlay, car: &mut Car, bag: &mut Inventory, row: usize) -> String {
    let Some(&kind) = ArmorKind::ALL.get(row) else {
        return String::new();
    };
    let name = VehicleArmorConfig::shared().upgrade(kind).name;
    let status = if car.fit_armor(kind, bag) {
        format!("Fitted {name}")
    } else {
        format!("No {name} in the bag")
    };
    play.screen.status = status.clone();
    status
}
