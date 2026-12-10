//! Carry weight line (V10 S5).
//!
//! A small pill beside the vitals shows "12.4 / 30 kg" while the bag is over
//! the carry limit: orange when heavy, red when down to a crawl. Layout and
//! colours come from the `hud` object in `data/weight.json`.

use engine::egui::{self, Align2, FontId, Rect, pos2, vec2};
use serde::Deserialize;

use super::config::parse_hex_color;
use super::text::draw_outline_text;

/// Live carry weight snapshot passed from gameplay into the HUD.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeightHudInfo {
    /// Weight in the bag, kg.
    pub total_kg: f32,
    /// The carry limit the speed steps use, kg.
    pub limit_kg: f32,
    /// 0 normal, 1 heavy (slow walk), 2 crawl.
    pub level: u8,
}

impl WeightHudInfo {
    pub fn new(total_kg: f32, limit_kg: f32, level: u8) -> Self {
        Self {
            total_kg,
            limit_kg,
            level: level.min(2),
        }
    }

    /// True while over the carry limit (the HUD line shows only then).
    pub fn is_heavy(&self) -> bool {
        self.level > 0
    }

    /// The weight text, e.g. "12.4 / 30 kg".
    pub fn label(&self) -> String {
        weight_text(self.total_kg, self.limit_kg)
    }
}

/// "12.4 / 30 kg": one decimal for the total, the limit without a needless ".0".
pub fn weight_text(total_kg: f32, limit_kg: f32) -> String {
    let limit = if (limit_kg - limit_kg.round()).abs() < 0.05 {
        format!("{limit_kg:.0}")
    } else {
        format!("{limit_kg:.1}")
    };
    format!("{total_kg:.1} / {limit} kg")
}

/// HUD layout and colours from `data/weight.json` (`hud` object).
#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct WeightHudConfig {
    x_px: f32,
    bottom_px: f32,
    width_px: f32,
    height_px: f32,
    font_px: f32,
    corner_px: f32,
    icon_px: f32,
    heavy_color: String,
    crawl_color: String,
    background: String,
}

impl Default for WeightHudConfig {
    fn default() -> Self {
        Self {
            x_px: 286.0,                         // data: weight.json hud.xPx
            bottom_px: 88.0,                     // data: weight.json hud.bottomPx
            width_px: 150.0,                     // data: weight.json hud.widthPx
            height_px: 20.0,                     // data: weight.json hud.heightPx
            font_px: 11.0,                       // data: weight.json hud.fontPx
            corner_px: 4.0,                      // data: weight.json hud.cornerPx
            icon_px: 4.0,                        // data: weight.json hud.iconPx
            heavy_color: "#ffb45e".to_string(),  // data: weight.json hud.heavyColor
            crawl_color: "#ff5959".to_string(),  // data: weight.json hud.crawlColor
            background: "#14100fc8".to_string(), // data: weight.json hud.background
        }
    }
}

impl WeightHudConfig {
    /// Reads the `hud` object from `data/weight.json`; defaults when it is missing or broken.
    fn load_default() -> Self {
        let path = paths::repo_path("data/weight.json");
        let Ok(text) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            return Self::default();
        };
        value
            .get("hud")
            .and_then(|hud| serde_json::from_value(hud.clone()).ok())
            .unwrap_or_default()
    }
}

/// Draws the weight pill (with a little weight dot) while the player is heavy.
pub fn draw_weight(
    painter: &egui::Painter,
    screen: &Rect,
    info: Option<&WeightHudInfo>,
    scale: f32,
) {
    let Some(info) = info else { return };
    if !info.is_heavy() {
        return;
    }
    let cfg = WeightHudConfig::load_default();
    let color = if info.level >= 2 {
        parse_hex_color(&cfg.crawl_color)
    } else {
        parse_hex_color(&cfg.heavy_color)
    };
    let rect = Rect::from_min_size(
        pos2(
            screen.min.x + cfg.x_px * scale,
            screen.max.y - cfg.bottom_px * scale,
        ),
        vec2(cfg.width_px * scale, cfg.height_px * scale),
    );
    painter.rect_filled(
        rect,
        cfg.corner_px * scale,
        parse_hex_color(&cfg.background),
    );
    let icon = cfg.icon_px * scale;
    painter.circle_filled(
        pos2(rect.min.x + icon * 2.0 + 2.0 * scale, rect.center().y),
        icon,
        color,
    );
    draw_outline_text(
        painter,
        pos2(rect.min.x + icon * 4.0 + 6.0 * scale, rect.center().y),
        Align2::LEFT_CENTER,
        &info.label(),
        FontId::proportional(cfg.font_px * scale),
        color,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weight_text_keeps_one_decimal_on_the_total() {
        assert_eq!(weight_text(12.4, 30.0), "12.4 / 30 kg");
        assert_eq!(weight_text(0.0, 27.5), "0.0 / 27.5 kg");
        assert_eq!(weight_text(41.26, 40.5), "41.3 / 40.5 kg");
    }

    #[test]
    fn only_a_heavy_load_shows() {
        assert!(!WeightHudInfo::new(10.0, 30.0, 0).is_heavy());
        assert!(WeightHudInfo::new(31.0, 30.0, 1).is_heavy());
        assert!(WeightHudInfo::new(45.0, 30.0, 2).is_heavy());
        // The level never goes past crawl.
        assert_eq!(WeightHudInfo::new(45.0, 30.0, 9).level, 2);
    }

    #[test]
    fn shipped_hud_layout_loads_from_data() {
        let cfg = WeightHudConfig::load_default();
        assert!(cfg.width_px > 0.0 && cfg.height_px > 0.0);
        assert!(cfg.font_px > 0.0);
    }
}
