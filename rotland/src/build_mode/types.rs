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
    // V10 RD: the shore dock where rafts park.
    "dock",
    // V10 W5 B3: trap parts (placed by rotland/src/traps, not the base grid).
    "trap_spike_strip",
    "trap_barbed_wire",
    "trap_blade",
    "trap_tripwire_flare",
    "trap_auto_turret",
    // V10 W6 B7: furniture (data/furniture.json, merged into the build config).
    "furn_bed",
    "furn_bunk",
    "furn_table",
    "furn_chair",
    "furn_sofa",
    "furn_shelves",
    "furn_wardrobe",
    "furn_rug",
    "furn_lamp",
    "furn_stove",
    "furn_sink",
    "furn_desk",
    "furn_bookcase",
    "furn_crates",
    "furn_barrels",
    "furn_workbench_deco",
    "furn_curtain",
    "furn_mirror",
    "furn_plant_pot",
    "furn_couch",
    "furn_armchair",
    "furn_nightstand",
    "furn_filing_cabinet",
    "furn_locker",
    "furn_bench",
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
        // V10 RD: the dock model is assets/models/vehicles/dock.glb.
        "dock" => part_id.to_string(),
        // V10 W5 B3 traps: assets/models/props/trap_*.glb, named after the part.
        part if part.starts_with("trap_") => part.to_string(),
        // V10 W6 B7 furniture: assets/models/furniture/<part>.glb, named after the part.
        part if part.starts_with(game::furniture::FURNITURE_PREFIX) => part.to_string(),
        _ => format!("base_{part_id}"),
    }
}

/// "furn_workbench_deco" -> "Workbench Deco".
fn title_words(id: &str) -> String {
    id.split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Human-readable display name for the part.
pub fn part_display_name(part_id: &str) -> String {
    if let Some(rest) = part_id.strip_prefix(game::furniture::FURNITURE_PREFIX) {
        return title_words(rest);
    }
    let name = match part_id {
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
        "dock" => "Dock",
        "trap_spike_strip" => "Spike Strip",
        "trap_barbed_wire" => "Barbed Wire",
        "trap_blade" => "Blade Trap",
        "trap_tripwire_flare" => "Tripwire Flare",
        "trap_auto_turret" => "Auto Turret",
        _ => "Unknown Part",
    };
    name.to_string()
}
