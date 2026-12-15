//! Row of small medical condition chips (bleeding, fracture, infection, food poisoning).

use engine::egui::{self, Align2, Color32, FontId, Pos2, Rect, pos2, vec2};

use super::config::HudConfig;
use super::text::draw_outline_text;

/// One active condition chip.
#[derive(Debug, Clone, PartialEq)]
pub struct ConditionChip {
    /// Short label such as "BLEED".
    pub label: String,
    /// 0..1, drawn as the little bar under the label.
    pub severity: f32,
    /// RGB chip colour.
    pub color: [u8; 3],
}

impl ConditionChip {
    pub fn new(label: impl Into<String>, severity: f32, color: [u8; 3]) -> Self {
        Self {
            label: label.into(),
            severity: severity.clamp(0.0, 1.0),
            color,
        }
    }
}

/// All condition chips shown this frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MedicalHudInfo {
    pub chips: Vec<ConditionChip>,
}

impl MedicalHudInfo {
    pub fn new(chips: Vec<ConditionChip>) -> Self {
        Self { chips }
    }

    pub fn is_empty(&self) -> bool {
        self.chips.is_empty()
    }
}

/// Top-left corner of the medical row: right of the vitals bars, above the boost pills.
pub fn medical_row_origin(screen: &Rect, scale: f32) -> Pos2 {
    // Vitals bars end at x = 16 + 260; boosts sit on the health row below.
    pos2(screen.min.x + 286.0 * scale, screen.max.y - 62.0 * scale)
}

/// Width of one chip: a dot plus the label.
pub fn chip_width(label: &str, scale: f32) -> f32 {
    (14.0 + label.chars().count() as f32 * 6.0) * scale
}

/// Draws the condition chips in one small row. Nothing when there is no condition.
pub fn draw_medical_row(
    painter: &egui::Painter,
    screen: &Rect,
    medical: Option<&MedicalHudInfo>,
    scale: f32,
    config: &HudConfig,
) {
    let Some(info) = medical else { return };
    if info.chips.is_empty() {
        return;
    }

    let bg = config.bars.bg_color32();
    let origin = medical_row_origin(screen, scale);
    let chip_h = 16.0 * scale;
    let corner_r = 3.0 * scale;
    let font = FontId::proportional(10.0 * scale);
    let gap = 4.0 * scale;
    let mut x = origin.x;
    let mut right = origin.x;

    for chip in &info.chips {
        let width = chip_width(&chip.label, scale);
        let rect = Rect::from_min_size(pos2(x, origin.y), vec2(width, chip_h));
        painter.rect_filled(rect, corner_r, bg);

        let color = Color32::from_rgb(chip.color[0], chip.color[1], chip.color[2]);
        let dot = pos2(rect.min.x + 6.0 * scale, rect.center().y);
        painter.circle_filled(dot, 3.0 * scale, color);
        draw_outline_text(
            painter,
            pos2(dot.x + 5.0 * scale, rect.center().y),
            Align2::LEFT_CENTER,
            &chip.label,
            font.clone(),
            color,
        );

        // Severity bar along the bottom of the chip.
        let bar = Rect::from_min_size(
            pos2(rect.min.x + 2.0 * scale, rect.max.y - 2.5 * scale),
            vec2((rect.width() - 4.0 * scale) * chip.severity, 1.5 * scale),
        );
        painter.rect_filled(bar, 0.0, color);

        right = rect.max.x;
        x += width + gap;
    }
    super::layout::note("medical", Rect::from_min_max(origin, pos2(right, origin.y + chip_h)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chips_sit_right_of_the_vitals_and_above_the_health_row() {
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1920.0, 1080.0));
        let origin = medical_row_origin(&screen, 1.0);
        // Vitals bars start at x = 16 and are 260 wide, so the row must clear them.
        assert!(origin.x > 276.0);
        // The health bar row is 38 px above the bottom; the chips sit above it.
        assert!(origin.y < screen.max.y - 38.0);
    }

    #[test]
    fn longer_labels_make_wider_chips() {
        assert!(chip_width("BLEED", 1.0) < chip_width("FRACTURE", 1.0));
        assert!(chip_width("BLEED", 2.0) > chip_width("BLEED", 1.0));
    }

    #[test]
    fn severity_is_clamped() {
        let chip = ConditionChip::new("BLEED", 5.0, [255, 0, 0]);
        assert_eq!(chip.severity, 1.0);
    }
}
