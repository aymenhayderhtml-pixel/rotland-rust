//! Mining with a pickaxe (MINE-5): ore rocks in the mine. Copies the tree felling design
//! (`game_player/src/trees/`): a strike counts hits, a broken rock gives its ore and stands again later.
//! Numbers live in data/mine.json under `mining`.

mod nodes;
mod save;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use serde::Deserialize;
use world::mine::Ore;

pub use nodes::{roll_yield, MineHit, OreNode, OreNodes};
pub use save::{MINE_ORE_KEY, MINE_ORE_SAVE_ID};

/// One ore kind's numbers from data/mine.json `mining.ores`.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct OreDef {
    /// Item id of the ore in data/items.json.
    pub item: String,
    /// Pickaxe hits to break one rock.
    pub hits: u32,
    /// [min, max] items a broken rock yields.
    #[serde(rename = "yield")]
    pub yield_range: [u32; 2],
}

/// The `mining` block of data/mine.json.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MiningConfig {
    /// Melee weapon id that mines.
    pub weapon: String,
    /// Reach of a swing in metres.
    pub reach_m: f32,
    /// Cosine of the widest angle between the swing and a rock that is still in front.
    pub front_cos: f32,
    /// Game days until a broken rock stands again.
    pub respawn_days: u32,
    /// Ore numbers by ore key (`coal`, `copper`, ..., `gem`).
    pub ores: BTreeMap<String, OreDef>,
}

#[derive(Deserialize)]
struct MineFile {
    mining: MiningConfig,
}

impl MiningConfig {
    /// Reads the `mining` block from the JSON text of data/mine.json.
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str::<MineFile>(text)
            .map(|f| f.mining)
            .map_err(|e| format!("data/mine.json mining: {e}"))
    }

    /// Reads the `mining` block from the repo's data/mine.json.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::try_repo_path("data/mine.json").map_err(|e| format!("data/mine.json: {e}"))?;
        let text = std::fs::read_to_string(&path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// The numbers of one ore kind, None when data/mine.json has none.
    pub fn def(&self, ore: Ore) -> Option<&OreDef> {
        self.ores.get(ore_key(ore))
    }
}

/// The key of an ore in data/mine.json `mining.ores` (same names as `world::mine::Ore` in data).
pub fn ore_key(ore: Ore) -> &'static str {
    match ore {
        Ore::Coal => "coal",
        Ore::Copper => "copper",
        Ore::Iron => "iron",
        Ore::Silver => "silver",
        Ore::Quartz => "quartz",
        Ore::Gold => "gold",
        Ore::Gem => "gem",
    }
}
