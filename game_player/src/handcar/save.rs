//! The handcar and train upgrades in the save file (`systems.extra["handcar"]`). Old saves load fresh.

use serde_json::{json, Value};

use super::config::HandcarConfig;
use super::state::HandcarState;
use super::upgrades::CarUpgrades;

/// The key in `systems.extra`.
pub const KEY: &str = "handcar";

/// The saved shape: where the handcar is, its stamina and the bought upgrades. A rider is not saved.
pub fn to_value(state: &HandcarState, ups: &CarUpgrades) -> Value {
    json!({
        "s": state.s,
        "dir": state.dir,
        "stamina": state.stamina,
        "armored": ups.armored,
        "turret": ups.turret,
        "cargo": ups.cargo,
    })
}

/// Reads the saved handcar and upgrades. A missing or broken value gives a fresh handcar at 0.
pub fn from_value(v: Option<&Value>, cfg: &HandcarConfig) -> (HandcarState, CarUpgrades) {
    let mut state = HandcarState::new(0.0, cfg);
    let mut ups = CarUpgrades::default();
    let Some(v) = v else {
        return (state, ups);
    };
    if let Some(s) = v.get("s").and_then(Value::as_f64) {
        state.s = (s as f32).max(0.0);
    }
    if let Some(d) = v.get("dir").and_then(Value::as_f64) {
        state.dir = if d < 0.0 { -1.0 } else { 1.0 };
    }
    if let Some(st) = v.get("stamina").and_then(Value::as_f64) {
        state.stamina = (st as f32).clamp(0.0, cfg.stamina_max);
    }
    ups.armored = v.get("armored").and_then(Value::as_bool).unwrap_or(false);
    ups.turret = v.get("turret").and_then(Value::as_bool).unwrap_or(false);
    ups.cargo = v.get("cargo").and_then(Value::as_bool).unwrap_or(false);
    (state, ups)
}
