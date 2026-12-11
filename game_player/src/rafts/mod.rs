//! Cargo rafts, skiffs and the shore dock (V6): tuning, motion, storage, parking and saves.

pub mod config;
pub mod dock;
pub mod hold;
pub mod motion;
pub mod save;

pub use config::{DockTuning, RaftTuning, RaftsConfig};
pub use dock::{Dock, is_parked};
pub use motion::{Raft, RaftControls, RaftKind, RaftStep, step};
pub use save::{from_value, to_value};
