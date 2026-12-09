//! Player-claimed buildings (V10 W4 B4): a Claim Flag turns a cleared house into a
//! safehouse with a bed, a storage chest and boarded windows.
//!
//! Everything here is pure logic: the game loop passes the player's spot, whether it is
//! indoors, how many zombies are near and the board numbers (from data/breaching.json),
//! and reads back the claim list.

mod config;
mod rules;
mod save;
mod state;

pub use config::{ClaimPrompts, ClaimsConfig};
pub use rules::{claim_check, zombies_within, BoardRules, ClaimBlock};
pub use state::{Claim, Claims, CLAIMS_SAVE_ID};

#[cfg(test)]
mod tests;
