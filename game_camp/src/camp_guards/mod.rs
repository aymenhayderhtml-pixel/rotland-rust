//! Camp guards shooting system (port of SettlementGuard.cs and GuardRifle.cs).

mod config;
mod guards;
mod types;
mod workers;

pub use config::*;
pub use guards::*;
pub use types::*;
pub use workers::add_worker_posts;
