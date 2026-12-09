//! Active medical boosts (antibiotics heal-over-time, adrenaline sprint), night-vision battery
//! and meal buffs (V10 S3) HUD row.

use engine::egui::{self, Align2, Color32, FontId, Rect, Stroke, pos2, vec2};
use game::nutrition::MealBuff;

use super::config::HudConfig;
use super::text::draw_outline_text;

/// How many meal buff pills the HUD row can show (the default slot count in data/nutrition.json).
pub const MEAL_PILLS: usize = 3;

/// One meal buff pill (V10 S3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MealHud {
    pub buff: MealBuff,
    pub seconds: f32,
}

/// Live boosts, night-vision battery and meal buffs snapshot passed from gameplay into the HUD.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BoostsHudInfo {
    pub heal_seconds: f32,
    pub adrenaline_seconds: f32,
    pub nvg_on: bool,
    pub nvg_charge_frac: f32,
    /// Active meal buffs, oldest first (V10 S3).
    pub meals: [Option<MealHud>; MEAL_PILLS],
}

impl BoostsHudInfo {
    pub fn has_any(&self) -> bool {
        self.heal_seconds > 0.0
            || self.adrenaline_seconds > 0.0
            || self.nvg_on
            || self.meals.iter().any(Option::is_some)
    }
}

/// Draws active boost timers and night-vision battery bar beside the vitals stack.
pub fn draw_boosts(
    painter: &egui::Painter,
    screen: &Rect,
    boosts: Option<&BoostsHudInfo>,
    scale: f32,
    config: &HudConfig,
) {
    let Some(info) = boosts else { return };
    if !info.has_any() {
        return;
    }

    let bg = config.bars.bg_color32();
    let corner_r = 4.0 * scale; // new: DECISIONS 2026-11-27
    let pill_h = 20.0 * scale; // new: DECISIONS 2026-11-27
    let mut x = screen.min.x + 286.0 * scale; // new: DECISIONS 2026-11-27 (right of vitals bars)
    let y = screen.max.y - 38.0 * scale; // new: DECISIONS 2026-11-27 (aligned with Health bar)
    let gap = 6.0 * scale; // new: DECISIONS 2026-11-27
    let font = FontId::proportional(11.0 * scale); // new: DECISIONS 2026-11-27

    let style = PillStyle { y, pill_h, corner_r, bg, scale };
    if info.heal_seconds > 0.0 {
        let w = draw_heal_pill(painter, x, &style, &font, info);
        x += w + gap;
    }

    if info.adrenaline_seconds > 0.0 {
        let w = draw_adrenaline_pill(painter, x, &style, &font, info);
        x += w + gap;
    }

    if info.nvg_on {
        let w = draw_nvg_pill(painter, x, &style, &font, info);
        x += w + gap;
    }

    // V10 S3: one pill per active meal buff.
    for meal in info.meals.iter().flatten() {
        let w = draw_meal_pill(painter, x, &style, &font, meal);
        x += w + gap;
    }
}

/// Shared pill geometry and colours for the boost readouts.
struct PillStyle {
    y: f32,
    pill_h: f32,
    corner_r: f32,
    bg: Color32,
    scale: f32,
}

/// The green medical-cross pill with the heal time left. Returns its width.
fn draw_heal_pill(
    painter: &egui::Painter,
    x: f32,
    style: &PillStyle,
    font: &FontId,
    info: &BoostsHudInfo,
) -> f32 {
    let w = 52.0 * style.scale; // new: DECISIONS 2026-11-27
    let rect = Rect::from_min_size(pos2(x, style.y), vec2(w, style.pill_h));
    painter.rect_filled(rect, style.corner_r, style.bg);
    // Green medical cross icon
    let cx = x + 10.0 * style.scale; // new: DECISIONS 2026-11-27
    let cy = style.y + style.pill_h * 0.5;
    let arm = 4.0 * style.scale; // new: DECISIONS 2026-11-27
    let stroke = Stroke::new((2.0 * style.scale).max(1.5), Color32::from_rgb(95, 220, 120));
    painter.line_segment([pos2(cx - arm, cy), pos2(cx + arm, cy)], stroke);
    painter.line_segment([pos2(cx, cy - arm), pos2(cx, cy + arm)], stroke);
    draw_outline_text(
        painter,
        pos2(x + 20.0 * style.scale, cy),
        Align2::LEFT_CENTER,
        &format!("{:.0}s", info.heal_seconds.ceil()),
        font.clone(),
        Color32::from_rgb(225, 255, 225),
    );
    w
}

/// The yellow lightning-bolt pill with the sprint time left. Returns its width.
fn draw_adrenaline_pill(
    painter: &egui::Painter,
    x: f32,
    style: &PillStyle,
    font: &FontId,
    info: &BoostsHudInfo,
) -> f32 {
    let w = 52.0 * style.scale; // new: DECISIONS 2026-11-27
    let rect = Rect::from_min_size(pos2(x, style.y), vec2(w, style.pill_h));
    painter.rect_filled(rect, style.corner_r, style.bg);
    // Yellow sprint/lightning bolt icon
    let bx = x + 10.0 * style.scale; // new: DECISIONS 2026-11-27
    let by = style.y + style.pill_h * 0.5;
    let bolt = Stroke::new((2.0 * style.scale).max(1.5), Color32::from_rgb(255, 215, 70));
    painter.line_segment([pos2(bx + 2.0 * style.scale, by - 5.0 * style.scale), pos2(bx - 2.0 * style.scale, by)], bolt);
    painter.line_segment([pos2(bx - 2.0 * style.scale, by), pos2(bx + 2.0 * style.scale, by)], bolt);
    painter.line_segment([pos2(bx + 2.0 * style.scale, by), pos2(bx - 2.0 * style.scale, by + 5.0 * style.scale)], bolt);
    draw_outline_text(
        painter,
        pos2(x + 20.0 * style.scale, by),
        Align2::LEFT_CENTER,
        &format!("{:.0}s", info.adrenaline_seconds.ceil()),
        font.clone(),
        Color32::from_rgb(255, 240, 170),
    );
    w
}

/// The night-vision pill: label and battery bar. Returns its width.
fn draw_nvg_pill(
    painter: &egui::Painter,
    x: f32,
    style: &PillStyle,
    font: &FontId,
    info: &BoostsHudInfo,
) -> f32 {
    let w = 90.0 * style.scale; // new: DECISIONS 2026-11-27
    let rect = Rect::from_min_size(pos2(x, style.y), vec2(w, style.pill_h));
    painter.rect_filled(rect, style.corner_r, style.bg);
    draw_outline_text(
        painter,
        pos2(x + 6.0 * style.scale, style.y + style.pill_h * 0.5),
        Align2::LEFT_CENTER,
        "NVG",
        font.clone(),
        Color32::from_rgb(110, 255, 130),
    );
    let bar_rect = Rect::from_min_size(
        pos2(x + 36.0 * style.scale, style.y + 6.0 * style.scale),
        vec2(46.0 * style.scale, 8.0 * style.scale),
    );
    painter.rect_filled(bar_rect, 2.0 * style.scale, Color32::from_rgba_unmultiplied(15, 25, 18, 200));
    let frac = info.nvg_charge_frac.clamp(0.0, 1.0);
    if frac > 0.0 {
        let fill = Rect::from_min_size(
            bar_rect.min,
            vec2(bar_rect.width() * frac, bar_rect.height()),
        );
        let col = if frac < 0.2 {
            Color32::from_rgb(230, 80, 70)
        } else {
            Color32::from_rgb(90, 240, 115)
        };
        painter.rect_filled(fill, 2.0 * style.scale, col);
    }
    w
}

/// One meal buff pill: a coloured dot, a short name and the time left. Returns its width.
fn draw_meal_pill(
    painter: &egui::Painter,
    x: f32,
    style: &PillStyle,
    font: &FontId,
    meal: &MealHud,
) -> f32 {
    let w = 68.0 * style.scale; // new: DECISIONS 2026-12-10
    let rect = Rect::from_min_size(pos2(x, style.y), vec2(w, style.pill_h));
    painter.rect_filled(rect, style.corner_r, style.bg);
    let dot = Rect::from_min_size(
        pos2(x + 6.0 * style.scale, style.y + style.pill_h * 0.5 - 4.0 * style.scale),
        vec2(8.0 * style.scale, 8.0 * style.scale),
    );
    painter.rect_filled(dot, 2.0 * style.scale, meal_color(meal.buff));
    draw_outline_text(
        painter,
        pos2(x + 18.0 * style.scale, style.y + style.pill_h * 0.5),
        Align2::LEFT_CENTER,
        &format!("{} {}", meal.buff.short(), meal_time(meal.seconds)),
        font.clone(),
        Color32::from_rgb(235, 235, 225),
    );
    w
}

/// Minutes left as "9m", or seconds under a minute.
fn meal_time(seconds: f32) -> String {
    let s = seconds.max(0.0);
    if s >= 60.0 {
        format!("{:.0}m", (s / 60.0).ceil())
    } else {
        format!("{:.0}s", s.ceil())
    }
}

/// Pill dot colour per meal buff kind.
fn meal_color(buff: MealBuff) -> Color32 {
    match buff {
        MealBuff::MaxHp => Color32::from_rgb(235, 90, 90),
        MealBuff::StaminaRegen => Color32::from_rgb(120, 220, 120),
        MealBuff::Warmth => Color32::from_rgb(240, 160, 70),
        MealBuff::Carry => Color32::from_rgb(110, 170, 240),
        MealBuff::Xp => Color32::from_rgb(200, 140, 240),
    }
}
