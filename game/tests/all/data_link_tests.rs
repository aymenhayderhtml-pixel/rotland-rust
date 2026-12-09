//! Data link checks: model names exist in the baked model pack, item prices are sane,
//! no key is written twice in a data file, every recipe can be made from the world,
//! and loot tables and trader stock only name real items.
//!
//! The older checks (recipe inputs, bounties, ammo, item references) stay in `data_integrity.rs`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use game::animals::AnimalConfigData;
use game::crafting::RecipeRegistry;
use game::economy::EconomyConfigData;
use game::farming::FarmConfig;
use game::items::{load_start_inventory_entries, ItemRegistry};
use game::loot::LootTableRegistry;
use serde_json::Value;

/// Items the player gets from an action, not from any data table.
/// Same reasons as `UNOBTAINABLE_ALLOW_LIST` in `data_integrity.rs`.
const ACTION_SOURCES: &[(&str, &str)] = &[
    ("fish_raw", "Caught with the fishing rod at the lake (game::fishing), not from loot or shops."),
    (
        "dirty_water",
        "Gathered by pressing E in shallow lake water (game::swimming::try_gather_dirty_water).",
    ),
];

/// Model names that are allowed to be missing from `assets/models.pack`, each with its reason.
const MODEL_ALLOW_LIST: &[(&str, &str)] = &[
    ("zombie_spitter", "V10 Z1: the walker look tinted at runtime, no baked model needed."),
    ("zombie_riot", "V10 Z1: the walker look tinted at runtime, no baked model needed."),
    ("plague_nest", "V10 W4 Z3: the nest glb is new, the model pack is rebuilt after the wave."),
];

/// Growth stages of a farm crop: each crop's `model` is a prefix (`wheat` -> `wheat_sprout` ...).
const CROP_STAGES: &[&str] = &["sprout", "young", "ripe"];

/// One model name found in a data file.
struct ModelRef {
    file: String,
    path: String,
    name: String,
}

fn data_json_files() -> Vec<PathBuf> {
    let mut files = Vec::new();
    for dir in [paths::repo_path("data"), paths::repo_path("data/places")] {
        let entries =
            std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()));
        for entry in entries {
            let path = entry.expect("readable directory entry").path();
            if path.extension().is_some_and(|ext| ext == "json") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

fn load_json(path: &Path) -> Value {
    let text =
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{} is not valid JSON: {e}", path.display()))
}

fn is_model_key(key: &str) -> bool {
    key == "model" || key == "models" || key.ends_with("Model") || key.ends_with("Models")
}

/// `"res://assets/models/weapons/bat.glb"` -> `"bat"`; a plain name is returned as it is.
/// The pack names a model by its file name without folder or extension.
fn pack_name(raw: &str) -> &str {
    let file = raw.rsplit('/').next().unwrap_or(raw);
    file.strip_suffix(".glb").unwrap_or(file)
}

fn push_model_name(file: &str, path: &str, raw: &str, out: &mut Vec<ModelRef>) {
    // An empty name is on purpose: no model is drawn (e.g. an invisible yard crate).
    if raw.is_empty() {
        return;
    }
    let name = pack_name(raw);
    let mut push = |name: String| {
        out.push(ModelRef {
            file: file.to_string(),
            path: path.to_string(),
            name,
        })
    };
    if file == "farming.json" && path.starts_with("crops/") {
        for stage in CROP_STAGES {
            push(format!("{name}_{stage}"));
        }
    } else {
        push(name.to_string());
    }
}

/// Model names held by a model key: a string, an array of strings, or an object of strings.
fn collect_model_names(value: &Value, file: &str, path: &str, out: &mut Vec<ModelRef>) {
    match value {
        Value::String(s) => push_model_name(file, path, s, out),
        Value::Array(items) => {
            for item in items {
                if let Value::String(s) = item {
                    push_model_name(file, path, s, out);
                }
            }
        }
        Value::Object(map) => {
            for (key, child) in map {
                if let Value::String(s) = child {
                    push_model_name(file, &format!("{path}/{key}"), s, out);
                }
            }
        }
        _ => {}
    }
}

fn collect_model_refs(value: &Value, file: &str, path: &str, out: &mut Vec<ModelRef>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                let child_path = if path.is_empty() { key.clone() } else { format!("{path}/{key}") };
                if is_model_key(key) {
                    collect_model_names(child, file, &child_path, out);
                }
                collect_model_refs(child, file, &child_path, out);
            }
        }
        Value::Array(items) => {
            for (i, child) in items.iter().enumerate() {
                collect_model_refs(child, file, &format!("{path}/{i}"), out);
            }
        }
        _ => {}
    }
}

fn all_model_refs() -> Vec<ModelRef> {
    let mut refs = Vec::new();
    for file in data_json_files() {
        let name = file.file_name().and_then(|n| n.to_str()).unwrap_or("?").to_string();
        collect_model_refs(&load_json(&file), &name, "", &mut refs);
    }
    refs
}

#[test]
fn data_link_every_model_name_is_in_the_pack() {
    let pack_path = paths::repo_path("assets/models.pack");
    assert!(
        pack_path.exists(),
        "assets/models.pack missing: run `cargo run --release -p baker`"
    );
    let pack = pack::ModelPack::load(&pack_path).expect("assets/models.pack must decode");
    let pack_names: BTreeSet<&str> = pack.models.iter().map(|m| m.name.as_str()).collect();

    let refs = all_model_refs();
    assert!(!refs.is_empty(), "found no model references in data/: the scan is broken");

    let missing: Vec<String> = refs
        .iter()
        .filter(|r| !pack_names.contains(r.name.as_str()))
        .filter(|r| !MODEL_ALLOW_LIST.iter().any(|(name, _)| *name == r.name))
        .map(|r| format!("  {} {} -> '{}'", r.file, r.path, r.name))
        .collect();
    assert!(
        missing.is_empty(),
        "{} model name(s) in data/ are not in assets/models.pack:\n{}",
        missing.len(),
        missing.join("\n")
    );
}

fn check_price(label: &str, value: Option<&Value>, required: bool, bad: &mut Vec<String>) {
    match value {
        None if required => bad.push(format!("  {label}: missing")),
        None => {}
        Some(v) => match v.as_f64() {
            Some(n) if n.is_finite() && n >= 0.0 => {}
            _ => bad.push(format!("  {label}: {v} (must be a number >= 0)")),
        },
    }
}

#[test]
fn data_link_item_prices_are_sane() {
    let items = load_json(&paths::repo_path("data/items.json"));
    let map = items.as_object().expect("data/items.json must be an object");
    let mut bad = Vec::new();
    for (id, item) in map {
        let mut problems = Vec::new();
        check_price("value", item.get("value"), true, &mut problems);
        check_price("sellValue", item.get("sellValue"), false, &mut problems);
        for p in problems {
            bad.push(format!("item '{id}'{p}"));
        }
    }
    // Trader stock has no price of its own: the trader price comes from the item's `value`,
    // so every stock id must name an item whose value passed the check above.
    let economy = EconomyConfigData::from_repo().expect("data/economy.json");
    for entry in &economy.stock {
        if !map.contains_key(&entry.id) {
            bad.push(format!("economy stock '{}': no such item", entry.id));
        }
    }
    assert!(bad.is_empty(), "bad item prices:\n{}", bad.join("\n"));
}

/// Keys written twice in the same JSON object, as `key`. serde keeps the last value silently,
/// so the raw text is scanned. Strings are skipped, so braces inside them are harmless.
fn duplicate_keys_in_text(text: &str) -> Vec<String> {
    enum Scope {
        Object(BTreeSet<String>),
        Array,
    }
    let bytes = text.as_bytes();
    let mut stack: Vec<Scope> = Vec::new();
    let mut dups = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'{' => stack.push(Scope::Object(BTreeSet::new())),
            b'[' => stack.push(Scope::Array),
            b'}' | b']' => {
                stack.pop();
            }
            b'"' => {
                let start = i + 1;
                i += 1;
                while i < bytes.len() && bytes[i] != b'"' {
                    if bytes[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
                let key = text.get(start..i.min(bytes.len())).unwrap_or("").to_string();
                let mut j = i + 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if bytes.get(j) == Some(&b':')
                    && let Some(Scope::Object(keys)) = stack.last_mut()
                    && !keys.insert(key.clone())
                {
                    dups.push(key);
                }
            }
            _ => {}
        }
        i += 1;
    }
    dups
}

#[test]
fn data_link_no_duplicate_keys() {
    let mut dups = Vec::new();
    for file in data_json_files() {
        let text = std::fs::read_to_string(&file).expect("readable data file");
        for key in duplicate_keys_in_text(&text) {
            dups.push(format!("  {}: key '{key}' written twice", file.display()));
        }
    }
    assert!(dups.is_empty(), "duplicate keys (the last one wins silently):\n{}", dups.join("\n"));

    let recipes = load_json(&paths::repo_path("data/recipes.json"));
    let mut seen = BTreeSet::new();
    let mut dup_ids = Vec::new();
    for recipe in recipes.as_array().expect("data/recipes.json must be an array") {
        let id = recipe.get("id").and_then(Value::as_str).unwrap_or("<no id>");
        if !seen.insert(id.to_string()) {
            dup_ids.push(format!("  recipe id '{id}' appears twice"));
        }
    }
    assert!(dup_ids.is_empty(), "duplicate recipe ids:\n{}", dup_ids.join("\n"));
}

/// Item ids the world gives out directly: loot tables, trader stock, start kit, butchering and farming.
/// Recipe outputs are NOT included, so a recipe that only feeds on itself is caught.
fn world_sources() -> BTreeSet<String> {
    let mut obtainable = BTreeSet::new();
    for (id, _) in ACTION_SOURCES {
        obtainable.insert(id.to_string());
    }
    let loot = LootTableRegistry::from_repo().expect("data/loot_tables.json");
    for (_name, table) in loot.iter() {
        for entry in &table.entries {
            obtainable.insert(entry.id.clone());
        }
    }
    let economy = EconomyConfigData::from_repo().expect("data/economy.json");
    for entry in &economy.stock {
        obtainable.insert(entry.id.clone());
    }
    let start_path = paths::repo_path("data/start_inventory.json");
    for entry in load_start_inventory_entries(&start_path).expect("data/start_inventory.json") {
        obtainable.insert(entry.id.clone());
    }
    let animals = AnimalConfigData::from_repo().expect("data/animals.json");
    for species in animals.species.values() {
        if species.meat > 0 {
            obtainable.insert(game::animals::MEAT_ITEM.to_string());
        }
        if species.hide > 0 {
            obtainable.insert(game::animals::HIDE_ITEM.to_string());
        }
        if species.antler > 0 {
            obtainable.insert(game::animals::ANTLER_ITEM.to_string());
        }
    }
    let farm = FarmConfig::from_repo().expect("data/farming.json");
    for crop in &farm.crops {
        obtainable.insert(crop.product.clone());
        obtainable.insert(crop.seed.clone());
    }
    obtainable
}

#[test]
fn data_link_every_recipe_can_be_made() {
    let mut obtainable = world_sources();
    let recipes = RecipeRegistry::from_repo().expect("data/recipes.json");
    let all = recipes.all();

    // Repeat until nothing new: a recipe whose inputs are all known adds its outputs.
    let mut made = vec![false; all.len()];
    loop {
        let mut changed = false;
        for (i, recipe) in all.iter().enumerate() {
            if !made[i] && recipe.inputs.iter().all(|inp| obtainable.contains(&inp.id)) {
                made[i] = true;
                changed = true;
                for out in &recipe.outputs {
                    obtainable.insert(out.id.clone());
                }
            }
        }
        if !changed {
            break;
        }
    }

    let stuck: BTreeMap<&str, Vec<&str>> = all
        .iter()
        .zip(&made)
        .filter(|(_, ok)| !**ok)
        .map(|(recipe, _)| {
            let missing = recipe
                .inputs
                .iter()
                .filter(|inp| !obtainable.contains(&inp.id))
                .map(|inp| inp.id.as_str())
                .collect();
            (recipe.id.as_str(), missing)
        })
        .collect();
    let lines: Vec<String> = stuck
        .iter()
        .map(|(id, missing)| format!("  recipe '{id}' can never be made; never obtainable: {missing:?}"))
        .collect();
    assert!(lines.is_empty(), "recipes that can never be made:\n{}", lines.join("\n"));
}

#[test]
fn data_link_unknown_item_ids_in_loot_and_stock() {
    let items = ItemRegistry::from_repo().expect("data/items.json");
    let mut unknown = Vec::new();
    let loot = LootTableRegistry::from_repo().expect("data/loot_tables.json");
    for (name, table) in loot.iter() {
        for entry in &table.entries {
            if !items.contains(&entry.id) {
                unknown.push(format!("  loot table '{name}' entry '{}'", entry.id));
            }
        }
    }
    let economy = EconomyConfigData::from_repo().expect("data/economy.json");
    for entry in &economy.stock {
        if !items.contains(&entry.id) {
            unknown.push(format!("  economy stock '{}'", entry.id));
        }
    }
    assert!(unknown.is_empty(), "unknown item ids:\n{}", unknown.join("\n"));
}
