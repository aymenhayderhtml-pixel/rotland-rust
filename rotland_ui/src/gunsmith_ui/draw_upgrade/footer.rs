//! Before/after stat comparison panel for the Upgrade tab.

use engine::egui::{self, Color32, CornerRadius, Rect, RichText, Sense, vec2};

use crate::menus::theme;
use crate::shop_ui;

use super::super::GunsmithWeaponStats;

struct StatBar<'a> {
    label: &'a str,
    before: f32,
    after: f32,
    max_ref: f32,
    higher_is_better: bool,
    unit: &'a str,
}

pub(super) fn draw_stat_comparison(
    ui: &mut egui::Ui,
    base: &GunsmithWeaponStats,
    after: &GunsmithWeaponStats,
    width: f32,
) {
    let cols = [
        [
            StatBar { label: "Damage", before: base.damage, after: after.damage, max_ref: 120.0, higher_is_better: true, unit: "" },
            StatBar { label: "Kick", before: base.kick, after: after.kick, max_ref: 3.0, higher_is_better: false, unit: "" },
            StatBar { label: "Noise", before: base.noise_radius, after: after.noise_radius, max_ref: 90.0, higher_is_better: false, unit: "m" },
        ],
        [
            StatBar { label: "Spread", before: base.spread_deg, after: after.spread_deg, max_ref: 10.0, higher_is_better: false, unit: "°" },
            StatBar { label: "Mag", before: base.mag_size as f32, after: after.mag_size as f32, max_ref: 60.0, higher_is_better: true, unit: "" },
            StatBar { label: "Zoom", before: base.zoom_x, after: after.zoom_x, max_ref: 6.0, higher_is_better: true, unit: "x" },
        ],
    ];

    shop_ui::gunsmith_card_frame(theme::CARD_EMPTY_BG, theme::BORDER, 8, 6).show(ui, |ui| {
        let panel_inner_w = (width - 18.0).max(200.0);
        ui.set_width(panel_inner_w);
        ui.set_max_width(panel_inner_w);
        ui.label(
            RichText::new("Stats (Before -> After)")
                .size(12.5)
                .color(theme::TEXT_MUTED)
                .strong(),
        );
        ui.add_space(4.0);

        let col_w = ((panel_inner_w - 12.0) * 0.5).floor().max(96.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            for bars in &cols {
                ui.vertical(|col| {
                    col.set_width(col_w);
                    col.set_max_width(col_w);
                    for bar in bars {
                        draw_stat_bar(col, bar, col_w);
                    }
                });
            }
        });
    });
}

fn draw_stat_bar(ui: &mut egui::Ui, bar: &StatBar<'_>, col_w: f32) {
    let diff = bar.after - bar.before;
    let changed = diff.abs() > 0.005;
    let improved = if bar.higher_is_better { diff > 0.005 } else { diff < -0.005 };
    let val_color = if !changed {
        theme::TEXT_PRIMARY
    } else if improved {
        theme::SAFE_HOVER
    } else {
        theme::DANGER_HOVER
    };
    let fmt = |v: f32| {
        if (v - v.round()).abs() < 0.05 {
            format!("{v:.0}{}", bar.unit)
        } else {
            format!("{v:.1}{}", bar.unit)
        }
    };
    let text = if changed {
        format!("{} -> {}", fmt(bar.before), fmt(bar.after))
    } else {
        fmt(bar.before)
    };

    let bar_w = (col_w - 4.0).max(80.0);
    ui.allocate_ui(vec2(bar_w, 16.0), |ui| {
        ui.set_width(bar_w);
        ui.set_max_width(bar_w);
        ui.horizontal(|ui| {
            ui.label(RichText::new(bar.label).size(11.5).color(theme::TEXT_MUTED));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(text).size(11.5).color(val_color).strong());
            });
        });
    });
    let (rect, _) = ui.allocate_exact_size(vec2(bar_w, 6.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(2), Color32::from_rgb(20, 22, 26));
    let frac = (bar.after / bar.max_ref.max(1.0)).clamp(0.0, 1.0);
    let fill = Rect::from_min_size(rect.min, vec2(rect.width() * frac, rect.height()));
    let fill_color = if !changed {
        Color32::from_rgb(130, 150, 175)
    } else if improved {
        theme::SAFE
    } else {
        theme::DANGER
    };
    ui.painter().rect_filled(fill, CornerRadius::same(2), fill_color);
    ui.add_space(3.0);
}
