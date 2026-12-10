//! Building part definitions and category ordering for the part picker.

/// Ordered list of placeable part IDs: the base parts of `data/build_parts.json`, then the traps.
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
    // V10 W5 B3: trap parts (placed by rotland/src/traps, not the base grid).
    "trap_spike_strip",
    "trap_barbed_wire",
    "trap_blade",
    "trap_tripwire_flare",
    "trap_auto_turret",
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
        // V10 W5 B3 traps: assets/models/props/trap_*.glb, named after the part.
        part if part.starts_with("trap_") => part.to_string(),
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
        "trap_spike_strip" => "Spike Strip",
        "trap_barbed_wire" => "Barbed Wire",
        "trap_blade" => "Blade Trap",
        "trap_tripwire_flare" => "Tripwire Flare",
        "trap_auto_turret" => "Auto Turret",
        _ => "Unknown Part",
    }
}
