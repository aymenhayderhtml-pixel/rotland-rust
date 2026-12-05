use serde::{Deserialize, Serialize};

use super::config::DistressConfig;
use super::pick::pick_offers;

/// One Radio Distress rescue call: a survivor waiting at a world spot.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DistressCall {
    pub id: String,
    pub name: String,
    pub position: [f32; 3],
}

/// Why `accept` refused a call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DistressAcceptError {
    /// Already at `max_accepted`.
    Full,
    /// This call is already accepted.
    AlreadyAccepted,
    /// This call is not on the offer list.
    NotOffered,
}

/// Radio Distress: the calls on offer and the calls the player accepted.
#[derive(Clone, Debug, PartialEq)]
pub struct DistressState {
    config: DistressConfig,
    offers: Vec<DistressCall>,
    accepted: Vec<DistressCall>,
}

impl DistressState {
    pub fn new(config: DistressConfig) -> Self {
        Self {
            config,
            offers: Vec::new(),
            accepted: Vec::new(),
        }
    }

    /// Calls on offer right now.
    pub fn offers(&self) -> &[DistressCall] {
        &self.offers
    }

    /// Calls the player accepted.
    pub fn accepted(&self) -> &[DistressCall] {
        &self.accepted
    }

    /// Replaces the offers with a new deterministic pick.
    /// `spots` is (id, name, position) of rescue spots not yet rescued.
    /// Accepted calls are never offered again.
    pub fn refresh_offers(&mut self, spots: &[(String, String, [f32; 3])], seed: i32, day: i32) {
        let pool: Vec<(String, String, [f32; 3])> = spots
            .iter()
            .filter(|s| !self.accepted.iter().any(|a| a.id == s.0))
            .cloned()
            .collect();
        self.offers = pick_offers(&pool, self.config.offer_count, seed, day)
            .into_iter()
            .map(|i| DistressCall {
                id: pool[i].0.clone(),
                name: pool[i].1.clone(),
                position: pool[i].2,
            })
            .collect();
    }

    /// Accepts an offered call. Checks, in order: already accepted, not offered, full.
    pub fn accept(&mut self, id: &str) -> Result<DistressCall, DistressAcceptError> {
        if self.accepted.iter().any(|a| a.id == id) {
            return Err(DistressAcceptError::AlreadyAccepted);
        }
        let Some(pos) = self.offers.iter().position(|o| o.id == id) else {
            return Err(DistressAcceptError::NotOffered);
        };
        if self.accepted.len() >= self.config.max_accepted {
            return Err(DistressAcceptError::Full);
        }
        let call = self.offers.remove(pos);
        self.accepted.push(call.clone());
        Ok(call)
    }

    /// Drops an accepted call. It returns to the offers at the next refresh.
    pub fn abandon(&mut self, id: &str) -> bool {
        let before = self.accepted.len();
        self.accepted.retain(|a| a.id != id);
        self.accepted.len() != before
    }

    /// Removes rescued calls from the accepted list and the offers.
    /// Returns the accepted calls that were removed, so the caller can show a notice.
    pub fn prune_rescued(&mut self, is_rescued: &dyn Fn(&str) -> bool) -> Vec<DistressCall> {
        self.offers.retain(|o| !is_rescued(&o.id));
        let (gone, kept): (Vec<DistressCall>, Vec<DistressCall>) = self
            .accepted
            .drain(..)
            .partition(|a| is_rescued(&a.id));
        self.accepted = kept;
        gone
    }

    /// Replaces both lists (used by save loading).
    pub(super) fn set_lists(&mut self, offers: Vec<DistressCall>, accepted: Vec<DistressCall>) {
        self.offers = offers;
        self.accepted = accepted;
    }
}
