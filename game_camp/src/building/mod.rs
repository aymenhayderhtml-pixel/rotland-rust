//! Base building core module: data definitions, placement validation, state management.

mod def;
mod plan;
mod state;
mod tier;
pub mod breach;
pub mod siege;

pub use def::*;
pub use plan::*;
pub use state::*;
pub use tier::*;
