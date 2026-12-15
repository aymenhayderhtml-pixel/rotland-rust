//! Gameplay wiring for the fatigue bar (V10 W8 S7): the numbers from data/fatigue.json and
//! the value saved under the `fatigue` key.

use game::fatigue::{FatigueConfig, FatigueState};

/// Save key of the fatigue value (`systems.extra`).
pub const FATIGUE_SAVE_ID: &str = "fatigue";

/// Fatigue state kept in the play state.
#[derive(Default)]
pub struct FatiguePlay {
    pub cfg: FatigueConfig,
    pub state: FatigueState,
}

impl FatiguePlay {
    /// Loads `data/fatigue.json`; a broken file logs a warning and uses the defaults.
    pub fn load() -> Self {
        let cfg = FatigueConfig::from_repo().unwrap_or_else(|e| {
            log::warn!("data/fatigue.json: {e}; fatigue uses defaults");
            FatigueConfig::default()
        });
        Self { cfg, state: FatigueState::new() }
    }

    /// Adds the fatigue of one piece of work (melee swing, mine hit) from data/fatigue.json.
    pub fn add_work(&mut self, amount: f32) {
        self.state.add_work(&self.cfg, amount);
    }

    /// Stamina regen multiplier from the current fatigue.
    pub fn regen_multiplier(&self) -> f32 {
        self.state.regen_multiplier(&self.cfg)
    }

    /// Writes the fatigue value into `systems.extra`.
    pub fn save_into(&self, extra: &mut std::collections::HashMap<String, serde_json::Value>) {
        extra.insert(FATIGUE_SAVE_ID.into(), self.state.to_save());
    }

    /// Restores the value (old saves have no key: starts at 0).
    pub fn restore(&mut self, value: Option<&serde_json::Value>) {
        self.state.from_save(value);
    }
}
