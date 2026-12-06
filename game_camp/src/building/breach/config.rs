//! R84 breaching settings, loaded from `data/breaching.json`: crowd push bonus, damage states,
//! boards, repair reach and all the prompt and message texts. Zero values (from `Default`) mean
//! "no breaching": a siege without this config behaves as before R84.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// How boards and planks are drawn (`data/breaching.json` "visual"): sizes are metres.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BoardVisual {
    /// Height of the lowest board above the part's base.
    pub board_base_y: f32,
    /// Height step between stacked boards.
    pub board_step_y: f32,
    /// Board length along the wall.
    pub board_length_m: f32,
    /// Board thickness out of the wall.
    pub board_thickness_m: f32,
    /// Board height.
    pub board_height_m: f32,
    /// Size of the plank model (`roof_plank_4`) in its own units: width, height, length.
    pub plank_size: [f32; 3],
    /// Tilt (radians) of the one loose board on a cracked part.
    pub crack_tilt: f32,
    /// Tilt (radians) of the two bent boards on a badly damaged part.
    pub bent_tilt: f32,
}

/// Settings for group pushing, boards and repair on base doors, windows and barricades.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BreachConfig {
    /// Extra damage multiplier per zombie pushing on the same part beyond the first.
    pub push_bonus_per_extra: f32,
    /// Pushers beyond this count add no more damage (the per-object cap on crowd size).
    pub max_pushers: u32,
    /// Hard cap on the crowd damage multiplier.
    pub push_bonus_cap: f32,
    /// Breakable part id -> incoming damage multiplier (glass breaks sooner than a door).
    pub kind_damage_mult: HashMap<String, f32>,
    /// Part ids the player can board up from inside.
    pub boardable: Vec<String>,
    /// Health fraction below which a part shows cracks.
    pub cracked_below: f32,
    /// Health fraction below which a part shows bent boards.
    pub bent_below: f32,
    /// Health added by each board (and the extra maximum health it gives).
    pub board_hp: f32,
    /// Most boards on one part.
    pub max_boards: u32,
    /// Wood used per board (and given back per board taken off).
    pub board_wood: u32,
    /// Seconds the player spends boarding one layer.
    pub board_seconds: f32,
    /// Health restored per wood when repairing a damaged part.
    pub repair_hp_per_wood: f32,
    /// How far the player can be from a part to board or repair it (metres).
    pub reach_m: f32,
    /// Minimum cosine between the player's facing and the direction to the part.
    pub facing_dot: f32,
    /// Plain names for prompts, e.g. `wall_window` -> `window`.
    pub part_names: HashMap<String, String>,
    /// How boards and planks are drawn.
    pub visual: BoardVisual,
    /// Toast text when a part breaks, by part id.
    pub messages: HashMap<String, String>,
    /// Prompt and status texts with `{placeholders}`.
    pub prompts: HashMap<String, String>,
}

impl BreachConfig {
    /// Parses breaching settings from JSON text.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// Loads `data/breaching.json` from the repository root via `paths::repo_path`.
    pub fn from_repo() -> Result<Self, std::io::Error> {
        let text = std::fs::read_to_string(paths::repo_path("data/breaching.json"))?;
        Self::from_json(&text).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    /// Incoming damage multiplier for a breakable part id, or `None` when the part does not
    /// take crowd damage (walls, furniture).
    pub fn kind_mult(&self, part_id: &str) -> Option<f32> {
        self.kind_damage_mult.get(part_id).copied()
    }

    /// True when the player can board this part up from inside.
    pub fn is_boardable(&self, part_id: &str) -> bool {
        self.boardable.iter().any(|b| b == part_id)
    }

    /// Plain name for a part in prompts; falls back to the part id.
    pub fn part_name<'a>(&'a self, part_id: &'a str) -> &'a str {
        self.part_names.get(part_id).map_or(part_id, String::as_str)
    }

    /// Text for a prompt or message key; an empty string when the key is missing from the data.
    pub fn text(&self, key: &str) -> &str {
        self.prompts.get(key).map_or("", String::as_str)
    }

    /// Toast text for a part that broke; a generic line when the data has none.
    pub fn broken_message(&self, part_id: &str) -> String {
        self.messages
            .get(part_id)
            .cloned()
            .unwrap_or_else(|| format!("The {} broke!", self.part_name(part_id)))
    }
}

/// Fills `{name}` placeholders in a template. Unknown placeholders stay as written.
pub fn fill(template: &str, pairs: &[(&str, String)]) -> String {
    let mut out = template.to_string();
    for (name, value) in pairs {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}
