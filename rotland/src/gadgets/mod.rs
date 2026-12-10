//! Gadgets in the game (V10 W6 C4): the runtime for smoke grenades, hand flares, noise
//! decoys, bear traps, C4 and the detonator. Their rules live in `game_world::gadgets`.

mod effects;
mod play;

pub use play::GadgetsPlay;
