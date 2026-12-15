//! Dedicated driving dashboard HUD (bottom-right card) shown while the player drives a 4x4.
//!
//! Bold digital speed, a framed gear badge (R/P/N/1-4), a 10-segment colour-coded RPM bar,
//! pulsing fuel and hull bars, three status pills ([L] LIGHTS / [SPC] BRAKE / [V] CAM), and
//! pulsing alert banners for overturned / wrecked / no-fuel states.

use engine::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Stroke};

use super::text::draw_outline_text;

mod helpers;
use helpers::{
    draw_alert_strip, draw_card_frame, draw_fuel_and_hull, draw_gear_badge, draw_rpm_bar,
    draw_speed_readout, draw_status_pills,
};
mod parts_panel;
pub use parts_panel::{PartRow, PartsPanelInfo, draw_parts_panel, part_colour};
mod bay_screen;
pub use bay_screen::{
    BayRow, VehicleBayAction, VehicleBayUiState, VehicleBayView, draw_vehicle_bay,
};

/// Live driving state for the dashboard.
#[derive(Debug, Clone, PartialEq)]
pub struct VehicleHudInfo {
    pub speed_kmh: f32,
    pub forward_speed: f32,
    pub rpm: f32,
    pub fuel_litres: f32,
    pub fuel_fraction: f32,
    pub health: f32,
    pub max_health: f32,
    pub lights_on: bool,
    pub handbrake: bool,
    pub is_wrecked: bool,
    pub is_empty: bool,
    pub is_flipped: bool,
    pub camera_label: &'static str,
}

/// The gear badge text: R/P/N/1-4.
pub fn gear_label(info: &VehicleHudInfo) -> &'static str {
    if info.is_wrecked || info.is_empty {
        return "N";
    }
    if info.forward_speed < -0.35 {
        return "R";
    }
    if info.handbrake && info.speed_kmh < 1.5 {
        return "P";
    }
    if info.speed_kmh < 2.0 {
        "N"
    } else if info.speed_kmh < 22.0 {
        "1"
    } else if info.speed_kmh < 46.0 {
        "2"
    } else if info.speed_kmh < 70.0 {
        "3"
    } else {
        "4"
    }
}

fn gear_colour(gear: &str) -> Color32 {
    match gear {
        "R" => Color32::from_rgb(240, 178, 60),
        "P" => Color32::from_rgb(214, 58, 52),
        "N" => Color32::from_rgb(150, 154, 158),
        _ => Color32::WHITE,
    }
}

/// A subtle pulse in 0.0..1.0 for pulsing alert elements.
fn pulse(time: f64) -> f32 {
    ((time * 3.2).sin() * 0.5 + 0.5) as f32
}

/// Draws the driving dashboard card at the bottom-right, above the key help bar.
pub fn draw_vehicle_hud(
    painter: &egui::Painter,
    screen: &Rect,
    time: f64,
    info: &VehicleHudInfo,
    scale: f32,
) {
    let card_w = 248.0 * scale;
    let card_h = 126.0 * scale;
    let min = pos2(screen.max.x - 264.0 * scale, screen.max.y - 164.0 * scale);
    let card = Rect::from_min_size(min, vec2(card_w, card_h));
    super::layout::note("vehicle", card);

    draw_card_frame(painter, card, scale);

    let pad = 12.0 * scale;

    // Top row: bold speed + KM/H on the left, gear badge on the right
    draw_speed_readout(painter, card, pad, info, scale);
    draw_gear_badge(painter, card, pad, info, scale);

    let bar_y = card.min.y + pad + 42.0 * scale;
    draw_rpm_bar(painter, card, pad, card_w, bar_y, info, scale);
    draw_fuel_and_hull(painter, card, pad, bar_y, info, time, scale);
    draw_status_pills(painter, card, pad, info, scale);
    draw_alert_strip(painter, card, info, time, scale);
}


pub(super) fn draw_progress_bar(
    painter: &egui::Painter,
    track: Rect,
    frac: f32,
    colour: Color32,
) {
    painter.rect_filled(track, 2.0, Color32::from_rgba_unmultiplied(52, 55, 58, 255));
    let frac = frac.clamp(0.0, 1.0);
    if frac > 0.0 {
        let fill = Rect::from_min_size(track.min, vec2(track.width() * frac, track.height()));
        painter.rect_filled(fill, 2.0, colour);
    }
}

fn draw_status_pill(
    painter: &egui::Painter,
    x: f32,
    y: f32,
    text: &str,
    on: bool,
    accent: Color32,
    scale: f32,
) -> f32 {
    let font = FontId::proportional(9.5 * scale);
    let text_w = painter.layout_no_wrap(text.to_string(), font.clone(), Color32::WHITE).size().x;
    let w = text_w + 12.0 * scale;
    let h = 18.0 * scale;
    let rect = Rect::from_min_size(pos2(x, y), vec2(w, h));
    let bg = if on {
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 60)
    } else {
        Color32::from_rgba_unmultiplied(50, 53, 56, 180)
    };
    painter.rect_filled(rect, 3.0 * scale, bg);
    let border = if on { accent } else { Color32::from_rgba_unmultiplied(90, 94, 98, 255) };
    painter.rect_stroke(rect, 3.0 * scale, Stroke::new(1.0, border), egui::StrokeKind::Inside);
    draw_outline_text(
        painter,
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        font,
        if on { Color32::WHITE } else { Color32::from_rgba_unmultiplied(170, 174, 178, 255) },
    );
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> VehicleHudInfo {
        VehicleHudInfo {
            speed_kmh: 0.0,
            forward_speed: 0.0,
            rpm: 0.0,
            fuel_litres: 40.0,
            fuel_fraction: 1.0,
            health: 300.0,
            max_health: 300.0,
            lights_on: false,
            handbrake: false,
            is_wrecked: false,
            is_empty: false,
            is_flipped: false,
            camera_label: "CHASE",
        }
    }

    #[test]
    fn gear_label_covers_every_state() {
        let mut info = base();
        assert_eq!(gear_label(&info), "N", "stopped, no handbrake -> N");

        info.forward_speed = -1.0;
        assert_eq!(gear_label(&info), "R", "rolling backward -> R");

        info.forward_speed = 0.0;
        info.handbrake = true;
        info.speed_kmh = 0.4;
        assert_eq!(gear_label(&info), "P", "handbrake while stopped -> P");

        info.handbrake = false;
        info.speed_kmh = 10.0;
        assert_eq!(gear_label(&info), "1");
        info.speed_kmh = 30.0;
        assert_eq!(gear_label(&info), "2");
        info.speed_kmh = 55.0;
        assert_eq!(gear_label(&info), "3");
        info.speed_kmh = 80.0;
        assert_eq!(gear_label(&info), "4");

        info.is_wrecked = true;
        assert_eq!(gear_label(&info), "N", "wrecked -> N");
        info.is_wrecked = false;
        info.is_empty = true;
        assert_eq!(gear_label(&info), "N", "out of fuel -> N");
    }
}
