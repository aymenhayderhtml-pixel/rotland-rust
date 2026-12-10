//! The vehicle bay (V10 W6 V2, V10 P1 PE): fit wear parts and bolt-on car armor from the bag.
//!
//! The pure fitting rules live in `game_player` (`vehicles::armor`, `vehicles::parts`); this module
//! builds the panel rows, opens it next to a parked car (key Y) and applies the player's pick.

pub mod input;
pub mod play;
pub mod view;
