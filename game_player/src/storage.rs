//! Where the open storage screen keeps its items: a car trunk, the horse's saddlebags,
//! or a boat hold. The key is a short text so it can sit in the app's open-state field.
//!
//! Keys: a car is its bare car id (no prefix, so the car code keeps working),
//! the horse is `"horse"`, a boat is `"boat:<id>"`, a cart is `"cart:<id>"`,
//! and a raft hold is `"raft:<id>"` (V10 RD).

/// The storage a hub trunk screen is showing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StorageTarget {
    /// A parked car's trunk, by car id.
    Car(String),
    /// The tamed horse's saddlebags.
    Horse,
    /// A motor boat's hold, by boat id.
    Boat(String),
    /// A hand cart or car trailer, by cart id.
    Cart(String),
    /// A raft or skiff hold, by raft id (V10 RD).
    Raft(String),
}

const HORSE_KEY: &str = "horse";
const BOAT_PREFIX: &str = "boat:";
const CART_PREFIX: &str = "cart:";
const RAFT_PREFIX: &str = "raft:";

impl StorageTarget {
    /// The text key for this target (see the module docs).
    pub fn key(&self) -> String {
        match self {
            StorageTarget::Car(id) => id.clone(),
            StorageTarget::Horse => HORSE_KEY.to_string(),
            StorageTarget::Boat(id) => format!("{BOAT_PREFIX}{id}"),
            StorageTarget::Cart(id) => format!("{CART_PREFIX}{id}"),
            StorageTarget::Raft(id) => format!("{RAFT_PREFIX}{id}"),
        }
    }

    /// Reads a key back into a target. Empty text and `"boat:"` (no boat id) give `None`.
    pub fn from_key(key: &str) -> Option<StorageTarget> {
        if key.is_empty() {
            return None;
        }
        if key == HORSE_KEY {
            return Some(StorageTarget::Horse);
        }
        if let Some(id) = key.strip_prefix(BOAT_PREFIX) {
            return if id.is_empty() {
                None
            } else {
                Some(StorageTarget::Boat(id.to_string()))
            };
        }
        if let Some(id) = key.strip_prefix(CART_PREFIX) {
            return if id.is_empty() {
                None
            } else {
                Some(StorageTarget::Cart(id.to_string()))
            };
        }
        if let Some(id) = key.strip_prefix(RAFT_PREFIX) {
            return if id.is_empty() {
                None
            } else {
                Some(StorageTarget::Raft(id.to_string()))
            };
        }
        Some(StorageTarget::Car(key.to_string()))
    }

    /// The heading the owner sees on the screen.
    pub fn title(&self) -> &'static str {
        match self {
            StorageTarget::Car(_) => "Car trunk",
            StorageTarget::Horse => "Saddlebags",
            StorageTarget::Boat(_) => "Boat hold",
            StorageTarget::Cart(_) => "Cart storage",
            StorageTarget::Raft(_) => "Raft hold",
        }
    }
}
