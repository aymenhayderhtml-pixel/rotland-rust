//! Builds the vehicle bay panel from the car and the player's bag (V10 W6 V2, V10 P1 PE: wear parts too).

use game::{ArmorKind, Car, Inventory, PartKind, VehicleArmorConfig, VehiclePartsConfig};
use rotland_ui::hud::vehicle::{BayRow, VehicleBayView};

/// The panel: a header with hull and fuel, then one row per wear part and one per armor piece.
pub fn build_view(car: &Car, bag: &Inventory, cfg: &VehicleArmorConfig) -> VehicleBayView {
    let parts_cfg = VehiclePartsConfig::shared();
    let part_rows = PartKind::ALL
        .iter()
        .map(|&kind| part_row(car, bag, parts_cfg, kind));
    let armor_rows = ArmorKind::ALL
        .iter()
        .map(|&kind| armor_row(car, bag, cfg, kind));
    VehicleBayView {
        title: "Vehicle bay".into(),
        hull: format!(
            "Hull {:.0} / {:.0}",
            car.condition.current(),
            car.condition.max()
        ),
        fuel: format!("Fuel {:.1} / {:.0} L", car.tank.litres(), car.tank.capacity()),
        rows: part_rows.chain(armor_rows).collect(),
        footer: "[X] fit  [Up/Down] pick  [Esc] close".into(),
        status: String::new(),
    }
}

/// One wear part: its health, and whether a spare (full or patch item) is in the bag.
fn part_row(car: &Car, bag: &Inventory, cfg: &VehiclePartsConfig, kind: PartKind) -> BayRow {
    let fraction = car.condition.parts().get(kind);
    let item = cfg.item(kind);
    let spare = bag.count(item) > 0 || cfg.patch_item(kind).is_some_and(|p| bag.count(p) > 0);
    let (hint, enabled) = if fraction >= 0.999 {
        ("Already new".to_string(), false)
    } else if spare {
        (format!("Fit {item}"), true)
    } else {
        (format!("Craft {item}"), false)
    };
    BayRow {
        id: format!("part:{}", kind.id()),
        name: kind.name().into(),
        state: format!("{:.0}%", fraction * 100.0),
        fraction: Some(fraction),
        hint,
        enabled,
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
