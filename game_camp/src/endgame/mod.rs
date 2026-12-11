//! Victory paths (Rescue, Rebuild, Purge), ending screens and legacy boons.
//! Rules live here; numbers in data/endgame.json.

pub mod config;
pub mod legacy;
pub mod progress;
pub mod screen;
pub mod start_boon;
pub mod state;

#[cfg(test)]
mod tests;

pub use config::{BoonDef, BoonKind, EndgameConfig, EndingDef};
pub use legacy::{Legacy, LEGACY_FILE};
pub use progress::{ending_met, reached_endings, EndgameProgress};
pub use screen::{ending_screen, EndgameStats, EndingScreen};
pub use start_boon::{start_boon, StartBoon};
pub use state::{EndgameState, SAVE_ID};
