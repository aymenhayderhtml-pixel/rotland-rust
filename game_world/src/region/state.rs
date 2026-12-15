//! Live region state: one entry per territory, ticked once per game day.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::config::RegionConfig;

/// Save key under systems.extra.
pub const REGION_SAVE_ID: &str = "region";

/// One territory's live numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Territory {
    pub id: String,
    pub owner: String,
    pub population: u32,
    pub food: f32,
    pub defence: f32,
    /// Zombie strength living in the territory (0 = none).
    pub horde: f32,
    /// 0..1; at 1 the territory falls to "zombies".
    pub threat: f32,
    /// Player holdings only (v3 W2): "balanced", "food", "defence" or "scavenge".
    #[serde(default = "default_focus")]
    pub focus: String,
    /// Player holdings only: camp survivor id put in charge (None = no leader).
    #[serde(default)]
    pub leader: Option<String>,
    /// Player holdings only: 0..100; at 0 the holding breaks away (owner "none").
    #[serde(default = "default_morale")]
    pub morale: f32,
}

fn default_focus() -> String {
    "balanced".into()
}

fn default_morale() -> f32 {
    60.0
}

/// Food sent from one player holding to another; arrives on the next daily tick.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Caravan {
    pub from: String,
    pub to: String,
    pub food: f32,
}

/// Something that happened during a daily tick (shown as toasts / journal lines).
#[derive(Clone, Debug, PartialEq)]
pub enum RegionEvent {
    OwnerChanged { territory: String, from: String, to: String },
    Overrun { territory: String },
    HordeMoved { from: String, to: String, size: f32 },
    Rebelled { territory: String },
    /// v3 W3: a squad came back (or died); outcome is a short word like "won", "lost", "scouted".
    SquadReturned { to: String, survivors: u32, outcome: String },
    /// v3 W3: a rival faction raided a player holding.
    Raided { faction: String, territory: String, food_lost: f32 },
    /// v3 W3: a rival faction demands food; pay with `RegionOrder::Diplomacy { action: "tribute" }`.
    TributeDemand { faction: String, food: f32 },
    /// v3 W3: relation with a faction changed ("war", "neutral", "truce", "trade").
    RelationChanged { faction: String, relation: String },
    /// v3 W4: a Horde Lord rose to lead the horde in a territory.
    LordRose { name: String, territory: String },
    /// v3 W4: a Horde Lord was killed; its horde broke.
    LordSlain { name: String, territory: String },
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RegionState {
    pub day: i32,
    pub territories: Vec<Territory>,
    pub rng: u64,
    /// Caravans on the road (delivered at the start of the next daily tick).
    #[serde(default)]
    pub caravans: Vec<Caravan>,
    /// Scavenged player supplies gathered from holdings on "scavenge" focus.
    #[serde(default)]
    pub player_supplies: f32,
    /// v3 W3: squads out on missions (W3-SQUADS owns the `Squad` type in squads.rs).
    #[serde(default)]
    pub squads: Vec<super::squads::Squad>,
    /// v3 W3: player's relation per faction id ("war", "neutral", "truce", "trade"); missing = "neutral".
    #[serde(default)]
    pub relations: std::collections::BTreeMap<String, String>,
    /// v3 W3: open tribute demand per faction id (food asked); real faction ids only.
    #[serde(default)]
    pub tribute_demands: BTreeMap<String, f32>,
    /// v3 W3: day each open tribute demand turns into war (per faction id).
    #[serde(default)]
    pub tribute_due: BTreeMap<String, i32>,
    /// v3 W3: relation changes queued by diplomacy orders, echoed as toasts on the next tick.
    #[serde(default)]
    pub pending_relations: BTreeMap<String, String>,
    /// v3 W3: territory -> last day it stays revealed by a scout squad (per territory).
    #[serde(default)]
    pub scouted_until: BTreeMap<String, i32>,
    /// v3 W4: Horde Lords on the map (W4-LORDS owns the rules in lords.rs).
    #[serde(default)]
    pub lords: Vec<super::lords::HordeLord>,
}

impl RegionState {
    /// Fresh region from the data (day 0).
    pub fn new(cfg: &RegionConfig, seed: u64) -> Self {
        let territories = cfg
            .territories
            .iter()
            .map(|d| Territory {
                id: d.id.clone(),
                owner: d.start_owner.clone(),
                population: d.population,
                food: d.population as f32,
                defence: 0.0,
                horde: 0.0,
                threat: 0.0,
                focus: default_focus(),
                leader: None,
                morale: default_morale(),
            })
            .collect();
        Self { day: 0, territories, rng: seed.max(1), ..Default::default() }
    }

    /// One strategy turn for every territory.
    pub fn tick_day(&mut self, cfg: &RegionConfig) -> Vec<RegionEvent> {
        super::tick::tick_day(self, cfg)
    }

    /// The territory whose circle holds world point (x, z); nearest centre wins on overlap.
    pub fn territory_at(&self, cfg: &RegionConfig, x: f32, z: f32) -> Option<&Territory> {
        let def = cfg
            .territories
            .iter()
            .filter(|d| {
                let (dx, dz) = (d.center[0] - x, d.center[1] - z);
                dx * dx + dz * dz <= d.radius * d.radius
            })
            .min_by(|a, b| {
                let da = (a.center[0] - x).powi(2) + (a.center[1] - z).powi(2);
                let db = (b.center[0] - x).powi(2) + (b.center[1] - z).powi(2);
                da.total_cmp(&db)
            })?;
        self.get(&def.id)
    }

    pub fn get(&self, id: &str) -> Option<&Territory> {
        self.territories.iter().find(|t| t.id == id)
    }

    pub fn to_save(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    /// Reads a saved region; a missing or broken value (old save) starts fresh. Territories added
    /// to the data since the save are added fresh; removed ones are dropped.
    pub fn from_save(cfg: &RegionConfig, v: &Value, seed: u64) -> Self {
        let fresh = Self::new(cfg, seed);
        let Ok(mut saved) = serde_json::from_value::<Self>(v.clone()) else { return fresh };
        saved.territories.retain(|t| cfg.territory(&t.id).is_some());
        for t in fresh.territories {
            if saved.get(&t.id).is_none() {
                saved.territories.push(t);
            }
        }
        saved
    }
}
