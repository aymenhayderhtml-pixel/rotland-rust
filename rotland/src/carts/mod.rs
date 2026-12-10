//! Carts in the game (V10 W5 V4): the hand cart pulled on foot and the car trailer hitched to a
//! car. Rules and numbers live in `game_player::carts` (`data/carts.json`); this is the game-loop
//! glue: following, the E prompt, storage and the `carts` save.

mod interact;
mod play;
mod solid;
mod step;

pub use interact::interact;
pub use play::CartPlay;
pub use step::step;

/// The key in `systems.extra` (from the rules crate).
pub use game::carts::CARTS_SAVE_ID;
