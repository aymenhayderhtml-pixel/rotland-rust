use engine::egui::{self, Color32, Pos2, Stroke, vec2};
use glam::Vec2;

use super::super::minimap_cache::MinimapStreetsConfig;

pub(crate) fn draw_player(p: &egui::Painter, at: Pos2, yaw: f32, size: f32, scale: f32) {
    let (f, r) = game::minimap_player_axes(yaw);
    let f = vec2(f.x, f.y);
    let r = vec2(r.x, r.y);
    let points = vec![
        at + f * size,
        at - f * (size * 0.55) + r * (size * 0.62),
        at - f * (size * 0.22),
        at - f * (size * 0.55) - r * (size * 0.62),
    ];
    let fill = Color32::from_rgba_unmultiplied(
        game::PLAYER_COLOR[0],
        game::PLAYER_COLOR[1],
        game::PLAYER_COLOR[2],
        225,
    );
    p.add(egui::Shape::convex_polygon(
        points,
        fill,
        Stroke::new(2.2 * scale, Color32::from_rgba_unmultiplied(0, 0, 0, 245)),
    ));
}

#[allow(clippy::too_many_arguments)] // one value per mini-map input, as the caller passes them
pub(crate) fn draw_lake_features(
    painter: &egui::Painter,
    centre: Pos2,
    lake: Option<&world::LakeLayout>,
    boats: &[(Vec2, f32)],
    player_xz: Vec2,
    radius_metres: f32,
    radius_px: f32,
    disk_r: f32,
    scale: f32,
    cfg: &MinimapStreetsConfig,
) {
    let Some(lake) = lake else {
        return;
    };
    let (lake_min, lake_max) = lake.water_bounds();
    let margin = radius_metres + 32.0;
    if player_xz.x < lake_min.x - margin
        || player_xz.x > lake_max.x + margin
        || player_xz.y < lake_min.y - margin
        || player_xz.y > lake_max.y + margin
    {
        return;
    }

    // 1. Docks as short brown lines
    let dock_w = (cfg.dock_width * scale).max(1.8 * scale);
    for dock in &lake.docks {
        let off_a = game::world_to_minimap_offset(dock.start, player_xz, radius_metres, radius_px);
        let off_b = game::world_to_minimap_offset(dock.end, player_xz, radius_metres, radius_px);
        if let Some((ca, cb)) = game::clip_segment_to_circle(off_a, off_b, disk_r) {
            let pa = Pos2::new(centre.x + ca.x, centre.y + ca.y);
            let pb = Pos2::new(centre.x + cb.x, centre.y + cb.y);
            painter.line_segment([pa, pb], Stroke::new(dock_w, cfg.dock_color));
        }
    }

    // 1b. Rowing boats: a short line along each hull, in the dock colour
    // new: DECISIONS 2026-11-29 (R49-06a: boat marker width)
    let boat_w = (2.0 * radius_px / radius_metres).max(1.5);
    let boat_colour = Color32::from_rgba_unmultiplied(
        game::LAKE_DOCK_COLOR[0],
        game::LAKE_DOCK_COLOR[1],
        game::LAKE_DOCK_COLOR[2],
        game::LAKE_DOCK_COLOR[3],
    );
    for &(pos, yaw) in boats {
        // Forward of a boat is (-sin yaw, -cos yaw) (AGENTS rule 7)
        let fwd = Vec2::new(-yaw.sin(), -yaw.cos());
        let a = game::world_to_minimap_offset(pos - fwd * 2.0, player_xz, radius_metres, radius_px); // data: boats.json hullHalfLengthM
        let b = game::world_to_minimap_offset(pos + fwd * 2.0, player_xz, radius_metres, radius_px);
        if let Some((ca, cb)) = game::clip_segment_to_circle(a, b, disk_r) {
            let pa = Pos2::new(centre.x + ca.x, centre.y + ca.y);
            let pb = Pos2::new(centre.x + cb.x, centre.y + cb.y);
            painter.line_segment([pa, pb], Stroke::new(boat_w, boat_colour));
        }
    }

    // 2. Village lots as small gray squares
    for lot in &lake.village_lots {
        let lot_off = game::world_to_minimap_offset(lot.center, player_xz, radius_metres, radius_px);
        if lot_off.length_squared() <= (disk_r + 16.0 * scale) * (disk_r + 16.0 * scale) {
            let corners = lot.corners();
            let pts: Vec<Pos2> = corners
                .iter()
                .map(|&c| {
                    let off = game::world_to_minimap_offset(c, player_xz, radius_metres, radius_px);
                    Pos2::new(centre.x + off.x, centre.y + off.y)
                })
                .collect();
            painter.add(egui::Shape::convex_polygon(
                pts,
                cfg.village_lot_color,
                Stroke::new(scale, cfg.village_lot_outline),
            ));
        }
    }

    // 3. Fishing spots as small circles
    for spot in &lake.fishing_spots {
        let off = game::world_to_minimap_offset(spot.position, player_xz, radius_metres, radius_px);
        if off.length_squared() <= disk_r * disk_r {
            painter.circle_filled(
                Pos2::new(centre.x + off.x, centre.y + off.y),
                2.2 * scale,
                cfg.fishing_spot_color,
            );
        }
    }
}

/// The owned horse on the mini-map: a brown dot at its position (R52-08). Nothing when the horse is
/// off the edge of the circle, or the player has no horse.
pub(crate) fn draw_horse_mark(
    painter: &egui::Painter,
    centre: Pos2,
    horse: Option<(Vec2, f32)>,
    player_xz: Vec2,
    radius_metres: f32,
    radius_px: f32,
    disk_r: f32,
) {
    let Some((pos, _yaw)) = horse else {
        return;
    };
    let off = game::world_to_minimap_offset(pos, player_xz, radius_metres, radius_px);
    if off.length() <= disk_r {
        // new: DECISIONS 2026-12-03 (R52-08 horse mark colour and size)
        let colour = Color32::from_rgb(150, 90, 40);
        painter.circle_filled(Pos2::new(centre.x + off.x, centre.y + off.y), 4.0, colour);
    }
}

/// R80: draws an orange warning dot (clamped to the minimap rim if just outside radius) for nearby mega-herds.
pub(crate) fn draw_mega_herd_marks(
    painter: &egui::Painter,
    centre: Pos2,
    mega_herds: &[(Vec2, String)],
    player_xz: Vec2,
    radius_metres: f32,
    radius_px: f32,
    rim_px: f32,
    scale: f32,
) {
    let col = Color32::from_rgb(249, 115, 22);
    for (pos, _label) in mega_herds {
        let mut off = game::world_to_minimap_offset(*pos, player_xz, radius_metres, radius_px);
        let len = off.length();
        if len > rim_px && len > 1e-4 {
            off = off / len * rim_px;
        }
        let at = Pos2::new(centre.x + off.x, centre.y + off.y);
        painter.circle_stroke(at, 6.0 * scale, Stroke::new(1.8 * scale, col));
        painter.circle_filled(at, 2.5 * scale, col);
    }
}
