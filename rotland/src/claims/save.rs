//! Saving the claim list under the "claims" key.

use game::claims::Claims;

use super::ClaimsPlay;

/// Save key of the claim list (`systems.extra`).
pub const CLAIMS_SAVE_ID: &str = game::claims::CLAIMS_SAVE_ID;

impl ClaimsPlay {
    /// The save value of the claim list.
    pub fn to_save(&self) -> serde_json::Value {
        self.state.to_save()
    }

    /// Writes the claim list into `systems.extra`.
    pub fn save_into(&self, extra: &mut std::collections::HashMap<String, serde_json::Value>) {
        extra.insert(CLAIMS_SAVE_ID.into(), self.to_save());
    }

    /// Restores the claim list (a missing key keeps an empty list, old saves load).
    pub fn restore(&mut self, value: Option<&serde_json::Value>) {
        let max = self.cfg.as_ref().map_or(3, |c| c.max_claims);
        match value {
            Some(v) => self.state.from_save(v, max),
            None => self.state = Claims::new(),
        }
    }
}
