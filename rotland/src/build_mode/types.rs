//! Building part definitions and category ordering for the part picker.

/// Ordered list of placeable part IDs matching `data/build_parts.json`.
pub const PARTS_ORDER: &[&str] = &[
    "floor",
    "wall",
    "wall_window",
    "wall_door",
    "half_wall",
    "roof",
    "stairs",
    "bed",
    "storage_box",
    "workbench",
    "light",
    "spikes",
    "barricade",
    "generator_small",
    "solar_panel",
    "battery_bank",
    "floodlight",
    "power_pole",
    "furnace",
    "chem_bench",
    "reload_bench",
    "tanning_rack",
    "rain_collector",
];

/// Returns the pack model name for a building part (e.g. "floor" -> "base_floor").
pub fn part_model_name(part_id: &str) -> String {
    match part_id {
        // V10-W2 power kit: models live in assets/models/camp under their own names.
        "generator_small" | "solar_panel" | "battery_bank" | "floodlight" | "power_pole" => {
            part_id.to_string()
        }
        // V10-W3 B5 workstations: also in assets/models/camp under their own names.
        "furnace" | "chem_bench" | "reload_bench" | "tanning_rack" | "rain_collector" => {
            part_id.to_string()
        }
        _ => format!("base_{part_id}"),
    }
}

/// Human-readable display name for the part.
pub fn part_display_name(part_id: &str) -> &'static str {
    match part_id {
        "floor" => "Floor (2x2)",
        "wall" => "Wall",
        "wall_window" => "Wall with Window",
        "wall_door" => "Wall with Door",
        "half_wall" => "Half Wall",
        "roof" => "Flat Roof (2x2)",
        "stairs" => "Stairs",
        "bed" => "Bed",
        "storage_box" => "Storage Box",
        "workbench" => "Workbench",
        "light" => "Lantern",
        "spikes" => "Spikes",
        "barricade" => "Barricade",
        "generator_small" => "Generator",
        "solar_panel" => "Solar Panel",
        "battery_bank" => "Battery Bank",
        "floodlight" => "Floodlight",
        "power_pole" => "Power Pole",
        "furnace" => "Furnace",
        "chem_bench" => "Chemistry Bench",
        "reload_bench" => "Reloading Bench",
        "tanning_rack" => "Tanning Rack",
        "rain_collector" => "Rain Collector",
        _ => "Unknown Part",
    }
}
