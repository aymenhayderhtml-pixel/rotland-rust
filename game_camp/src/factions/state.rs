//! Faction reputation state: -100..=100 per faction, tiers, trader standing and rep changes.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::config::{FactionsConfig, RepTierDef};

/// Save id of the faction standings (`extra["factions"]`).
pub const FACTIONS_SAVE_ID: &str = "factions";

/// The trader id of the camp shop (data/factions.json traders).
pub const CAMP_TRADER_ID: &str = "camp_trader";

/// What one trader's faction standing means right now.
#[derive(Clone, Debug, PartialEq)]
pub struct TraderStanding {
    pub faction_id: String,
    pub rep: i32,
    pub tier: String,
    pub price_mult: f32,
    pub refuses: bool,
}

/// Reputation with every faction, clamped to repMin..=repMax. Saved under "factions".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FactionState {
    #[serde(default)]
    rep: BTreeMap<String, i32>,
}

impl FactionState {
    /// Fresh standings: every faction at its startRep.
    pub fn new(config: &FactionsConfig) -> Self {
        let mut state = Self::default();
        state.ensure(config);
        state
    }

    /// Adds any faction a save does not have yet (old saves) at its start rep.
    pub fn ensure(&mut self, config: &FactionsConfig) {
        for faction in &config.factions {
            self.rep
                .entry(faction.id.clone())
                .or_insert_with(|| config.clamp_rep(faction.start_rep));
        }
    }

    /// Current rep with a faction (0 for an unknown id).
    pub fn rep(&self, faction_id: &str) -> i32 {
        self.rep.get(faction_id).copied().unwrap_or(0)
    }

    /// Sets a rep, clamped to the config range.
    pub fn set_rep(&mut self, faction_id: &str, value: i32, config: &FactionsConfig) {
        self.rep.insert(faction_id.to_string(), config.clamp_rep(value));
    }

    /// Adds (or subtracts) rep, clamped to the config range. Returns the new value.
    /// Unknown faction ids change nothing.
    pub fn add_rep(&mut self, faction_id: &str, delta: i32, config: &FactionsConfig) -> i32 {
        if config.faction(faction_id).is_none() {
            return self.rep(faction_id);
        }
        let next = config.clamp_rep(self.rep(faction_id).saturating_add(delta));
        self.rep.insert(faction_id.to_string(), next);
        next
    }

    /// Every saved standing, for saving and display.
    pub fn entries(&self) -> impl Iterator<Item = (&str, i32)> {
        self.rep.iter().map(|(id, v)| (id.as_str(), *v))
    }

    /// The rep tier of a faction right now.
    pub fn tier<'a>(&self, faction_id: &str, config: &'a FactionsConfig) -> Option<&'a RepTierDef> {
        config.tier_for(self.rep(faction_id))
    }

    /// The tier's display name ("Neutral" when no tier matches).
    pub fn tier_name<'a>(&self, faction_id: &str, config: &'a FactionsConfig) -> &'a str {
        self.tier(faction_id, config)
            .map_or("Neutral", |t| t.name.as_str())
    }

    /// Price multiplier from the faction's tier (1.0 when no tier matches).
    pub fn price_multiplier(&self, faction_id: &str, config: &FactionsConfig) -> f32 {
        self.tier(faction_id, config)
            .map_or(1.0, |t| t.price_mult)
    }

    /// True when the faction's rep is at or below the refusal floor: its traders will not trade.
    pub fn refuses(&self, faction_id: &str, config: &FactionsConfig) -> bool {
        self.rep(faction_id) <= config.refuse_at_or_below
    }

    /// The standing summary for one trader.
    pub fn standing_for_trader(&self, trader_id: &str, config: &FactionsConfig) -> TraderStanding {
        let faction_id = config.faction_for_trader(trader_id).to_string();
        TraderStanding {
            rep: self.rep(&faction_id),
            tier: self.tier_name(&faction_id, config).to_string(),
            price_mult: self.price_multiplier(&faction_id, config),
            refuses: self.refuses(&faction_id, config),
            faction_id,
        }
    }

    /// A finished guild job raises the guild faction's rep. Returns the new rep.
    pub fn on_guild_job(&mut self, config: &FactionsConfig) -> i32 {
        let faction = config.guild_faction.clone();
        self.add_rep(&faction, config.guild_job_rep, config)
    }

    /// Killing a faction's NPC lowers its rep. Returns the new rep.
    pub fn on_npc_killed(&mut self, faction_id: &str, config: &FactionsConfig) -> i32 {
        self.add_rep(faction_id, -config.npc_kill_rep, config)
    }

    /// Selling to a faction's trader raises its rep a little. Returns the new rep.
    pub fn on_sold_to_trader(&mut self, trader_id: &str, config: &FactionsConfig) -> i32 {
        let faction = config.faction_for_trader(trader_id).to_string();
        self.add_rep(&faction, config.sell_rep, config)
    }
}
