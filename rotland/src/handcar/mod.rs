//! V5 wiring: the rail handcar on the train loop. Rules live in `game::handcar`; this part
//! boards and pumps it, buys train upgrades, and saves it (key `handcar`).

mod hud;
mod step;
mod upgrade;

pub use hud::draw_hud;
pub use step::step_frame;
use game::handcar::{from_value, HandcarConfig, CarUpgrades, HandcarState};
use world::rail::RailLine;

/// The parked handcar starts this far past the first station, so E boards it, not the train stop.
// new: DECISIONS 2026-12-10 (park clear of the station platform so E boards the handcar)
const PARK_AHEAD_M: f32 = 12.0;

/// The handcar on the rail loop, the upgrades bought, and a short message for the HUD.
pub struct HandcarWorld {
    pub state: HandcarState,
    pub ups: CarUpgrades,
    pub cfg: HandcarConfig,
    /// A message (for example "Bought the cargo car") and its seconds left.
    pub note: Option<(String, f32)>,
}

impl HandcarWorld {
    /// A new or restored handcar. A missing save value parks it just past the first station.
    pub fn new(saved: Option<&serde_json::Value>, rail: &RailLine) -> Self {
        let cfg = HandcarConfig::load().unwrap_or_else(|e| {
            log::warn!("{e}");
            HandcarConfig::embedded()
        });
        let (mut state, ups) = from_value(saved, &cfg);
        if saved.is_none() {
            state.s = rail.stations().first().map_or(0.0, |st| st.s + PARK_AHEAD_M);
        }
        Self { state, ups, cfg, note: None }
    }
}
