//! Color palette and sizing constants for the menu theme.

use engine::egui::Color32;

// Palette — dark charcoal panels, weathered road-sign rust-orange accent, off-white text,
// muted survivor green ("safe"), and hazard red ("danger").
pub const PANEL_BG: Color32 = Color32::from_rgba_premultiplied(18, 20, 22, 234); // new: DECISIONS 2026-11-21
pub const CARD_BG: Color32 = Color32::from_rgba_premultiplied(26, 29, 33, 240); // new: DECISIONS 2026-11-21
pub const CARD_EMPTY_BG: Color32 = Color32::from_rgba_premultiplied(12, 13, 15, 196); // new: DECISIONS 2026-11-21
pub const BORDER: Color32 = Color32::from_rgb(60, 65, 71); // new: DECISIONS 2026-11-21
pub const DIVIDER: Color32 = Color32::from_rgba_premultiplied(35, 38, 41, 115); // new: DECISIONS 2026-11-21

pub const ACCENT: Color32 = Color32::from_rgb(214, 102, 42); // new: DECISIONS 2026-11-21
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(234, 122, 58); // new: DECISIONS 2026-11-21
pub const ACCENT_SUBTLE: Color32 = Color32::from_rgba_premultiplied(37, 18, 7, 44); // new: DECISIONS 2026-11-21

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(238, 235, 227); // new: DECISIONS 2026-11-21
pub const TEXT_MUTED: Color32 = Color32::from_rgb(154, 152, 146); // new: DECISIONS 2026-11-21
pub const TEXT_DISABLED: Color32 = Color32::from_rgb(104, 104, 102); // new: DECISIONS 2026-11-21

pub const SAFE: Color32 = Color32::from_rgb(98, 156, 94); // new: DECISIONS 2026-11-21
pub const SAFE_HOVER: Color32 = Color32::from_rgb(120, 180, 114); // new: DECISIONS 2026-11-21
pub const DANGER: Color32 = Color32::from_rgb(186, 62, 54); // new: DECISIONS 2026-11-21
pub const DANGER_HOVER: Color32 = Color32::from_rgb(214, 80, 70); // new: DECISIONS 2026-11-21

pub const PAUSE_DIM: Color32 = Color32::from_rgba_premultiplied(6, 8, 9, 165); // new: DECISIONS 2026-11-21
pub const SETTINGS_DIM: Color32 = Color32::from_rgba_premultiplied(7, 9, 10, 188); // new: DECISIONS 2026-11-21
pub const MODAL_DIM: Color32 = Color32::from_rgba_premultiplied(4, 5, 6, 175); // new: DECISIONS 2026-11-21

pub(super) const BTN_BG: Color32 = Color32::from_rgba_premultiplied(29, 32, 35, 232); // new: DECISIONS 2026-11-21
pub(super) const BTN_HOVER: Color32 = Color32::from_rgba_premultiplied(42, 46, 52, 246); // new: DECISIONS 2026-11-21
pub(super) const BTN_ACTIVE: Color32 = Color32::from_rgba_premultiplied(53, 49, 45, 250); // new: DECISIONS 2026-11-21
pub(super) const BTN_DISABLED: Color32 = Color32::from_rgba_premultiplied(14, 15, 16, 150); // new: DECISIONS 2026-11-21
pub(super) const CONTROL_BG: Color32 = Color32::from_rgb(36, 40, 45); // new: DECISIONS 2026-11-21
pub(super) const EXTREME_BG: Color32 = Color32::from_rgb(14, 16, 18); // new: DECISIONS 2026-11-21

// Base sizing at 1280x720 (scaled linearly by screen height up to 2560x1440).
pub(super) const BASE_HEIGHT: f32 = 720.0; // new: DECISIONS 2026-11-21
pub(super) const MIN_SCALE: f32 = 0.85; // new: DECISIONS 2026-11-21
pub(super) const MAX_SCALE: f32 = 1.85; // new: DECISIONS 2026-11-21

pub const CORNER_PANEL: f32 = 6.0; // new: DECISIONS 2026-11-21
pub const CORNER_CONTROL: f32 = 4.0; // new: DECISIONS 2026-11-21
pub const BTN_HEIGHT: f32 = 44.0; // new: DECISIONS 2026-11-21
pub const BTN_HEIGHT_COMPACT: f32 = 36.0; // new: DECISIONS 2026-11-21

pub const FONT_TITLE: f32 = 62.0; // new: DECISIONS 2026-11-21
pub const FONT_HEADING: f32 = 26.0; // new: DECISIONS 2026-11-21
pub const FONT_SUBHEADING: f32 = 18.0; // new: DECISIONS 2026-11-21
pub const FONT_BUTTON: f32 = 17.0; // new: DECISIONS 2026-11-21
pub const FONT_BODY: f32 = 15.0; // new: DECISIONS 2026-11-21
pub const FONT_HELP: f32 = 12.5; // new: DECISIONS 2026-11-21
