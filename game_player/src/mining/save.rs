//! Persistence for broken ore rocks: each broken rock id with the game day it broke.
//! Old saves have no key and load with every rock standing.

use serde_json::{json, Map, Value};

/// Save id of the mining state in the save file's extra systems.
pub const MINE_ORE_SAVE_ID: &str = "mine_ore";
/// Key of the broken rock map inside the mining save value.
pub const MINE_ORE_KEY: &str = "broken_ore";

/// Serializes broken rocks as `{ "broken_ore": { "<rock id>": <day broken> } }`.
pub fn to_save(broken: &[(String, u32)]) -> Value {
    let mut map = Map::new();
    let mut sorted: Vec<&(String, u32)> = broken.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    for (id, day) in sorted {
        map.insert(id.clone(), json!(day));
    }
    json!({ MINE_ORE_KEY: Value::Object(map) })
}

/// Reads the broken rock map. Missing or malformed entries are skipped.
pub fn from_save(data: &Value) -> Vec<(String, u32)> {
    let Some(map) = data.get(MINE_ORE_KEY).and_then(|v| v.as_object()) else {
        return Vec::new();
    };
    map.iter()
        .filter_map(|(id, day)| day.as_u64().map(|d| (id.clone(), d as u32)))
        .collect()
}
