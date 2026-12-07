//! Helpers for the driving dashboard HUD, split out of `vehicle.rs`.

use engine::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Stroke};

use super::super::text::draw_outline_text;
use super::{draw_progress_bar, draw_status_pill, gear_colour, gear_label, pulse, VehicleHudInfo};

/// The dashboard card background and its border.
pub(super) fn draw_card_frame(painter: &egui::Painter, card: Rect, scale: f32) {
    painter.rect_filled(card, 6.0 * scale, Color32::from_rgba_unmultiplied(20, 22, 24, 215));
    painter.rect_stroke(
        card,
        6.0 * scale,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 40)),
        egui::StrokeKind::Inside,
    );
}

/// Bold speed number with the KM/H unit beside it.
pub(super) fn draw_speed_readout(
    painter: &egui::Painter,
    card: Rect,
    pad: f32,
    info: &VehicleHudInfo,
    scale: f32,
) {
    let speed = (info.speed_kmh.abs().round() as i32).to_string();
    draw_outline_text(
        painter,
        pos2(card.min.x + pad, card.min.y + pad),
        Align2::LEFT_TOP,
        &speed,
        FontId::proportional(28.0 * scale),
        Color32::WHITE,
    );
    let speed_w = painter
        .layout_no_wrap(
            speed.clone(),
            FontId::proportional(28.0 * scale),
            Color32::WHITE,
        )
        .size()
        .x;
    draw_outline_text(
        painter,
        pos2(card.min.x + pad + speed_w + 4.0 * scale, card.min.y + pad + 13.0 * scale),
        Align2::LEFT_TOP,
        "KM/H",
        FontId::proportional(11.0 * scale),
        Color32::from_rgba_unmultiplied(190, 194, 198, 255),
    );
}

/// The framed gear badge (R/P/N/1-4).
pub(super) fn draw_gear_badge(
    painter: &egui::Painter,
    card: Rect,
    pad: f32,
    info: &VehicleHudInfo,
    scale: f32,
) {
    let gear = gear_label(info);
    let badge_w = 40.0 * scale;
    let badge_h = 34.0 * scale;
    let badge = Rect::from_min_size(
        pos2(card.max.x - pad - badge_w, card.min.y + pad),
        vec2(badge_w, badge_h),
    );
    painter.rect_filled(badge, 4.0 * scale, Color32::from_rgba_unmultiplied(38, 41, 44, 255));
    painter.rect_stroke(
        badge,
        4.0 * scale,
        Stroke::new(1.5, gear_colour(gear)),
        egui::StrokeKind::Inside,
    );
    draw_outline_text(
        painter,
        badge.center(),
        Align2::CENTER_CENTER,
        gear,
        FontId::proportional(22.0 * scale),
        gear_colour(gear),
    );
}

/// The 10-segment colour-coded RPM bar.
pub(super) fn draw_rpm_bar(
    painter: &egui::Painter,
    card: Rect,
    pad: f32,
    card_w: f32,
    bar_y: f32,
    info: &VehicleHudInfo,
    scale: f32,
) {
    let bar_x = card.min.x + pad;
    let bar_w = card_w - pad * 2.0;
    let seg_gap = 2.0 * scale;
    let seg_w = (bar_w - seg_gap * 9.0) / 10.0;
    let seg_h = 8.0 * scale;
    let lit = (info.rpm.clamp(0.0, 1.0) * 10.0).ceil() as i32;
    for i in 0..10 {
        let colour_on = match i {
            0..=5 => Color32::from_rgb(70, 200, 84),
            6..=7 => Color32::from_rgb(240, 186, 52),
            _ => Color32::from_rgb(224, 60, 48),
        };
        let seg = Rect::from_min_size(
            pos2(bar_x + i as f32 * (seg_w + seg_gap), bar_y),
            vec2(seg_w, seg_h),
        );
        let colour = if i < lit {
            colour_on
        } else {
            Color32::from_rgba_unmultiplied(60, 63, 66, 255)
        };
        painter.rect_filled(seg, 1.5 * scale, colour);
    }
}

/// Fuel and hull bars with their litre and health readouts.
pub(super) fn draw_fuel_and_hull(
    painter: &egui::Painter,
    card: Rect,
    pad: f32,
    bar_y: f32,
    info: &VehicleHudInfo,
    time: f64,
    scale: f32,
) {
    let bar_x = card.min.x + pad;
    let bar_w = card.width() - pad * 2.0;
    let bar_h = 7.0 * scale;

    // Fuel bar + litres
    let fuel_y = bar_y + 16.0 * scale;
    let fuel_low = info.fuel_fraction < 0.15 || info.is_empty;
    let fuel_colour = if fuel_low {
        let a = (150.0 + pulse(time) * 105.0) as u8;
        Color32::from_rgba_unmultiplied(230, 70, 50, a)
    } else {
        Color32::from_rgb(224, 176, 58)
    };
    draw_progress_bar(
        painter,
        Rect::from_min_size(pos2(bar_x, fuel_y), vec2(bar_w, bar_h)),
        info.fuel_fraction,
        fuel_colour,
    );
    draw_outline_text(
        painter,
        pos2(bar_x + bar_w, fuel_y - 9.0 * scale),
        Align2::RIGHT_BOTTOM,
        &format!("{:.1} L", info.fuel_litres),
        FontId::proportional(10.0 * scale),
        Color32::from_rgba_unmultiplied(205, 208, 212, 255),
    );

    // Hull bar + health numbers
    let hull_y = fuel_y + 14.0 * scale;
    let hull_frac = (info.health / info.max_health.max(1.0)).clamp(0.0, 1.0);
    let hull_colour = if info.is_wrecked || hull_frac < 0.28 {
        let a = (150.0 + pulse(time) * 105.0) as u8;
        Color32::from_rgba_unmultiplied(224, 60, 48, a)
    } else if hull_frac < 0.55 {
        Color32::from_rgb(240, 186, 52)
    } else {
        Color32::from_rgb(70, 200, 84)
    };
    draw_progress_bar(
        painter,
        Rect::from_min_size(pos2(bar_x, hull_y), vec2(bar_w, bar_h)),
        hull_frac,
        hull_colour,
    );
    draw_outline_text(
        painter,
        pos2(bar_x + bar_w, hull_y - 9.0 * scale),
        Align2::RIGHT_BOTTOM,
        &format!("{:.0}/{:.0}", info.health.ceil(), info.max_health.ceil()),
        FontId::proportional(10.0 * scale),
        Color32::from_rgba_unmultiplied(205, 208, 212, 255),
    );
}

/// The three status pills ([L] LIGHTS / [SPC] BRAKE / [V] CAM).
pub(super) fn draw_status_pills(
    painter: &egui::Painter,
    card: Rect,
    pad: f32,
    info: &VehicleHudInfo,
    scale: f32,
) {
    let pill_y = card.max.y - pad - 18.0 * scale;
    let mut pill_x = card.min.x + pad;
    pill_x += draw_status_pill(
        painter,
        pill_x,
        pill_y,
        "[L] LIGHTS",
        info.lights_on,
        Color32::from_rgb(240, 214, 96),
        scale,
    );
    pill_x += 6.0 * scale;
    pill_x += draw_status_pill(
        painter,
        pill_x,
        pill_y,
        "[SPC] BRAKE",
        info.handbrake,
        Color32::from_rgb(206, 60, 60),
        scale,
    );
    pill_x += 6.0 * scale;
    let cam_label = format!("[V] {}", info.camera_label);
    draw_status_pill(
        painter,
        pill_x,
        pill_y,
        &cam_label,
        true,
        Color32::from_rgb(96, 150, 200),
        scale,
    );
}

/// Pulsing alert banner above the card (overturned / wrecked / no fuel).
pub(super) fn draw_alert_strip(
    painter: &egui::Painter,
    card: Rect,
    info: &VehicleHudInfo,
    time: f64,
    scale: f32,
) {
    let alert = if info.is_flipped {
        Some("[R] RIGHT OVERTURNED 4x4")
    } else if info.is_wrecked {
        Some("WRECKED \u{2014} [E] EXIT & [T] REPAIR")
    } else if info.is_empty {
        Some("NO FUEL \u{2014} [E] EXIT & [F] REFUEL")
    } else {
        None
    };
    if let Some(text) = alert {
        let a = (170.0 + pulse(time) * 85.0) as u8;
        draw_outline_text(
            painter,
            pos2(card.center().x, card.min.y - 10.0 * scale),
            Align2::CENTER_BOTTOM,
            text,
            FontId::proportional(12.0 * scale),
            Color32::from_rgba_unmultiplied(240, 90, 70, a),
        );
    }
}
