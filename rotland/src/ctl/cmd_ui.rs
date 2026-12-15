//! `ui`: the HUD panel rectangles of the last frame, with overlaps and panels off the screen (F3-HUD).

use engine::egui::Rect;
use rotland_ui::hud::layout;

use super::commands::Ctx;

/// `OK ui <n> panels, overlaps: a/b, ...; off-screen: ...` (`none` when a list is empty).
pub fn ui(_ctx: &mut Ctx) -> String {
    let panels = layout::panels();
    let screen = layout::screen().unwrap_or(Rect::NOTHING);
    let pairs: Vec<String> = layout::overlaps(&panels).iter().map(|(a, b)| format!("{a}/{b}")).collect();
    let off = layout::off_screen(&panels, screen);
    let list = |v: &[String]| if v.is_empty() { "none".to_string() } else { v.join(", ") };
    let off: Vec<String> = off.iter().map(|s| s.to_string()).collect();
    format!(
        "OK ui {} panels, overlaps: {}; off-screen: {}",
        panels.len(),
        list(&pairs),
        list(&off)
    )
}
