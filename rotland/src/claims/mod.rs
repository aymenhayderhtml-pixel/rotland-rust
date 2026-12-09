//! Claim flags in the game (V10 W4 B4): a cleared building becomes a safehouse with a
//! bed, a storage chest and boards. The rules live in `game_camp::claims`.
//!
//! The claim list is saved under the `claims` key.

mod interact;
mod place;
mod props;
mod save;

use game::building::breach::BoardingJob;
use game::claims::{Claims, ClaimsConfig};
use glam::Vec3;

pub use save::CLAIMS_SAVE_ID;

/// What an interaction at a claim asks the frame to do besides the prompt.
#[derive(Clone, Debug, PartialEq)]
pub enum ClaimEffect {
    /// Sleep: jump the clock to this hour and save.
    Slept { hour: f32 },
    /// Open the safehouse storage (the shared bank screen).
    OpenStorage,
}

/// One frame's claim prompt.
pub struct ClaimPrompt {
    pub text: String,
    pub distance: f32,
    pub effect: Option<ClaimEffect>,
    /// The press was used (another system must not also use E).
    pub consumed: bool,
}

/// Claim state kept in the play state.
#[derive(Default)]
pub struct ClaimsPlay {
    /// `data/claims.json`; `None` when the file fails to load (claims then stay off).
    pub cfg: Option<ClaimsConfig>,
    /// The claimed safehouses.
    pub state: Claims,
    /// The boarding job in progress (the breaching job, reused).
    pub job: Option<BoardingJob>,
    /// The bed was used: save the game at the end of the frame.
    pub pending_save: bool,
}

impl ClaimsPlay {
    /// Loads `data/claims.json`. A broken file logs a warning and turns claims off.
    pub fn load() -> Self {
        match ClaimsConfig::from_repo() {
            Ok(cfg) => Self { cfg: Some(cfg), ..Default::default() },
            Err(e) => {
                log::warn!("claims off: {e}");
                Self::default()
            }
        }
    }

    /// The loaded claim settings, if any.
    pub fn config(&self) -> Option<&ClaimsConfig> {
        self.cfg.as_ref()
    }

    /// True when `at` lies inside a claimed safehouse.
    pub fn inside_any(&self, at: Vec3) -> bool {
        self.cfg
            .as_ref()
            .is_some_and(|cfg| self.state.inside_any(at, cfg.inside_radius_m))
    }

    /// Fills a prompt template with `{name}` placeholders (same syntax as the breaching texts).
    fn fill(template: &str, pairs: &[(&str, String)]) -> String {
        game::building::breach::fill(template, pairs)
    }
}
