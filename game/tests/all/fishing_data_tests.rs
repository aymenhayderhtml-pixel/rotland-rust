//! fishing data tests.

use crate::fishing_tests_common::*;

#[test]
fn fishing_items_exist_in_data() {
    let registry = ItemRegistry::load(&repo_path("data/items.json")).expect("items.json loads");

    let rod = registry.get("fishing_rod").expect("fishing_rod exists");
    assert_eq!(rod.category, game::items::ItemCategory::Tool);

    let raw = registry.get("fish_raw").expect("fish_raw exists");
    assert_eq!(raw.category, game::items::ItemCategory::Food);

    let cooked = registry.get("fish_cooked").expect("fish_cooked exists");
    assert_eq!(cooked.category, game::items::ItemCategory::Food);

    assert!(registry.get("dirty_water").is_some());
    assert!(registry.get("water_bottle").is_some());
}

#[test]
fn recipes_reference_real_items() {
    let registry = ItemRegistry::load(&repo_path("data/items.json")).expect("items.json loads");
    let recipes = game::crafting::RecipeRegistry::load(&repo_path("data/recipes.json"))
        .expect("recipes.json loads");

    // Check all recipes in recipes.json reference valid items
    for recipe in recipes.all() {
        for input in &recipe.inputs {
            assert!(
                registry.get(&input.id).is_some(),
                "recipe {} input {} does not exist in items.json",
                recipe.id,
                input.id
            );
        }
        for output in &recipe.outputs {
            assert!(
                registry.get(&output.id).is_some(),
                "recipe {} output {} does not exist in items.json",
                recipe.id,
                output.id
            );
        }
    }

    // Check fish_cooked recipe specifically
    let fish_recipe = recipes.get("fish_cooked").expect("fish_cooked recipe exists");
    assert_eq!(fish_recipe.station, "campfire");
    assert_eq!(fish_recipe.inputs[0].id, "fish_raw");
    assert_eq!(fish_recipe.outputs[0].id, "fish_cooked");

    // Check water_bottle recipe specifically
    let water_recipe = recipes.get("water_bottle").expect("water_bottle recipe exists");
    assert_eq!(water_recipe.station, "campfire");
    assert_eq!(water_recipe.inputs[0].id, "dirty_water");
    assert_eq!(water_recipe.outputs[0].id, "water_bottle");
}

#[test]
fn loot_tables_include_fishing_rod() {
    let text = std::fs::read_to_string(repo_path("data/loot_tables.json")).expect("loot_tables.json");
    let tables: serde_json::Value = serde_json::from_str(&text).expect("valid json");

    let house_entries = tables["house"]["entries"].as_array().expect("house entries");
    assert!(
        house_entries.iter().any(|e| e["id"] == "fishing_rod"),
        "house loot table must contain fishing_rod"
    );

    let cabin_entries = tables["cabin"]["entries"].as_array().expect("cabin entries");
    assert!(
        cabin_entries.iter().any(|e| e["id"] == "fishing_rod"),
        "cabin loot table must contain fishing_rod"
    );
}

#[test]
fn fishing_config_loads_from_repo() {
    let cfg = FishingConfig::from_repo().expect("fishing.json must load");
    // data: fishing.json maxWaterDistance
    assert_eq!(cfg.max_water_distance, 3.0);
    // data: fishing.json castWaitMin
    assert_eq!(cfg.cast_wait_min, 2.0);
    // data: fishing.json castWaitMax
    assert_eq!(cfg.cast_wait_max, 5.0);
    // data: fishing.json biteDuration
    assert_eq!(cfg.bite_duration, 2.0);
    // data: fishing.json sweetSpotMin
    assert_eq!(cfg.sweet_spot_min, 0.35);
    // data: fishing.json sweetSpotMax
    assert_eq!(cfg.sweet_spot_max, 0.65);
    // data: fishing.json resultSeconds
    assert_eq!(cfg.result_seconds, 2.0);
}
