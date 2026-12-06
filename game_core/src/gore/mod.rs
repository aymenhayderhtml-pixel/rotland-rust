//! Visible wounds and limb loss (R87, medium gore). Pure rules: `config.rs` (`data/gore.json`),
//! `strong.rs` (which hits are strong), `wounds.rs` (capped wound marks), `limbs.rs` (which limb
//! a hit is on, the loss, the lethal head), `loose.rs` (flying pieces, capped). Game hooks are in
//! `rotland/src/zombies/gore*.rs` and the drawing in `rotland/src/gore_view/`.

mod config;
mod limbs;
mod loose;
mod strong;
mod wounds;
#[cfg(test)]
mod tests;

pub use config::{GoreConfig, GoreConfigError, LimbDef};
pub use limbs::{pick_limb, subtree_of, LimbCut, LimbState, LossOutcome, LostLimb};
pub use loose::{LooseLimb, LooseLimbs, LooseParams};
pub use strong::is_strong_hit;
pub use wounds::{is_fresh, Wound, WoundList};
