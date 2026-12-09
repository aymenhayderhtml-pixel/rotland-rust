//! Faction definitions and reputation tiers from data/factions.json.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

fn default_rep_min() -> i32 {
    -100 // data: factions.json repMin
}

fn default_rep_max() -> i32 {
    100 // data: factions.json repMax
}

fn default_refuse_at_or_below() -> i32 {
    -50 // data: factions.json refuseAtOrBelow
}

fn default_price_mult() -> f32 {
    1.0 // data: factions.json tiers priceMult
}

fn default_guild_faction() -> String {
    "railroad_guild".to_string() // data: factions.json guildFaction
}

fn default_guild_job_rep() -> i32 {
    5 // data: factions.json guildJobRep
}

fn default_sell_rep() -> i32 {
    1 // data: factions.json sellRep
}

fn default_npc_kill_rep() -> i32 {
    10 // data: factions.json npcKillRep
}

fn default_faction() -> String {
    "free_traders".to_string() // data: factions.json defaultFaction
}

/// One faction in data/factions.json.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactionDef {
    pub id: String,
    pub name: String,
    /// Hex color used by the hub reputation panel ("#RRGGBB").
    #[serde(default)]
    pub color: String,
    /// Reputation a new game starts with.
    #[serde(default)]
    pub start_rep: i32,
}

/// One reputation tier: a minimum rep and the trader price multiplier it gives.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepTierDef {
    /// The tier applies from this rep up to the next tier's minimum.
    pub min_rep: i32,
    pub name: String,
    /// Multiplier on trader buy and sell prices (0.8 = 20% cheaper, 1.2 = 20% dearer).
    #[serde(default = "default_price_mult")]
    pub price_mult: f32,
}

/// Shape of data/factions.json.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FactionsConfig {
    pub rep_min: i32,
    pub rep_max: i32,
    /// At or below this rep a faction refuses to trade with the player.
    pub refuse_at_or_below: i32,
    /// Reputation tiers (any order; the best matching minRep wins).
    pub tiers: Vec<RepTierDef>,
    pub factions: Vec<FactionDef>,
    /// Trader id ("camp_trader", "rooftop_trader", ...) -> faction id.
    pub traders: BTreeMap<String, String>,
    /// Town id ("halden", "dusthollow", ...) -> faction id.
    pub towns: BTreeMap<String, String>,
    /// The faction the camp guild belongs to: finishing guild jobs raises its rep.
    pub guild_faction: String,
    pub guild_job_rep: i32,
    /// Rep gained when the player sells to a faction's trader.
    pub sell_rep: i32,
    /// Rep lost when the player kills a faction's NPC.
    pub npc_kill_rep: i32,
    /// Faction used when a trader or town has no line in the data.
    pub default_faction: String,
}

impl Default for FactionsConfig {
    fn default() -> Self {
        Self {
            rep_min: default_rep_min(),
            rep_max: default_rep_max(),
            refuse_at_or_below: default_refuse_at_or_below(),
            tiers: vec![RepTierDef {
                min_rep: default_rep_min(),
                name: "Neutral".to_string(),
                price_mult: default_price_mult(),
            }],
            factions: Vec::new(),
            traders: BTreeMap::new(),
            towns: BTreeMap::new(),
            guild_faction: default_guild_faction(),
            guild_job_rep: default_guild_job_rep(),
            sell_rep: default_sell_rep(),
            npc_kill_rep: default_npc_kill_rep(),
            default_faction: default_faction(),
        }
    }
}

#[derive(Debug)]
pub enum FactionsLoadError {
    Io(std::io::Error),
    Parse(serde_json::Error),
    Validation(String),
}

impl std::fmt::Display for FactionsLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "could not read factions file: {e}"),
            Self::Parse(e) => write!(f, "could not parse factions file: {e}"),
            Self::Validation(e) => write!(f, "invalid factions configuration: {e}"),
        }
    }
}

impl std::error::Error for FactionsLoadError {}

impl FactionsConfig {
    /// Reads data/factions.json from the repo.
    pub fn from_repo() -> Result<Self, FactionsLoadError> {
        Self::load(&paths::repo_path("data/factions.json"))
    }

    /// Reads a factions.json file at `path`.
    pub fn load(path: &Path) -> Result<Self, FactionsLoadError> {
        let text = std::fs::read_to_string(path).map_err(FactionsLoadError::Io)?;
        Self::from_json(&text)
    }

    /// Parses factions.json text and checks it.
    pub fn from_json(text: &str) -> Result<Self, FactionsLoadError> {
        let cfg: Self = serde_json::from_str(text).map_err(FactionsLoadError::Parse)?;
        cfg.validate().map_err(FactionsLoadError::Validation)?;
        Ok(cfg)
    }

    /// True when every number and reference makes sense.
    pub fn validate(&self) -> Result<(), String> {
        if self.rep_min >= self.rep_max {
            return Err("repMin must be less than repMax".to_string());
        }
        if !(self.rep_min..=self.rep_max).contains(&self.refuse_at_or_below) {
            return Err("refuseAtOrBelow must be inside repMin..repMax".to_string());
        }
        if self.tiers.is_empty() {
            return Err("at least one reputation tier is needed".to_string());
        }
        for tier in &self.tiers {
            if !tier.price_mult.is_finite() || tier.price_mult <= 0.0 {
                return Err(format!("tier '{}' needs a positive priceMult", tier.name));
            }
        }
        if self.factions.is_empty() {
            return Err("at least one faction is needed".to_string());
        }
        for (i, faction) in self.factions.iter().enumerate() {
            if faction.id.is_empty() {
                return Err("a faction has an empty id".to_string());
            }
            if self.factions[..i].iter().any(|f| f.id == faction.id) {
                return Err(format!("faction '{}' is listed twice", faction.id));
            }
        }
        let known = |id: &str| self.factions.iter().any(|f| f.id == id);
        if !known(&self.default_faction) {
            return Err(format!("defaultFaction '{}' is not a faction", self.default_faction));
        }
        if !known(&self.guild_faction) {
            return Err(format!("guildFaction '{}' is not a faction", self.guild_faction));
        }
        for (trader, faction) in &self.traders {
            if !known(faction) {
                return Err(format!("trader '{trader}' points at unknown faction '{faction}'"));
            }
        }
        for (town, faction) in &self.towns {
            if !known(faction) {
                return Err(format!("town '{town}' points at unknown faction '{faction}'"));
            }
        }
        Ok(())
    }

    /// One faction by id.
    pub fn faction(&self, id: &str) -> Option<&FactionDef> {
        self.factions.iter().find(|f| f.id == id)
    }

    /// The tier for a rep value: the highest minRep that is not above `rep`, else the lowest tier.
    pub fn tier_for(&self, rep: i32) -> Option<&RepTierDef> {
        let fitting = self
            .tiers
            .iter()
            .filter(|t| rep >= t.min_rep)
            .max_by_key(|t| t.min_rep);
        fitting.or_else(|| self.tiers.iter().min_by_key(|t| t.min_rep))
    }

    /// The faction of a trader ("camp_trader", ...). Falls back to defaultFaction.
    pub fn faction_for_trader(&self, trader_id: &str) -> &str {
        self.traders
            .get(trader_id)
            .map(String::as_str)
            .unwrap_or(self.default_faction.as_str())
    }

    /// The faction of a town ("halden", ...). Falls back to defaultFaction.
    pub fn faction_for_town(&self, town_id: &str) -> &str {
        self.towns
            .get(town_id)
            .map(String::as_str)
            .unwrap_or(self.default_faction.as_str())
    }

    /// Clamps a rep value into repMin..=repMax.
    pub fn clamp_rep(&self, rep: i32) -> i32 {
        rep.clamp(self.rep_min, self.rep_max)
    }
}
