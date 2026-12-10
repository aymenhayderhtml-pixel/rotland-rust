//! Builds the vehicle bay panel from the car and the player's bag (V10 W6 V2).

use game::{ArmorKind, Car, VehicleArmorConfig};
use game::Inventory;
use rotland_ui::hud::vehicle::{BayRow, VehicleBayView};

/// The panel: a header with hull and fuel, then one row per armor piece.
pub fn build_view(car: &Car, bag: &Inventory, cfg: &VehicleArmorConfig) -> VehicleBayView {
    VehicleBayView {
        title: "Vehicle bay".into(),
        hull: format!(
            "Hull {:.0} / {:.0}",
            car.condition.current(),
            car.condition.max()
        ),
        fuel: format!("Fuel {:.1} / {:.0} L", car.tank.litres(), car.tank.capacity()),
        rows: ArmorKind::ALL
            .iter()
            .map(|&kind| armor_row(car, bag, cfg, kind))
            .collect(),
        footer: "[X] fit  [Up/Down] pick  [Esc] close".into(),
        status: String::new(),
    }
}

/// One armor piece: fitted, ready to fit from the bag, or not in the bag yet.
fn armor_row(car: &Car, bag: &Inventory, cfg: &VehicleArmorConfig, kind: ArmorKind) -> BayRow {
    let up = cfg.upgrade(kind);
    let (state, hint, enabled) = if car.armor.is_fitted(kind) {
        ("FITTED", up.description.clone(), false)
    } else if bag.count(&up.item) > 0 {
        ("IN BAG", format!("Fit {}", up.item), true)
    } else {
        ("NOT IN BAG", format!("Craft {}", up.item), false)
    };
    BayRow {
        id: format!("armor:{}", kind.id()),
        name: up.name,
        state: state.into(),
        fraction: None,
        hint,
        enabled,
    }
}
