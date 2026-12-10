//! Radio towers in the game (V10 W5 W7): the runtime, the drawn model, the leg colliders, the
//! hold-E climb and the map fog reveal. Rules in `game_camp::towers`.

mod climb;
mod colliders;
mod play;
mod step;

pub use climb::climb_block;
pub use play::TowerPlay;
pub use step::step;
