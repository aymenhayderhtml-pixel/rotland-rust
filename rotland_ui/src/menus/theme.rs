//! Shared visual theme, typography scale, and custom widgets for Rotland's menus.
//!
//! Styled around weathered road-sign rust-orange accents on dark translucent charcoal panels,
//! scoped to menu rendering via [`with_menu_style`] so the HUD and other screens stay unchanged.

mod palette;
mod paint;
mod scale;
mod style;
mod widgets;

#[cfg(test)]
mod tests;

pub use paint::{paint_divider, paint_left_gradient, paint_top_accent, panel_frame};
pub use palette::{
    ACCENT, ACCENT_HOVER, ACCENT_SUBTLE, BORDER, BTN_HEIGHT, BTN_HEIGHT_COMPACT, CARD_BG,
    CARD_EMPTY_BG, CORNER_CONTROL, CORNER_PANEL, DANGER, DANGER_HOVER, DIVIDER, FONT_BODY,
    FONT_BUTTON, FONT_HEADING, FONT_HELP, FONT_SUBHEADING, FONT_TITLE, MODAL_DIM, PANEL_BG,
    PAUSE_DIM, SAFE, SAFE_HOVER, SETTINGS_DIM, TEXT_DISABLED, TEXT_MUTED, TEXT_PRIMARY,
};
pub use scale::{margin, radius, ui_scale};
pub use style::with_menu_style;
pub use widgets::{ButtonTone, menu_button, status_badge, tab_button};
