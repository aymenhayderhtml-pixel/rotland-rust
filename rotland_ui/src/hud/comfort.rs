//! Comfort and Rested buff pills (V10 S4).
//!
//! While the player is at camp, a "Comfort n/15" pill shows the score and a thin bar
//! fills while resting. While the Rested buff is on, a "Rested m:ss" pill shows the
//! time left. Layout and colours come from the `hud` object in `data/comfort.json`.

use engine::egui::{self, Align2, Color32, FontId, Rect, pos2, vec2};
use serde::Deserialize;

use super::config::parse_hex_color;
use super::text::draw_outline_text;

/// Live comfort snapshot passed from gameplay into the HUD.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComfortHudInfo {
    /// Comfort score at the player's camp spot (0 when not at camp).
    pub score: u32,
    /// The highest score the data allows.
    pub max_score: u32,
    /// How far the rest that starts the buff has come, 0..1.
    pub rest_fraction: f32,
    /// Seconds of Rested buff left (0 when not rested).
    pub buff_seconds: f32,
    /// Full length of the Rested buff in seconds (for its bar).
    pub buff_total_seconds: f32,
}

/// HUD layout and colours from `data/comfort.json` (`hud` object).
#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct ComfortHudConfig {
    x_px: f32,
    bottom_px: f32,
    pill_height_px: f32,
    corner_px: f32,
    font_px: f32,
    gap_px: f32,
    comfort_width_px: f32,
    buff_width_px: f32,
    bar_height_px: f32,
    bar_inset_px: f32,
    comfort_color: String,
    buff_color: String,
    background: String,
}

impl Default for ComfortHudConfig {
    fn default() -> Self {
        Self {
            x_px: 286.0,             // data: comfort.json hud.xPx
            bottom_px: 64.0,         // data: comfort.json hud.bottomPx
            pill_height_px: 20.0,    // data: comfort.json hud.pillHeightPx
            corner_px: 4.0,          // data: comfort.json hud.cornerPx
            font_px: 11.0,           // data: comfort.json hud.fontPx
            gap_px: 6.0,             // data: comfort.json hud.gapPx
            comfort_width_px: 96.0,  // data: comfort.json hud.comfortWidthPx
            buff_width_px: 96.0,     // data: comfort.json hud.buffWidthPx
            bar_height_px: 3.0,      // data: comfort.json hud.barHeightPx
            bar_inset_px: 6.0,       // data: comfort.json hud.barInsetPx
            comfort_color: "#ffb45e".to_string(), // data: comfort.json hud.comfortColor
            buff_color: "#8fe38f".to_string(),    // data: comfort.json hud.buffColor
            background: "#0f1410c8".to_string(),  // data: comfort.json hud.background
        }
    }
}

impl ComfortHudConfig {
    /// Reads the `hud` object from `data/comfort.json`; defaults when it is missing or broken.
    fn load_default() -> Self {
        let path = paths::repo_path("data/comfort.json");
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

/// Draws the comfort pill (at camp) and the Rested buff pill.
pub fn draw_comfort(
    painter: &egui::Painter,
    screen: &Rect,
    info: Option<&ComfortHudInfo>,
    scale: f32,
) {
    let Some(info) = info else { return };
    if info.score == 0 && info.rest_fraction <= 0.0 && info.buff_seconds <= 0.0 {
        return;
    }
    let cfg = ComfortHudConfig::load_default();
    let y = screen.max.y - cfg.bottom_px * scale;
    let mut x = screen.min.x + cfg.x_px * scale;

    if info.score > 0 || info.rest_fraction > 0.0 {
        let rect = pill_rect(x, y, cfg.comfort_width_px, &cfg, scale);
        super::layout::note("comfort", rect);
        draw_pill(
            painter,
            rect,
            &cfg,
            scale,
            "Comfort",
            &format!("{}/{}", info.score, info.max_score),
            parse_hex_color(&cfg.comfort_color),
            info.rest_fraction,
        );
        x += cfg.comfort_width_px * scale + cfg.gap_px * scale;
    }

    if info.buff_seconds > 0.0 {
        let frac = if info.buff_total_seconds > 0.0 {
            info.buff_seconds / info.buff_total_seconds
        } else {
            0.0
        };
        let rect = pill_rect(x, y, cfg.buff_width_px, &cfg, scale);
        super::layout::note("rested", rect);
        draw_pill(
            painter,
            rect,
            &cfg,
            scale,
            "Rested",
            &clock_text(info.buff_seconds),
            parse_hex_color(&cfg.buff_color),
            frac,
        );
    }
}

fn pill_rect(x: f32, y: f32, width_px: f32, cfg: &ComfortHudConfig, scale: f32) -> Rect {
    Rect::from_min_size(
        pos2(x, y),
        vec2(width_px * scale, cfg.pill_height_px * scale),
    )
}

/// One pill: background, left label, right value and a thin progress bar at the bottom.
#[allow(clippy::too_many_arguments)] // one small drawing helper, all parts of one pill
fn draw_pill(
    painter: &egui::Painter,
    rect: Rect,
    cfg: &ComfortHudConfig,
    scale: f32,
    label: &str,
    value: &str,
    color: Color32,
    frac: f32,
) {
    painter.rect_filled(rect, cfg.corner_px * scale, parse_hex_color(&cfg.background));
    let font = FontId::proportional(cfg.font_px * scale);
    let pad = cfg.bar_inset_px * scale;
    let text_y = rect.center().y - cfg.bar_height_px * scale * 0.5;
    draw_outline_text(
        painter,
        pos2(rect.min.x + pad, text_y),
        Align2::LEFT_CENTER,
        label,
        font.clone(),
        color,
    );
    draw_outline_text(
        painter,
        pos2(rect.max.x - pad, text_y),
        Align2::RIGHT_CENTER,
        value,
        font,
        Color32::from_rgb(235, 240, 232),
    );
    draw_progress(painter, rect, cfg, scale, color, frac);
}

fn draw_progress(
    painter: &egui::Painter,
    rect: Rect,
    cfg: &ComfortHudConfig,
    scale: f32,
    color: Color32,
    frac: f32,
) {
    let frac = frac.clamp(0.0, 1.0);
    if frac <= 0.0 {
        return;
    }
    let pad = cfg.bar_inset_px * scale;
    let bar = Rect::from_min_size(
        pos2(rect.min.x + pad, rect.max.y - cfg.bar_height_px * scale - 2.0 * scale),
        vec2((rect.width() - pad * 2.0) * frac, cfg.bar_height_px * scale),
    );
    painter.rect_filled(bar, cfg.bar_height_px * scale * 0.5, color);
}

/// "4:32" for a time left in seconds.
fn clock_text(seconds: f32) -> String {
    let total = seconds.max(0.0).ceil() as u32;
    format!("{}:{:02}", total / 60, total % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_text_reads_minutes_and_seconds() {
        assert_eq!(clock_text(0.0), "0:00");
        assert_eq!(clock_text(59.4), "1:00");
        assert_eq!(clock_text(272.0), "4:32");
        assert_eq!(clock_text(-3.0), "0:00");
    }

    #[test]
    fn hud_config_defaults_are_sane() {
        let cfg = ComfortHudConfig::default();
        assert!(cfg.comfort_width_px > 0.0 && cfg.pill_height_px > 0.0);
        assert!(cfg.gap_px >= 0.0);
    }

    #[test]
    fn shipped_hud_layout_loads_from_data() {
        let cfg = ComfortHudConfig::load_default();
        assert!(cfg.comfort_width_px > 0.0 && cfg.buff_width_px > 0.0);
        assert!(cfg.pill_height_px > 0.0);
    }
}
