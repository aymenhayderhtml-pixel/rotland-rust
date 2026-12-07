//! Engine stats, display requests, and window cursor management.

mod collect;
mod play;
mod world;

pub use collect::get_stats;

use super::state::{SessionState, UiState};
use crate::display;

/// Render scale and V-Sync from Settings, applied while playing (--scale / --vsync still win).
pub fn display(ui: &UiState) -> Option<engine::DisplayRequest> {
    ui.menus.as_ref().map(|m| display::display_request(&m.settings))
}

/// Returns whether the mouse cursor should be captured by the window.
pub fn cursor_grab(ui: &UiState, session: &SessionState) -> Option<bool> {
    if session.bench.is_some() {
        return Some(false);
    }
    if session.scene == "play" && !session.free_cam {
        Some(
            ui.cursor_captured
                && !ui.screen_open()
                && !ui.menus.as_ref().is_some_and(|m| m.wants_cursor()),
        )
    } else {
        None
    }
}

/// Returns whether the game loop should terminate.
pub fn should_quit(session: &SessionState) -> bool {
    session.quit
}
