//! V10 N4: the order wheel (hold a key) and the orders given to companions and the dog.
//!
//! Pure rules only: the wheel state, the order state machine of one follower, and the
//! dog training (level and specialty at level 5). The game wiring lives in
//! `rotland/src/companion_orders/`.

pub mod config;
pub mod specialty;
pub mod state;

#[cfg(test)]
mod tests;

pub use config::OrdersConfig;
pub use specialty::{DogProgress, DogSpecialty, tracker_marks};
pub use state::{
    MemberOrder, OrderWheel, SquadOrder, nearest_point, pick_attack_target, slot_for_aim,
};
