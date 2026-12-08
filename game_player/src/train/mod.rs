//! Boarding and riding the passenger train.

mod config;
mod save;
mod state;
#[cfg(test)]
mod tests;

pub use config::TrainConfig;
pub use save::{KEY as SAVE_KEY, TrainSave, restore, to_extra};
pub use state::{
    BlockKind, PendingBlock, Ride, TrainEvent, TrainPhase, TrainState,
};
