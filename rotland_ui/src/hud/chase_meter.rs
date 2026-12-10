//! Night chase meter HUD (V10 W6 Z6): a small heat bar with 4 level pips, shown only at night.
//!
//! Layout and colours come from the `hud` object in `data/night_chase.json`.

use engine::egui::{self, Align2, FontId, Rect, pos2, vec2};
use serde::Deserialize;

use super::config::parse_hex_color;
use super::text::draw_outline_text;

/// Live chase snapshot passed from gameplay into the HUD.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChaseMeterInfo {
    /// 0..4.
    pub level: u8,
    /// Heat as 0..1 of the maximum.
    pub heat_fraction: f32,
}

impl ChaseMeterInfo {
    pub fn new(level: u8, heat_fraction: f32) -> Self {
        Self {
            level: level.min(4),
            heat_fraction: if heat_fraction.is_finite() {
                heat_fraction.clamp(0.0, 1.0)
            } else {
                0.0
            },
        }
    }
}

/// HUD layout and colours from `data/night_chase.json` (`hud` object).
#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct ChaseHudConfig {
    bar_left_px: f32,
    bar_bottom_px: f32,
    bar_width_px: f32,
    bar_height_px: f32,
    pip_count: u32,
    pip_gap_px: f32,
    back_color: String,
    fill_color: String,
    hot_color: String,
    label_gap_px: f32,
    label_font_px: f32,
}

impl Default for ChaseHudConfig {
    fn default() -> Self {
        Self {
            bar_left_px: 24.0,
            bar_bottom_px: 150.0,
            bar_width_px: 96.0,
            bar_height_px: 8.0,
            pip_count: 4,
            pip_gap_px: 4.0,
            back_color: "#1a1a1a".to_string(),
            fill_color: "#ffd23d".to_string(),
            hot_color: "#ff5a4a".to_string(),
            label_gap_px: 6.0,
            label_font_px: 12.0,
        }
    }
}

impl ChaseHudConfig {
    /// Reads the `hud` object from `data/night_chase.json`; defaults when it is missing or broken.
    fn load_default() -> Self {
        let path = paths::repo_path("data/night_chase.json");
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

/// Draws the chase bar and its pips. `info` is None by day, which hides it.
pub fn draw_chase_meter(
    painter: &egui::Painter,
    screen: &Rect,
    info: Option<&ChaseMeterInfo>,
    scale: f32,
) {
    let Some(info) = info else { return };
    let cfg = ChaseHudConfig::load_default();
    let count = cfg.pip_count.max(1);
    let height = (cfg.bar_height_px * scale).max(1.0);
    let left = screen.min.x + cfg.bar_left_px * scale;
    let bottom = screen.max.y - cfg.bar_bottom_px * scale;
    let total_width = (cfg.bar_width_px * scale).max(1.0);
    let gap = cfg.pip_gap_px.max(0.0) * scale;
    let pip_width =
        ((total_width - gap * (count.saturating_sub(1)) as f32) / count as f32).max(1.0);

    let color = if info.level >= 4 {
        parse_hex_color(&cfg.hot_color)
    } else {
        parse_hex_color(&cfg.fill_color)
    };
    let back = parse_hex_color(&cfg.back_color);

    // 4 pips: a full one per passed level, and the heat slowly fills the next.
    let heat_pips = info.heat_fraction * count as f32;
    for i in 0..count {
        let x = left + i as f32 * (pip_width + gap);
        let pip = Rect::from_min_size(pos2(x, bottom - height), vec2(pip_width, height));
        painter.rect_filled(pip, height * 0.5, back);
        let fill = (heat_pips - i as f32).clamp(0.0, 1.0);
        if fill > 0.0 {
            let filled = Rect::from_min_size(pip.min, vec2(pip.width() * fill, height));
            painter.rect_filled(filled, height * 0.5, color);
        }
    }

    draw_outline_text(
        painter,
        pos2(left, bottom - height - cfg.label_gap_px * scale),
        Align2::LEFT_BOTTOM,
        &format!("CHASE {}", info.level),
        FontId::proportional(cfg.label_font_px * scale),
        color,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn info_clamps_its_values() {
        let info = ChaseMeterInfo::new(9, 1.7);
        assert_eq!(info.level, 4);
        assert_eq!(info.heat_fraction, 1.0);
        assert_eq!(ChaseMeterInfo::new(2, f32::NAN).heat_fraction, 0.0);
    }
}
