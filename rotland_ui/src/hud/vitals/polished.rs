//! Polished health and stamina bars with rounded ends, damage trails and low pulse.

use engine::egui::{self, Align2, Color32, FontId, Rect, pos2, vec2};

use super::super::config::HudConfig;
use super::super::text::draw_outline_text;
use super::VitalsTrailState;

/// Draws polished player health and stamina bars with rounded ends, darker back, recent damage trail, and low pulse.
#[allow(clippy::too_many_arguments)]
pub fn draw_vital_bars_polished(
    painter: &egui::Painter,
    screen: &Rect,
    health: f32,
    max_health: f32,
    stamina: f32,
    max_stamina: f32,
    trail: Option<&VitalsTrailState>,
    time: f64,
    scale: f32,
    config: &HudConfig,
) {
    let cfg = &config.bars;
    let bar_bg = cfg.bg_color32();
    let trail_col = cfg.trail_color32();
    let health_base = cfg.health_color32();
    let stamina_base = cfg.stamina_color32();

    let hp_frac = (health / max_health.max(1.0)).clamp(0.0, 1.0);
    let stam_frac = (stamina / max_stamina.max(1.0)).clamp(0.0, 1.0);

    // Pulse when low
    let hp_low = hp_frac <= cfg.low_health_threshold;
    let stam_low = stam_frac <= cfg.low_stamina_threshold;
    let pulse = game::hud_math::bar_pulse_factor(time, cfg.pulse_speed);

    let health_fill = health_fill_color(health_base, hp_low, pulse);
    let stamina_fill = stamina_fill_color(stamina_base, stam_low, pulse);

    let corner_r = cfg.corner_radius_px * scale;

    draw_health_bar(
        painter, screen, health, max_health, hp_frac, health_fill, trail, corner_r, bar_bg,
        trail_col, scale,
    );
    draw_stamina_bar(
        painter, screen, stam_frac, stamina_fill, trail, max_stamina, corner_r, bar_bg, trail_col,
        scale,
    );
}

fn health_fill_color(base: Color32, low: bool, pulse: f32) -> Color32 {
    if low {
        let factor = 0.65 + 0.35 * pulse;
        Color32::from_rgb(
            (base.r() as f32 * factor) as u8,
            (base.g() as f32 * pulse) as u8,
            (base.b() as f32 * pulse) as u8,
        )
    } else {
        base
    }
}

fn stamina_fill_color(base: Color32, low: bool, pulse: f32) -> Color32 {
    if low {
        let factor = 0.65 + 0.35 * pulse;
        Color32::from_rgb(
            (base.r() as f32 * pulse) as u8,
            (base.g() as f32 * factor) as u8,
            (base.b() as f32 * pulse) as u8,
        )
    } else {
        base
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_health_bar(
    painter: &egui::Painter,
    screen: &Rect,
    health: f32,
    max_health: f32,
    hp_frac: f32,
    health_fill: Color32,
    trail: Option<&VitalsTrailState>,
    corner_r: f32,
    bar_bg: Color32,
    trail_col: Color32,
    scale: f32,
) {
    // Health bar: width 260, height 26 (taller so the value text fits inside)
    let hp_rect = Rect::from_min_size(
        pos2(screen.min.x + 16.0 * scale, screen.max.y - 42.0 * scale),
        vec2(260.0 * scale, 26.0 * scale),
    );
    super::super::layout::note("health", hp_rect);
    // Darker back with rounded ends
    painter.rect_filled(hp_rect, corner_r, bar_bg);

    // Smooth recent damage trail (white part that shrinks after hit)
    if let Some(tr) = trail {
        let tr_frac = (tr.health_trail / max_health.max(1.0)).clamp(0.0, 1.0);
        if tr_frac > hp_frac {
            let trail_rect = Rect::from_min_size(
                hp_rect.min,
                vec2(hp_rect.width() * tr_frac, hp_rect.height()),
            );
            painter.rect_filled(trail_rect, corner_r, trail_col);
        }
    }

    // Health fill
    if hp_frac > 0.0 {
        let fill_rect = Rect::from_min_size(
            hp_rect.min,
            vec2(hp_rect.width() * hp_frac, hp_rect.height()),
        );
        painter.rect_filled(fill_rect, corner_r, health_fill);
    }
    let hp_label = format!("{} / {}", health.ceil() as i32, max_health.ceil() as i32);
    draw_outline_text(
        painter,
        hp_rect.center(),
        Align2::CENTER_CENTER,
        &hp_label,
        FontId::proportional(15.0 * scale),
        Color32::WHITE,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_stamina_bar(
    painter: &egui::Painter,
    screen: &Rect,
    stam_frac: f32,
    stamina_fill: Color32,
    trail: Option<&VitalsTrailState>,
    max_stamina: f32,
    corner_r: f32,
    bar_bg: Color32,
    trail_col: Color32,
    scale: f32,
) {
    // Stamina bar: width 260, height 8
    let stam_rect = Rect::from_min_size(
        pos2(screen.min.x + 16.0 * scale, screen.max.y - 13.0 * scale),
        vec2(260.0 * scale, 8.0 * scale),
    );
    super::super::layout::note("stamina", stam_rect);
    let stam_corner_r = (corner_r * 0.5).max(2.0 * scale);
    painter.rect_filled(stam_rect, stam_corner_r, bar_bg);

    // Stamina trail
    if let Some(tr) = trail {
        let tr_frac = (tr.stamina_trail / max_stamina.max(1.0)).clamp(0.0, 1.0);
        if tr_frac > stam_frac {
            let trail_rect = Rect::from_min_size(
                stam_rect.min,
                vec2(stam_rect.width() * tr_frac, stam_rect.height()),
            );
            painter.rect_filled(trail_rect, stam_corner_r, trail_col);
        }
    }

    // Stamina fill
    if stam_frac > 0.0 {
        let fill_rect = Rect::from_min_size(
            stam_rect.min,
            vec2(stam_rect.width() * stam_frac, stam_rect.height()),
        );
        painter.rect_filled(fill_rect, stam_corner_r, stamina_fill);
    }
}
