//! Input gathering, key actions, hotbar selection, and hand equipment changes.

mod build;
mod equipment;
mod hotbar;
mod keys;

#[path = "../build_mode/mod.rs"]
pub mod build_mode;

pub use equipment::apply_hand;
pub use keys::process_input;

/// Result of input processing for the frame.
pub enum InputOutcome {
    /// A menu is open, so game simulation is paused for this frame.
    MenuOpen,
    /// Player actions to feed into actors and simulation updates.
    Active {
        actions: game::Actions,
        attack: bool,
        dead: bool,
    },
}
