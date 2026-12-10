//! The `carts` save value: every cart's position, yaw, hitch and storage.

use game_core::items::InventorySaveData;
use glam::Vec2;
use serde_json::{Value, json};

use super::state::Carts;

/// The key in `systems.extra`.
pub const CARTS_SAVE_ID: &str = "carts";

/// The save value for both carts (`{"carts": [...]}`).
pub fn to_save(carts: &Carts) -> Value {
    let list: Vec<Value> = carts
        .all()
        .iter()
        .map(|c| {
            let storage = serde_json::to_value(c.inventory.save())
                .unwrap_or_else(|_| json!({ "stacks": [] }));
            json!({
                "id": c.id,
                "kind": c.kind.save_name(),
                "x": c.pos.x,
                "y": c.y,
                "z": c.pos.y,
                "yaw": c.yaw,
                "hitched": c.hitched_car,
                "storage": storage,
            })
        })
        .collect();
    json!({ "carts": list })
}

/// Reads a saved value back into the spawned carts, by id. Missing fields keep the spawn value,
/// an unknown cart id is skipped, and an old save (no key) leaves everything as it is.
pub fn apply_save(carts: &mut Carts, value: &Value) {
    let Some(list) = value.get("carts").and_then(Value::as_array) else {
        return;
    };
    for record in list {
        let Some(id) = record.get("id").and_then(Value::as_str) else {
            continue;
        };
        let Some(cart) = carts.get_mut(id) else {
            continue;
        };
        let num = |key: &str| record.get(key).and_then(Value::as_f64).map(|v| v as f32);
        if let (Some(x), Some(z)) = (num("x"), num("z")) {
            cart.pos = Vec2::new(x, z);
        }
        if let Some(y) = num("y") {
            cart.y = y;
        }
        if let Some(yaw) = num("yaw") {
            cart.yaw = yaw;
        }
        cart.hitched_car = record
            .get("hitched")
            .and_then(Value::as_str)
            .map(str::to_string);
        cart.grabbed = false;
        if let Some(storage) = record.get("storage")
            && let Ok(data) = serde_json::from_value::<InventorySaveData>(storage.clone())
        {
            data.read_into_inventory(&mut cart.inventory);
        }
    }
}
