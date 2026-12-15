//! `ui`: which game screens are open. The HUD panel rectangles are not recorded yet.

use super::commands::Ctx;

/// The open screens: the hub, the camp screens and the developer panel.
pub fn ui(ctx: &mut Ctx) -> String {
    format!(
        "OK ui hub {} camp {} dev {}; HUD panel rects not recorded yet",
        ctx.ui.hub.is_some(),
        ctx.ui.camp_ui.is_some(),
        ctx.ui.dev_panel.open
    )
}
