//! Lake rendering for the big map: water, shore, island, docks, boats, lots, spots and label.

use engine::egui::{self, pos2, vec2, Align2, Color32, FontId, Pos2, Rect, Stroke};
use glam::Vec2;

use super::{
    BOAT_HALF_LENGTH_M, MOTOR_MARKER_COLOR, MOTOR_MARKER_RADIUS, MapLakeConfig, draw_island,
    shore_outline_width,
};
use crate::map_ui::state::MapUiState;
use crate::map_ui::view::MapView;

/// Draws the lake polygon, shore outline, docks, boats, village lots, fishing spots, and label on the big map.
pub fn draw_lake(
    painter: &egui::Painter,
    state: &MapUiState,
    view: &MapView<'_>,
    rect: Rect,
    view_size: Vec2,
) {
    let Some(world_gen) = view.generator else {
        return;
    };
    let Some(lake_layout) = world_gen.lake() else {
        return;
    };

    let lake_data = game::LakeMapData::from_layout(lake_layout);
    if !game::is_lake_discovered(&lake_data, &view.map_state.explore) {
        return;
    }

    let scale = state.scale();
    let cfg = &state.lake_cfg;

    let (vis_min, vis_max) =
        game::map_visible_world_bounds(state.centre, scale, view_size, 64.0 / scale);
    let (w_min, w_max) = lake_data.water_bounds;
    if w_max.x < vis_min.x || w_min.x > vis_max.x || w_max.y < vis_min.y || w_min.y > vis_max.y {
        return;
    }

    let to_screen_pos = |world: Vec2| -> Pos2 {
        let s = game::world_to_screen(world, state.centre, scale, view_size);
        pos2(rect.min.x + s.x, rect.min.y + s.y)
    };

    draw_water_and_shore(painter, &lake_data, cfg, scale, &to_screen_pos);

    // 2b. The island land, drawn over the water (a fan from its middle, like the lake)
    draw_island(
        painter,
        &lake_data.island_shore,
        cfg.shore_color,
        shore_outline_width(scale, cfg),
        to_screen_pos,
    );

    draw_docks(painter, &lake_data, cfg, scale, &to_screen_pos);
    draw_boats(painter, view, scale, &to_screen_pos);
    draw_motor_marker(painter, view, cfg, &to_screen_pos);
    draw_village_lots(painter, &lake_data, cfg, &to_screen_pos);
    draw_fishing_spots(painter, &lake_data, cfg, scale, &to_screen_pos);
    draw_lake_label(painter, &lake_data, cfg, rect, &to_screen_pos);
}

/// 1. Water polygon (fan triangulated from center) and 2. darker shore outline.
fn draw_water_and_shore(
    painter: &egui::Painter,
    lake_data: &game::LakeMapData,
    cfg: &MapLakeConfig,
    scale: f32,
    to_screen_pos: &impl Fn(Vec2) -> Pos2,
) {
    let center_screen = to_screen_pos(lake_data.center);
    let shore_screen: Vec<Pos2> = lake_data.shore.iter().map(|&p| to_screen_pos(p)).collect();
    let n = shore_screen.len();

    if n >= 3 {
        let mut mesh = egui::Mesh::default();
        mesh.vertices.push(egui::epaint::Vertex {
            pos: center_screen,
            uv: Pos2::ZERO,
            color: cfg.water_color,
        });
        for &p in &shore_screen {
            mesh.vertices.push(egui::epaint::Vertex {
                pos: p,
                uv: Pos2::ZERO,
                color: cfg.water_color,
            });
        }
        for i in 0..n {
            let next = (i + 1) % n;
            mesh.add_triangle(0, (i + 1) as u32, (next + 1) as u32);
        }
        painter.add(egui::Shape::mesh(mesh));

        // 2. Darker shore outline
        let shore_w = (cfg.shore_width * scale).max(1.5);
        let stroke = Stroke::new(shore_w, cfg.shore_color);
        for i in 0..n {
            let next = (i + 1) % n;
            painter.line_segment([shore_screen[i], shore_screen[next]], stroke);
        }
    }
}

/// 3. Docks as short brown lines.
fn draw_docks(
    painter: &egui::Painter,
    lake_data: &game::LakeMapData,
    cfg: &MapLakeConfig,
    scale: f32,
    to_screen_pos: &impl Fn(Vec2) -> Pos2,
) {
    let dock_w = (cfg.dock_width * scale).max(2.0);
    let dock_stroke = Stroke::new(dock_w, cfg.dock_color);
    for dock in &lake_data.docks {
        let pa = to_screen_pos(dock.start);
        let pb = to_screen_pos(dock.end);
        painter.line_segment([pa, pb], dock_stroke);
    }
}

/// 3b. Rowing boats: a short line along each hull, in the dock colour.
fn draw_boats(
    painter: &egui::Painter,
    view: &MapView<'_>,
    scale: f32,
    to_screen_pos: &impl Fn(Vec2) -> Pos2,
) {
    // new: DECISIONS 2026-11-29 (R49-06a: boat marker width)
    let boat_w = (2.0 * scale).max(2.0);
    let boat_stroke = Stroke::new(
        boat_w,
        Color32::from_rgba_unmultiplied(
            game::LAKE_DOCK_COLOR[0],
            game::LAKE_DOCK_COLOR[1],
            game::LAKE_DOCK_COLOR[2],
            game::LAKE_DOCK_COLOR[3],
        ),
    );
    for &(pos, yaw) in view.boats {
        // Forward of a boat is (-sin yaw, -cos yaw) (AGENTS rule 7)
        let fwd = Vec2::new(-yaw.sin(), -yaw.cos());
        let half = fwd * BOAT_HALF_LENGTH_M; // data: boats.json hullHalfLengthM
        painter.line_segment(
            [to_screen_pos(pos - half), to_screen_pos(pos + half)],
            boat_stroke,
        );
    }
}

/// 3c. The motor boat, once found: a red dot with a label (R50-06a).
fn draw_motor_marker(
    painter: &egui::Painter,
    view: &MapView<'_>,
    cfg: &MapLakeConfig,
    to_screen_pos: &impl Fn(Vec2) -> Pos2,
) {
    if let Some(pos) = view.motor_marker {
        let p = to_screen_pos(pos);
        painter.circle(
            p,
            MOTOR_MARKER_RADIUS,
            MOTOR_MARKER_COLOR,
            Stroke::new(1.0, Color32::from_black_alpha(220)),
        );
        painter.text(
            p + vec2(0.0, -MOTOR_MARKER_RADIUS - 2.0),
            Align2::CENTER_BOTTOM,
            "Motor boat",
            FontId::proportional(12.0),
            cfg.label_color,
        );
    }
}

/// 4. Village lots as small gray squares.
fn draw_village_lots(
    painter: &egui::Painter,
    lake_data: &game::LakeMapData,
    cfg: &MapLakeConfig,
    to_screen_pos: &impl Fn(Vec2) -> Pos2,
) {
    let lot_stroke = Stroke::new(1.0, cfg.village_lot_outline);
    for lot in &lake_data.village_lots {
        let screen_corners = lot.corners.map(to_screen_pos);
        painter.add(egui::Shape::convex_polygon(
            screen_corners.to_vec(),
            cfg.village_lot_color,
            lot_stroke,
        ));
    }
}

/// 5. Fishing spots as small circles.
fn draw_fishing_spots(
    painter: &egui::Painter,
    lake_data: &game::LakeMapData,
    cfg: &MapLakeConfig,
    scale: f32,
    to_screen_pos: &impl Fn(Vec2) -> Pos2,
) {
    let spot_r = (cfg.fishing_spot_radius * scale).clamp(2.5, 6.0);
    let spot_stroke = Stroke::new(1.0, Color32::from_black_alpha(200));
    for spot in &lake_data.fishing_spots {
        let p = to_screen_pos(spot.position);
        painter.circle(p, spot_r, cfg.fishing_spot_color, spot_stroke);
    }
}

/// 6. The "Lake" label, drawn only when it is inside the map rect.
fn draw_lake_label(
    painter: &egui::Painter,
    lake_data: &game::LakeMapData,
    cfg: &MapLakeConfig,
    rect: Rect,
    to_screen_pos: &impl Fn(Vec2) -> Pos2,
) {
    let label_pos = to_screen_pos(lake_data.label_pos);
    if rect.contains(label_pos) {
        let font_id = FontId::proportional(cfg.label_size);
        painter.text(
            label_pos + vec2(1.0, 1.0),
            Align2::CENTER_CENTER,
            &cfg.lake_name,
            font_id.clone(),
            Color32::from_black_alpha(220),
        );
        painter.text(
            label_pos,
            Align2::CENTER_CENTER,
            &cfg.lake_name,
            font_id,
            cfg.label_color,
        );
    }
}
