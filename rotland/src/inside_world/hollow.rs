//! The Hollow as entry #6 of the inside worlds (v3 W6). Only the data entry for now: its cave
//! layout generator and the placement under the mine come in the W6 layout pass.

use world::inside_world::{InsideWorldDef, InsideWorldsConfig};

/// The hollow's id in data/inside_worlds.json.
pub const HOLLOW_INSIDE_ID: &str = "hollow";

/// The hollow's entry in the data list (no placement needed).
pub fn hollow_entry() -> Result<InsideWorldDef, String> {
    let worlds = InsideWorldsConfig::from_repo()?;
    worlds
        .world(HOLLOW_INSIDE_ID)
        .cloned()
        .ok_or_else(|| format!("data/inside_worlds.json has no '{HOLLOW_INSIDE_ID}' world"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hollow_entry_loads() {
        let def = hollow_entry().expect("hollow entry");
        assert_eq!(def.layout, "hollow");
        assert!(def.outside_parts.is_empty());
    }
}
