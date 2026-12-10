//! The trap numbers, read from `data/traps.json`.

use std::collections::HashMap;

use serde::Deserialize;

/// Every trap number and name (data/traps.json).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TrapConfigData {
    /// Traps only run this close to the player.
    pub active_range_m: f32,
    /// How often the traps check their targets.
    pub check_every_s: f32,
    /// How close the player aims to remove a trap.
    pub remove_range_m: f32,
    /// How close the player stands to reload a turret.
    pub interact_range_m: f32,
    /// Trap kind id -> its numbers.
    pub kinds: HashMap<String, TrapKindDef>,
}

/// One trap kind: what it costs, hits and how long it lasts.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TrapKindDef {
    /// Shown name.
    pub name: String,
    /// Build part id in the build mode picker.
    pub part: String,
    /// Item taken from the bag to place it.
    pub item: String,
    /// Model id in the pack.
    pub model: String,
    /// Damage of one trigger.
    pub damage: f32,
    /// Seconds a zombie is staggered after a hit (the slow).
    pub slow_seconds: f32,
    /// Trigger radius around the trap.
    pub radius_m: f32,
    /// How many triggers it lasts.
    pub uses: u32,
    /// Seconds between two triggers.
    pub cooldown_s: f32,
    /// Flare light reach in metres.
    pub light_radius_m: f32,
    /// Flare burn time in seconds.
    pub light_seconds: f32,
    /// Noise radius of the flare: zombies inside walk to it.
    pub noise_radius_m: f32,
    /// Turret reach (0 for a trap that hits anything inside its radius).
    pub range_m: f32,
    /// Turret ammo item.
    pub ammo_item: String,
    /// Ammo the turret can hold.
    pub max_ammo: u32,
    /// Ammo one shot uses.
    pub ammo_per_shot: u32,
    /// Battery drained by one shot.
    pub power_per_shot: f32,
}

impl TrapConfigData {
    /// Reads data/traps.json from the repo.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/traps.json");
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses and checks the trap numbers.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Checks the numbers are usable (a bad file turns traps off instead of panicking).
    pub fn validate(&self) -> Result<(), String> {
        if self.kinds.is_empty() {
            return Err("traps kinds must not be empty".to_string());
        }
        if self.check_every_s <= 0.0 || !self.check_every_s.is_finite() {
            return Err("traps checkEveryS must be above 0".to_string());
        }
        if self.active_range_m <= 0.0 || !self.active_range_m.is_finite() {
            return Err("traps activeRangeM must be above 0".to_string());
        }
        for (id, def) in &self.kinds {
            if def.part.is_empty() || def.item.is_empty() {
                return Err(format!("traps kind '{id}' needs a part and an item"));
            }
            if def.uses == 0 {
                return Err(format!("traps kind '{id}' needs at least one use"));
            }
        }
        Ok(())
    }

    /// The kind placed by a build part id.
    pub fn kind_for_part(&self, part: &str) -> Option<(&str, &TrapKindDef)> {
        self.kinds
            .iter()
            .find(|(_, def)| def.part == part)
            .map(|(id, def)| (id.as_str(), def))
    }

    /// The kind of an item id.
    pub fn kind_for_item(&self, item: &str) -> Option<(&str, &TrapKindDef)> {
        self.kinds
            .iter()
            .find(|(_, def)| def.item == item)
            .map(|(id, def)| (id.as_str(), def))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_data_file_loads_every_trap_kind() {
        let cfg = TrapConfigData::from_repo().expect("data/traps.json");
        for kind in [
            "spike_strip",
            "barbed_wire",
            "blade_trap",
            "tripwire_flare",
            "auto_turret",
        ] {
            assert!(cfg.kinds.contains_key(kind), "missing trap kind {kind}");
        }
        for (id, def) in &cfg.kinds {
            assert!(
                cfg.kind_for_part(&def.part)
                    .is_some_and(|(k, _)| k == id.as_str()),
                "{id}: its build part {} is not found back",
                def.part,
            );
            assert!(
                cfg.kind_for_item(&def.item)
                    .is_some_and(|(k, _)| k == id.as_str()),
                "{id}: its item {} is not found back",
                def.item,
            );
        }
    }

    #[test]
    fn a_broken_file_is_an_error() {
        assert!(TrapConfigData::from_json("not json").is_err());
        assert!(TrapConfigData::from_json(r#"{"kinds": {}}"#).is_err());
    }
}
