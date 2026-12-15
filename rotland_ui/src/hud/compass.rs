//! Compass strip with directional ticks, camp marker, and waypoint diamond.
//!
//! Port of Godot C# `scripts/UI/Compass.cs` and `scripts/UI/CompassMath.cs`.

use engine::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Stroke};
use game::hud_math::{
    bearing_to_view_deg, direction_name, marker_x, shows_behind, HALF_VIEW_DEG,
};
use super::text::draw_outline_text;

/// Information for camp indicator on the compass.
#[derive(Debug, Clone, PartialEq)]
pub struct CampHudInfo {
    pub angle_deg: f32,
    pub distance_metres: f32,
}

impl CampHudInfo {
    pub const fn new(angle_deg: f32, distance_metres: f32) -> Self {
        Self {
            angle_deg,
            distance_metres,
        }
    }
}

/// Information for player waypoint diamond indicator on the compass.
#[derive(Debug, Clone, PartialEq)]
pub struct WaypointHudInfo {
    pub angle_deg: f32,
    pub distance_metres: f32,
}

impl WaypointHudInfo {
    pub const fn new(angle_deg: f32, distance_metres: f32) -> Self {
        Self {
            angle_deg,
            distance_metres,
        }
    }
}

/// Information for a custom map pin indicator on the compass.
#[derive(Debug, Clone, PartialEq)]
pub struct CompassPinHudInfo {
    pub angle_deg: f32,
    pub distance_metres: f32,
    pub rgb: [u8; 3],
    pub label: String,
}

impl CompassPinHudInfo {
    pub const fn new(
        angle_deg: f32,
        distance_metres: f32,
        rgb: [u8; 3],
        label: String,
    ) -> Self {
        Self {
            angle_deg,
            distance_metres,
            rgb,
            label,
        }
    }
}

/// Formats a pin's compass readout (`"Label 120 m"` or `"120 m"` when unlabeled).
pub fn format_pin_compass_text(label: &str, distance_metres: f32) -> String {
    let trimmed = label.trim();
    let dist = distance_metres.round() as i32;
    if trimmed.is_empty() {
        format!("{dist} m")
    } else {
        format!("{trimmed} {dist} m")
    }
}

/// Draws the compass strip along the top-centre of the screen.
#[allow(clippy::too_many_arguments)]
pub fn draw_compass(
    painter: &egui::Painter,
    screen: &Rect,
    yaw_rad: f32,
    in_safe_zone: bool,
    camp: Option<&CampHudInfo>,
    waypoint: Option<&WaypointHudInfo>,
    pins: &[CompassPinHudInfo],
    scale: f32,
) {
    let strip_w = (600.0 * scale).min(screen.width() - 32.0 * scale);
    let strip_h = 40.0 * scale;
    let center_x = screen.center().x;
    let strip_rect = Rect::from_min_size(
        pos2(center_x - strip_w * 0.5, screen.min.y + 10.0 * scale),
        vec2(strip_w, strip_h),
    );

    super::layout::note("compass", strip_rect);
    draw_compass_chrome(painter, &strip_rect, center_x, scale);

    let colors = CompassColors {
        text: Color32::from_rgb(245, 245, 245),
        north: Color32::from_rgb(255, 209, 76),
        camp: Color32::from_rgb(178, 255, 178),
        waypoint: Color32::from_rgb(255, 204, 51),
    };

    // 1. Degree ticks and direction labels
    draw_degree_ticks(painter, &strip_rect, yaw_rad, strip_w, scale, &colors);

    // 2. Camp indicator / Safe zone
    draw_camp_marker(
        painter,
        &strip_rect,
        strip_w,
        in_safe_zone,
        camp,
        scale,
        &colors,
    );

    // 3. Waypoint diamond indicator
    draw_waypoint_marker(painter, &strip_rect, strip_w, waypoint, scale, &colors);

    // 4. Custom map pins with distance
    draw_pin_markers(
        painter,
        &strip_rect,
        strip_w,
        pins,
        waypoint.is_some(),
        scale,
    );
}

struct CompassColors {
    text: Color32,
    north: Color32,
    camp: Color32,
    waypoint: Color32,
}

fn draw_compass_chrome(painter: &egui::Painter, strip_rect: &Rect, center_x: f32, scale: f32) {
    // Strip background: Color(0, 0, 0, 0.62)
    painter.rect_filled(*strip_rect, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 158));

    // Bottom line: Color(1, 1, 1, 0.3)
    painter.line_segment(
        [
            pos2(strip_rect.min.x, strip_rect.max.y),
            pos2(strip_rect.max.x, strip_rect.max.y),
        ],
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 76)),
    );

    // Center view tick: Color(1, 1, 1, 0.7)
    painter.line_segment(
        [
            pos2(center_x, strip_rect.min.y),
            pos2(center_x, strip_rect.min.y + 6.0 * scale),
        ],
        Stroke::new(2.0, Color32::from_rgba_unmultiplied(255, 255, 255, 178)),
    );
}

fn draw_degree_ticks(
    painter: &egui::Painter,
    strip_rect: &Rect,
    yaw_rad: f32,
    strip_w: f32,
    scale: f32,
    colors: &CompassColors,
) {
    let text_color = colors.text;
    let north_color = colors.north;
    for bearing in (0..360).step_by(15) {
        let rel = bearing_to_view_deg(bearing as f32, yaw_rad);
        if rel.abs() > HALF_VIEW_DEG {
            continue;
        }
        let x = strip_rect.min.x + marker_x(rel, strip_w);
        let major = bearing % 45 == 0;
        let tick_len = if major { 12.0 * scale } else { 6.0 * scale };
        painter.line_segment(
            [
                pos2(x, strip_rect.max.y),
                pos2(x, strip_rect.max.y - tick_len),
            ],
            Stroke::new(1.0, text_color),
        );
        if major {
            let label = direction_name(bearing);
            let color = if bearing == 0 { north_color } else { text_color };
            draw_outline_text(
                painter,
                pos2(x, strip_rect.min.y + 14.0 * scale),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(15.0 * scale),
                color,
            );
        }
    }
}

fn draw_camp_marker(
    painter: &egui::Painter,
    strip_rect: &Rect,
    strip_w: f32,
    in_safe_zone: bool,
    camp: Option<&CampHudInfo>,
    scale: f32,
    colors: &CompassColors,
) {
    let text_color = colors.text;
    let camp_color = colors.camp;
    if in_safe_zone {
        draw_outline_text(
            painter,
            pos2(strip_rect.center().x, strip_rect.max.y + 24.0 * scale),
            Align2::CENTER_CENTER,
            "IN CAMP",
            FontId::proportional(16.0 * scale),
            camp_color,
        );
    } else if let Some(c) = camp {
        let mx = strip_rect.min.x + marker_x(c.angle_deg, strip_w);
        let tri = vec![
            pos2(mx - 6.0 * scale, strip_rect.max.y + 1.0 * scale),
            pos2(mx + 6.0 * scale, strip_rect.max.y + 1.0 * scale),
            pos2(mx, strip_rect.max.y + 8.0 * scale),
        ];
        painter.add(egui::Shape::convex_polygon(tri, camp_color, Stroke::NONE));

        let name = if shows_behind(true, c.angle_deg, c.distance_metres) {
            "CAMP (behind)"
        } else {
            "CAMP"
        };
        draw_outline_text(
            painter,
            pos2(mx, strip_rect.max.y + 24.0 * scale),
            Align2::CENTER_CENTER,
            name,
            FontId::proportional(16.0 * scale),
            camp_color,
        );

        let dist_text = format!("{} m", c.distance_metres.round() as i32);
        draw_outline_text(
            painter,
            pos2(mx, strip_rect.max.y + 44.0 * scale),
            Align2::CENTER_CENTER,
            &dist_text,
            FontId::proportional(16.0 * scale),
            text_color,
        );
    }
}

fn draw_waypoint_marker(
    painter: &egui::Painter,
    strip_rect: &Rect,
    strip_w: f32,
    waypoint: Option<&WaypointHudInfo>,
    scale: f32,
    colors: &CompassColors,
) {
    let waypoint_color = colors.waypoint;
    if let Some(wp) = waypoint {
        let wx = strip_rect.min.x + marker_x(wp.angle_deg, strip_w);
        let wy = strip_rect.center().y;
        let diamond = vec![
            pos2(wx, wy - 7.0 * scale),
            pos2(wx + 6.0 * scale, wy),
            pos2(wx, wy + 7.0 * scale),
            pos2(wx - 6.0 * scale, wy),
        ];
        painter.add(egui::Shape::convex_polygon(diamond, waypoint_color, Stroke::NONE));

        let wp_text = format!("WAYPOINT {} m", wp.distance_metres.round() as i32);
        draw_outline_text(
            painter,
            pos2(wx, strip_rect.max.y + 64.0 * scale),
            Align2::CENTER_CENTER,
            &wp_text,
            FontId::proportional(16.0 * scale),
            waypoint_color,
        );
    }
}

fn draw_pin_markers(
    painter: &egui::Painter,
    strip_rect: &Rect,
    strip_w: f32,
    pins: &[CompassPinHudInfo],
    has_waypoint: bool,
    scale: f32,
) {
    if pins.is_empty() {
        return;
    }
    let base_y = strip_rect.max.y + if has_waypoint { 82.0 } else { 64.0 } * scale;
    let row_step = 16.0 * scale;
    let mut rows: Vec<Vec<(f32, f32)>> = Vec::new();
    let outline = Color32::from_rgb(18, 20, 24);

    for pin in pins {
        let px = strip_rect.min.x + marker_x(pin.angle_deg, strip_w);
        let py = strip_rect.center().y;
        let col = Color32::from_rgb(pin.rgb[0], pin.rgb[1], pin.rgb[2]);
        painter.circle(pos2(px, py), 5.5 * scale, col, Stroke::new(1.2, outline));
        painter.circle_filled(pos2(px, py), 2.0 * scale, Color32::WHITE);

        let text = format_pin_compass_text(&pin.label, pin.distance_metres);
        let half_w = (text.chars().count() as f32 * 4.2 + 8.0) * scale;
        let span = (px - half_w, px + half_w);
        let row_idx = assign_label_row(&mut rows, span);
        if row_idx < 4 {
            draw_outline_text(
                painter,
                pos2(px, base_y + row_idx as f32 * row_step),
                Align2::CENTER_CENTER,
                &text,
                FontId::proportional(14.0 * scale),
                col,
            );
        }
    }
}

fn assign_label_row(rows: &mut Vec<Vec<(f32, f32)>>, span: (f32, f32)) -> usize {
    for (idx, row) in rows.iter_mut().enumerate() {
        if row.iter().all(|&(a, b)| span.1 <= a || span.0 >= b) {
            row.push(span);
            return idx;
        }
    }
    rows.push(vec![span]);
    rows.len() - 1
}

/// One war compass marker shown on the top-edge compass strip (burning territory or Horde Lord).
#[derive(Debug, Clone, PartialEq)]
pub struct WarCompassMarker {
    pub angle_deg: f32,
    pub distance_metres: f32,
    pub is_lord: bool,
    pub label: String,
}

/// Formats a compact war distance readout (`"850 m"` or `"1.4 km"`).
pub fn format_war_distance(distance_metres: f32) -> String {
    let d = if distance_metres.is_finite() {
        distance_metres.max(0.0)
    } else {
        0.0
    };
    if d >= 1000.0 {
        format!("{:.1} km", d / 1000.0)
    } else {
        format!("{} m", d.round() as i32)
    }
}

/// Draws small war markers (burning territories and nearest Horde Lord) on the top-edge compass.
pub fn draw_war_markers(ctx: &egui::Context, markers: &[WarCompassMarker]) {
    if markers.is_empty() {
        return;
    }
    egui::Area::new(egui::Id::unique("rotland_war_compass"))
        .fixed_pos(pos2(0.0, 0.0))
        .interactable(false)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let painter = ui.painter();
            let screen = ctx.content_rect();
            let scale = game::hud_math::hud_scale(screen.height());
            let strip_w = (600.0 * scale).min(screen.width() - 32.0 * scale);
            let strip_min_x = screen.center().x - strip_w * 0.5;
            let top_y = screen.min.y + 10.0 * scale;
            let bottom_y = top_y + 40.0 * scale;
            let mut rows: Vec<Vec<(f32, f32)>> = Vec::new();
            let row_step = 13.0 * scale;
            let outline = Color32::from_rgb(18, 16, 14);

            for m in markers {
                let mx = strip_min_x + marker_x(m.angle_deg, strip_w);
                let col = if m.is_lord {
                    Color32::from_rgb(245, 200, 72)
                } else {
                    Color32::from_rgb(255, 112, 42)
                };

                if m.is_lord {
                    let crown = vec![
                        pos2(mx, top_y - 5.0 * scale),
                        pos2(mx + 5.0 * scale, top_y + 1.0 * scale),
                        pos2(mx, top_y + 6.0 * scale),
                        pos2(mx - 5.0 * scale, top_y + 1.0 * scale),
                    ];
                    painter.add(egui::Shape::convex_polygon(
                        crown,
                        col,
                        Stroke::new(1.0, outline),
                    ));
                } else {
                    let flame = vec![
                        pos2(mx, top_y - 6.0 * scale),
                        pos2(mx + 4.5 * scale, top_y + 2.0 * scale),
                        pos2(mx, top_y + 6.0 * scale),
                        pos2(mx - 4.5 * scale, top_y + 2.0 * scale),
                    ];
                    painter.add(egui::Shape::convex_polygon(
                        flame,
                        col,
                        Stroke::new(1.0, outline),
                    ));
                    painter.circle_filled(
                        pos2(mx, top_y + 1.5 * scale),
                        1.8 * scale,
                        Color32::from_rgb(255, 224, 96),
                    );
                }

                let dist = format_war_distance(m.distance_metres);
                let text = if m.label.trim().is_empty() {
                    dist
                } else {
                    format!("{} {dist}", m.label.trim())
                };
                let half_w = (text.chars().count() as f32 * 3.4 + 6.0) * scale;
                let row_idx = assign_label_row(&mut rows, (mx - half_w, mx + half_w));
                if row_idx < 3 {
                    draw_outline_text(
                        painter,
                        pos2(mx, bottom_y + 3.0 * scale + row_idx as f32 * row_step),
                        Align2::CENTER_TOP,
                        &text,
                        FontId::proportional(11.5 * scale),
                        col,
                    );
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_pin_compass_text_formats_with_and_without_label() {
        assert_eq!(format_pin_compass_text("Base", 124.6), "Base 125 m");
        assert_eq!(format_pin_compass_text("  ", 42.2), "42 m");
    }

    #[test]
    fn assign_label_row_staggers_overlapping_pins() {
        let mut rows = Vec::new();
        assert_eq!(assign_label_row(&mut rows, (100.0, 180.0)), 0);
        assert_eq!(assign_label_row(&mut rows, (140.0, 220.0)), 1);
        assert_eq!(assign_label_row(&mut rows, (230.0, 290.0)), 0);
    }

    #[test]
    fn format_war_distance_uses_metres_and_km() {
        assert_eq!(format_war_distance(849.6), "850 m");
        assert_eq!(format_war_distance(1420.0), "1.4 km");
        assert_eq!(format_war_distance(-5.0), "0 m");
        assert_eq!(format_war_distance(f32::NAN), "0 m");
    }
}
