//! Breaching (R84): group pushing on doors, windows and barricades, damage states, boarding up
//! from inside and repair with wood. Pure logic; the game wires it in `rotland`.

pub mod boards;
pub mod config;
pub mod crowd;
pub mod job;
pub mod states;

pub use boards::{board_up, max_hp, remove_board, repair_with_wood, BoardOutcome, BreachError, RepairOutcome};
pub use config::{fill, BoardVisual, BreachConfig};
pub use crowd::{count_pushers, hit_amount, push_multiplier, seconds_to_break};
pub use job::BoardingJob;
pub use states::{damage_state, DamageState};
