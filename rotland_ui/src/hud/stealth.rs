//! Stealth HUD (V10 C1): an eye icon with the player's visibility value, and short expanding
//! ground rings while the player makes noise.
//!
//! All layout numbers and colours come from the `hud` object in `data/stealth.json`.

use engine::egui::{self, pos2, Align2, Color32, FontId, Pos2, Rect, Shape, Stroke};
use serde::Deserialize;

use super::config::parse_hex_color;
use super::text::draw_outline_text;

/// Live stealth snapshot passed from gameplay into the HUD.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StealthHudInfo {
    /// 0..1: how visible the player is (1 = a zombie notices at full range).
    pub visibility: f32,
    /// Footstep noise radius in metres; 0 draws no ring.
    pub noise_radius_m: f32,
}

impl StealthHudInfo {
    pub fn new(visibility: f32, noise_radius_m: f32) -> Self {
        Self {
            visibility: visibility.clamp(0.0, 1.0),
            noise_radius_m: noise_radius_m.max(0.0),
        }
    }
}

/// HUD layout and colours from `data/stealth.json` (`hud` object).
#[derive(Debug, Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct StealthHudConfig {
    eye_right_px: f32,
    eye_top_px: f32,
    eye_half_width_px: f32,
    eye_half_height_px: f32,
    pupil_radius_px: f32,
    value_gap_px: f32,
    value_font_px: f32,
    hidden_color: String,
    seen_color: String,
    ring_center_bottom_px: f32,
    ring_pixels_per_metre: f32,
    ring_squash: f32,
    ring_period_seconds: f32,
    ring_alpha: f32,
    ring_thickness_px: f32,
    ring_color: String,
    ring_min_radius_m: f32,
    ring_count: u32,
}

impl Default for StealthHudConfig {
    fn default() -> Self {
        Self {
            eye_right_px: 16.0,
            eye_top_px: 46.0,
            eye_half_width_px: 13.0,
            eye_half_height_px: 7.0,
            pupil_radius_px: 3.5,
            value_gap_px: 8.0,
            value_font_px: 15.0,
            hidden_color: "#7fe07f".to_string(),
            seen_color: "#ff5a4a".to_string(),
            ring_center_bottom_px: 90.0,
            ring_pixels_per_metre: 9.0,
            ring_squash: 0.22,
            ring_period_seconds: 1.1,
            ring_alpha: 0.55,
            ring_thickness_px: 2.0,
            ring_color: "#ffd23d".to_string(),
            ring_min_radius_m: 1.0,
            ring_count: 2,
        }
    }
}

impl StealthHudConfig {
    /// Reads the `hud` object from `data/stealth.json`; defaults when it is missing or broken.
    fn load_default() -> Self {
        let path = paths::repo_path("data/stealth.json");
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

/// Draws the eye with the visibility value and the noise rings.
pub fn draw_stealth(
    painter: &egui::Painter,
    screen: &Rect,
    info: Option<&StealthHudInfo>,
    time: f64,
    scale: f32,
) {
    let Some(info) = info else { return };
    let cfg = StealthHudConfig::load_default();
    draw_eye(painter, screen, info, &cfg, scale);
    draw_noise_rings(painter, screen, info, time, &cfg, scale);
}

/// The eye icon under the clock, green when hidden and red when easy to see, with a percent.
fn draw_eye(
    painter: &egui::Painter,
    screen: &Rect,
    info: &StealthHudInfo,
    cfg: &StealthHudConfig,
    scale: f32,
) {
    let half_w = cfg.eye_half_width_px * scale;
    let half_h = cfg.eye_half_height_px * scale;
    let center = pos2(
        screen.max.x - cfg.eye_right_px * scale - half_w,
        screen.min.y + cfg.eye_top_px * scale,
    );
    let color = lerp_color(
        parse_hex_color(&cfg.hidden_color),
        parse_hex_color(&cfg.seen_color),
        info.visibility,
    );
    let stroke = Stroke::new((1.6 * scale).max(1.0), color);
    painter.add(Shape::line(eyelid_points(center, half_w, half_h, true), stroke));
    painter.add(Shape::line(eyelid_points(center, half_w, half_h, false), stroke));
    painter.circle_filled(center, cfg.pupil_radius_px * scale, color);

    draw_outline_text(
        painter,
        pos2(center.x - half_w - cfg.value_gap_px * scale, center.y),
        Align2::RIGHT_CENTER,
        &format!("{:.0}%", info.visibility * 100.0),
        FontId::proportional(cfg.value_font_px * scale),
        color,
    );
}

/// Points of one eyelid arc: the upper arc when `upper`, else the lower one, left to right.
fn eyelid_points(center: Pos2, half_w: f32, half_h: f32, upper: bool) -> Vec<Pos2> {
    const SEGMENTS: usize = 16;
    let sign = if upper { -1.0 } else { 1.0 };
    (0..=SEGMENTS)
        .map(|i| {
            let t = i as f32 / SEGMENTS as f32 * 2.0 - 1.0;
            let y = (1.0 - t * t).max(0.0).sqrt() * half_h * sign;
            pos2(center.x + t * half_w, center.y + y)
        })
        .collect()
}

/// Short ground rings expanding from the player while the footsteps are loud.
fn draw_noise_rings(
    painter: &egui::Painter,
    screen: &Rect,
    info: &StealthHudInfo,
    time: f64,
    cfg: &StealthHudConfig,
    scale: f32,
) {
    if info.noise_radius_m <= 0.0 || cfg.ring_period_seconds <= 0.0 || cfg.ring_count == 0 {
        return;
    }
    let center = pos2(
        screen.center().x,
        screen.max.y - cfg.ring_center_bottom_px * scale,
    );
    let max_rx = info.noise_radius_m.max(cfg.ring_min_radius_m)
        * cfg.ring_pixels_per_metre
        * scale;
    let base = parse_hex_color(&cfg.ring_color);
    let phase_time = time as f32 / cfg.ring_period_seconds;
    for i in 0..cfg.ring_count {
        let phase = (phase_time + i as f32 / cfg.ring_count as f32).fract();
        let alpha = (1.0 - phase) * cfg.ring_alpha;
        if alpha <= 0.01 {
            continue;
        }
        let color = Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), (alpha * 255.0) as u8);
        let stroke = Stroke::new((cfg.ring_thickness_px * scale).max(1.0), color);
        let rx = max_rx * phase;
        let ry = rx * cfg.ring_squash;
        painter.add(Shape::closed_line(ring_points(center, rx, ry), stroke));
    }
}

/// Points of an ellipse on the ground plane (flattened by the perspective).
fn ring_points(center: Pos2, rx: f32, ry: f32) -> Vec<Pos2> {
    const SEGMENTS: usize = 48;
    (0..SEGMENTS)
        .map(|i| {
            let a = i as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
            pos2(center.x + a.cos() * rx, center.y + a.sin() * ry)
        })
        .collect()
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgba_unmultiplied(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()), 255)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hud_info_clamps_its_values() {
        let info = StealthHudInfo::new(1.7, -3.0);
        assert_eq!(info.visibility, 1.0);
        assert_eq!(info.noise_radius_m, 0.0);
    }

    #[test]
    fn eyelid_points_stay_on_the_arc() {
        let center = pos2(10.0, 20.0);
        let pts = eyelid_points(center, 8.0, 4.0, true);
        assert_eq!(pts.first().unwrap().x, 2.0);
        assert_eq!(pts.last().unwrap().x, 18.0);
        assert!(pts.iter().all(|p| p.y <= center.y + 0.001), "upper lid is above the centre");
    }

    #[test]
    fn ring_points_are_an_ellipse() {
        let pts = ring_points(pos2(0.0, 0.0), 10.0, 5.0);
        for p in pts {
            let d = (p.x / 10.0).powi(2) + (p.y / 5.0).powi(2);
            assert!((d - 1.0).abs() < 1e-3, "point {p:?} off the ellipse");
        }
    }
}
