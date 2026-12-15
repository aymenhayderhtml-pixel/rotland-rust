//! Motor boat readout (R50-06b2): fuel and hull bars while the player sits in the motor boat, drawn
//! in the car dashboard's style (`vehicle::draw_progress_bar`). Rowing boats show nothing.
//! The out-of-fuel and broken-engine notices each show once per event, not every frame.

use engine::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Stroke};

use super::text::draw_outline_text;
use super::vehicle::draw_progress_bar;

/// Live motor boat state for the readout.
#[derive(Debug, Clone, PartialEq)]
pub struct MotorHudInfo {
    pub fuel_litres: f32,
    /// Tank fill, `0.0..=1.0`.
    pub fuel_fraction: f32,
    pub health: f32,
    pub max_health: f32,
    /// The engine is broken (health 0 on a repaired boat): paddling only.
    pub broken: bool,
}

impl MotorHudInfo {
    /// No fuel left: the engine cannot run (paddling only).
    pub fn no_fuel(&self) -> bool {
        self.fuel_litres <= 0.0
    }
}

/// Key names for the notices, read from the player's key settings (movement, interact) and the
/// fixed refuel and repair keys (F and T).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorKeyNames {
    pub forward: String,
    pub back: String,
    pub left: String,
    pub right: String,
    pub interact: String,
    pub refuel: String,
    pub repair: String,
}

/// Which notices are already on screen for the current event (kept by the HUD manager).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MotorNoticeFlags {
    pub no_fuel_shown: bool,
    pub broken_shown: bool,
}

/// A notice to show now: its text (the caller shows it as a warning).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotorNotice {
    pub text: String,
}

/// The fuel bar's text: "12.0 L" or "0.0 L".
pub fn fuel_label(info: &MotorHudInfo) -> String {
    format!("{:.1} L", info.fuel_litres.max(0.0))
}

/// The hull bar's text: "60/100" (rounded up, as the car shows it).
pub fn hull_label(info: &MotorHudInfo) -> String {
    format!("{:.0}/{:.0}", info.health.ceil().max(0.0), info.max_health.ceil())
}

/// The alert above the readout, when the engine cannot run. None while it runs.
pub fn alert_text(info: &MotorHudInfo) -> Option<&'static str> {
    if info.broken {
        Some("ENGINE BROKEN \u{2014} PADDLE ONLY")
    } else if info.no_fuel() {
        Some("NO FUEL \u{2014} PADDLE ONLY")
    } else {
        None
    }
}

/// The notices for this frame. Each one is returned once, on the frame its event starts; its flag
/// is cleared when the cause is gone (fuel poured in, boat repaired), so a new event shows again.
pub fn motor_notices(
    info: &MotorHudInfo,
    flags: &mut MotorNoticeFlags,
    keys: &MotorKeyNames,
) -> Vec<MotorNotice> {
    let mut out = Vec::new();
    if info.no_fuel() {
        if !flags.no_fuel_shown {
            flags.no_fuel_shown = true;
            out.push(MotorNotice {
                text: format!(
                    "Motor boat out of fuel. You can still paddle ([{}/{}/{}/{}]). Stand beside it and press [{}] to pour in a fuel can.",
                    keys.forward, keys.left, keys.back, keys.right, keys.refuel
                ),
            });
        }
    } else {
        flags.no_fuel_shown = false;
    }
    if info.broken {
        if !flags.broken_shown {
            flags.broken_shown = true;
            out.push(MotorNotice {
                text: format!(
                    "Motor boat engine broken. You can still paddle ([{}/{}/{}/{}]). Stand beside it and press [{}] to repair it.",
                    keys.forward, keys.left, keys.back, keys.right, keys.repair
                ),
            });
        }
    } else {
        flags.broken_shown = false;
    }
    out
}

/// Draws the motor boat readout at the bottom-right, where the car dashboard sits.
pub fn draw_motor_hud(
    painter: &egui::Painter,
    screen: &Rect,
    time: f64,
    info: &MotorHudInfo,
    scale: f32,
) {
    let card_w = 248.0 * scale;
    let card_h = 92.0 * scale;
    // Above the key help line (its text sits 88-106 px up from the bottom edge)
    let min = pos2(screen.max.x - 264.0 * scale, screen.max.y - 208.0 * scale);
    let card = Rect::from_min_size(min, vec2(card_w, card_h));
    super::layout::note("motor", card);
    draw_motor_card(painter, card, scale);
    let pad = 12.0 * scale;
    let bar_x = card.min.x + pad;
    let bar_w = card_w - pad * 2.0;
    let layout = MotorLayout {
        card,
        bar_x,
        bar_w,
        pad,
        scale,
    };
    let label_font = FontId::proportional(10.0 * scale);
    let label_colour = Color32::from_rgba_unmultiplied(205, 208, 212, 255);

    draw_outline_text(
        painter,
        pos2(bar_x, card.min.y + pad),
        Align2::LEFT_TOP,
        "MOTOR BOAT",
        FontId::proportional(12.0 * scale),
        Color32::WHITE,
    );

    draw_motor_bars(painter, &layout, time, info, &label_font, label_colour);
    draw_motor_alert(painter, card, time, info, scale);
}

/// The card geometry shared by the readout pieces.
struct MotorLayout {
    card: Rect,
    bar_x: f32,
    bar_w: f32,
    pad: f32,
    scale: f32,
}

/// The readout card's filled, rounded background.
fn draw_motor_card(painter: &egui::Painter, card: Rect, scale: f32) {
    painter.rect_filled(card, 6.0 * scale, Color32::from_rgba_unmultiplied(20, 22, 24, 215));
    painter.rect_stroke(
        card,
        6.0 * scale,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 40)),
        egui::StrokeKind::Inside,
    );
}

/// The fuel and hull bars with their values and names, drawn in the card.
/// The fuel and hull bars with their values and names, drawn in the card.
fn draw_motor_bars(
    painter: &egui::Painter,
    layout: &MotorLayout,
    time: f64,
    info: &MotorHudInfo,
    label_font: &FontId,
    label_colour: Color32,
) {
    // Fuel bar: amber, pulsing red when nearly empty (the car's rule)
    let fuel_y = layout.card.min.y + layout.pad + 30.0 * layout.scale;
    let bar_h = 7.0 * layout.scale;
    let fuel_colour = if info.fuel_fraction < 0.15 {
        let a = (150.0 + pulse(time) * 105.0) as u8;
        Color32::from_rgba_unmultiplied(230, 70, 50, a)
    } else {
        Color32::from_rgb(224, 176, 58)
    };
    draw_progress_bar(
        painter,
        Rect::from_min_size(pos2(layout.bar_x, fuel_y), vec2(layout.bar_w, bar_h)),
        info.fuel_fraction,
        fuel_colour,
    );
    draw_outline_text(
        painter,
        pos2(layout.bar_x + layout.bar_w, fuel_y - 2.0 * layout.scale),
        Align2::RIGHT_BOTTOM,
        &fuel_label(info),
        label_font.clone(),
        label_colour,
    );

    // Hull bar: green, amber, then red when broken
    let hull_y = fuel_y + 28.0 * layout.scale;
    let hull_frac = (info.health / info.max_health.max(1.0)).clamp(0.0, 1.0);
    let hull_colour = if info.broken || hull_frac < 0.28 {
        let a = (150.0 + pulse(time) * 105.0) as u8;
        Color32::from_rgba_unmultiplied(224, 60, 48, a)
    } else if hull_frac < 0.55 {
        Color32::from_rgb(240, 186, 52)
    } else {
        Color32::from_rgb(70, 200, 84)
    };
    draw_progress_bar(
        painter,
        Rect::from_min_size(pos2(layout.bar_x, hull_y), vec2(layout.bar_w, bar_h)),
        hull_frac,
        hull_colour,
    );
    draw_outline_text(
        painter,
        pos2(layout.bar_x + layout.bar_w, hull_y - 2.0 * layout.scale),
        Align2::RIGHT_BOTTOM,
        &hull_label(info),
        label_font.clone(),
        label_colour,
    );
    draw_outline_text(
        painter,
        pos2(layout.bar_x, fuel_y - 2.0 * layout.scale),
        Align2::LEFT_BOTTOM,
        "FUEL",
        label_font.clone(),
        label_colour,
    );
    draw_outline_text(
        painter,
        pos2(layout.bar_x, hull_y - 2.0 * layout.scale),
        Align2::LEFT_BOTTOM,
        "HULL",
        label_font.clone(),
        label_colour,
    );
}

/// The warning above the card when the engine cannot run.
fn draw_motor_alert(
    painter: &egui::Painter,
    card: Rect,
    time: f64,
    info: &MotorHudInfo,
    scale: f32,
) {
    if let Some(text) = alert_text(info) {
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

/// A subtle pulse in 0.0..1.0 for the alert elements (the car's rule).
fn pulse(time: f64) -> f32 {
    ((time * 3.2).sin() * 0.5 + 0.5) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys() -> MotorKeyNames {
        MotorKeyNames {
            forward: "W".into(),
            back: "S".into(),
            left: "A".into(),
            right: "D".into(),
            interact: "E".into(),
            refuel: "F".into(),
            repair: "T".into(),
        }
    }

    fn info(litres: f32, health: f32, broken: bool) -> MotorHudInfo {
        MotorHudInfo {
            fuel_litres: litres,
            fuel_fraction: litres / 20.0,
            health,
            max_health: 100.0,
            broken,
        }
    }

    #[test]
    fn motor_ride_hud_labels_show_litres_and_hull() {
        assert_eq!(fuel_label(&info(12.0, 100.0, false)), "12.0 L");
        assert_eq!(fuel_label(&info(0.0, 100.0, false)), "0.0 L");
        assert_eq!(hull_label(&info(20.0, 59.2, false)), "60/100");
        assert_eq!(hull_label(&info(20.0, 0.0, true)), "0/100");
    }

    #[test]
    fn motor_ride_hud_alert_names_the_problem() {
        assert_eq!(alert_text(&info(20.0, 100.0, false)), None);
        assert_eq!(alert_text(&info(0.0, 100.0, false)), Some("NO FUEL \u{2014} PADDLE ONLY"));
        assert_eq!(alert_text(&info(20.0, 0.0, true)), Some("ENGINE BROKEN \u{2014} PADDLE ONLY"));
    }

    #[test]
    fn motor_ride_hud_out_of_fuel_notice_shows_once_per_event() {
        let mut flags = MotorNoticeFlags::default();
        let empty = info(0.0, 100.0, false);
        let first = motor_notices(&empty, &mut flags, &keys());
        assert_eq!(first.len(), 1);
        assert!(first[0].text.contains("paddle"), "{}", first[0].text);
        assert!(first[0].text.contains("[F]"), "{}", first[0].text);
        assert!(motor_notices(&empty, &mut flags, &keys()).is_empty(), "not every frame");
        // Fuel poured in: the event ends, and a new empty tank shows the notice again
        assert!(motor_notices(&info(5.0, 100.0, false), &mut flags, &keys()).is_empty());
        assert_eq!(motor_notices(&empty, &mut flags, &keys()).len(), 1);
    }

    #[test]
    fn motor_ride_hud_broken_notice_names_the_repair_key() {
        let mut flags = MotorNoticeFlags::default();
        let broken = info(10.0, 0.0, true);
        let first = motor_notices(&broken, &mut flags, &keys());
        assert_eq!(first.len(), 1);
        assert!(first[0].text.contains("[T]"), "{}", first[0].text);
        assert!(first[0].text.contains("[W/A/S/D]"), "{}", first[0].text);
        assert!(motor_notices(&broken, &mut flags, &keys()).is_empty());
    }

    #[test]
    fn motor_ride_hud_each_notice_is_separate() {
        let mut flags = MotorNoticeFlags::default();
        let both = info(0.0, 0.0, true);
        assert_eq!(motor_notices(&both, &mut flags, &keys()).len(), 2);
        assert!(motor_notices(&both, &mut flags, &keys()).is_empty());
    }
}
