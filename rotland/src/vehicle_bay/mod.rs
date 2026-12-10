//! The vehicle bay (V10 W6 V2): fit bolt-on car armor and service wear parts from the bag.
//!
//! The pure fitting rules live in `game_player` (`vehicles::armor`); this module only
//! builds the panel rows and applies the player's pick to the car and their bag.

// Not wired to a key yet (rough, see the V10 W6 wave notes), so the parts are unused in the game binary.
#![allow(dead_code)]

mod play;
mod view;

