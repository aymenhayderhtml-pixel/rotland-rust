//! Street, road and label drawing helpers for the big map (child of `draw_city`).

use engine::egui::{self, pos2, vec2, Align2, Color32, FontId, Pos2, Rect, Stroke};
use glam::Vec2;

use super::{MapStreetsConfig, MapView};

pub(super) fn draw_towns_and_trailheads(
    painter: &egui::Painter,
    world_gen: &world::WorldGenerator,
    view: &MapView<'_>,
    rect: Rect,
    to_screen_pos: &impl Fn(Vec2) -> Pos2,
) {
    // Outer towns and trailheads (outside core)
    if view.map_pins.layers.towns {
        for town in world_gen.towns() {
            let p = to_screen_pos(town.center);
            if rect.expand(48.0).contains(p) {
                let looted = view.map_pins.is_looted(&game::MapPinsState::town_place_id(&town.key));
                crate::map_ui::pins_draw::draw_town_marker(painter, p, &town.name, looted);
            }
        }
    }
    for &trailhead in world_gen.roads().trailheads() {
        let p = to_screen_pos(trailhead);
        if rect.expand(16.0).contains(p) {
            super::super::draw_icons::draw_signpost_icon(painter, p);
        }
    }
    // R101: the rail loop and its stations
    let rail = world_gen.rail();
    if !rail.is_empty() {
        let col = Color32::from_rgb(160, 96, 76);
        for pair in rail.points().windows(2) {
            let pa = to_screen_pos(pair[0]);
            let pb = to_screen_pos(pair[1]);
            if rect.expand(24.0).intersects(Rect::from_two_pos(pa, pb)) {
                painter.line_segment([pa, pb], Stroke::new(1.4, col));
            }
        }
        for st in rail.stations() {
            let p = to_screen_pos(st.pos);
            if rect.expand(32.0).contains(p) {
                super::super::draw_icons::draw_train_icon(painter, p, &st.name);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_camp_road(
    painter: &egui::Painter,
    city: &world::CityLayout,
    view: &MapView<'_>,
    cfg: &MapStreetsConfig,
    min_w: f32,
    scale: f32,
    vis_min: Vec2,
    vis_max: Vec2,
    to_screen_pos: &impl Fn(Vec2) -> Pos2,
) {
    // 1. Camp road: shows fully once discovered
    if game::is_road_discovered(&city.road, &view.map_state.explore) {
        let road_w = (min_w * scale * 1.5).max(min_w);
        for window in city.road.windows(2) {
            let (a, b) = (window[0], window[1]);
            if !game::segment_in_bounds(a, b, vis_min, vis_max, 16.0) {
                continue;
            }
            let pa = to_screen_pos(a);
            let pb = to_screen_pos(b);
            painter.line_segment([pa, pb], Stroke::new(road_w, cfg.road_color));
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_city_streets(
    painter: &egui::Painter,
    city: &world::CityLayout,
    view: &MapView<'_>,
    cfg: &MapStreetsConfig,
    min_w: f32,
    scale: f32,
    vis_min: Vec2,
    vis_max: Vec2,
    to_screen_pos: &impl Fn(Vec2) -> Pos2,
) -> Vec<Pos2> {
    let mut blocked_crosses: Vec<Pos2> = Vec::new();

    for street in &city.streets {
        if !game::segment_in_bounds(street.a, street.b, vis_min, vis_max, street.width) {
            continue;
        }

        let spans = game::explored_segment_spans(street.a, street.b, &view.map_state.explore);
        if spans.is_empty() {
            continue;
        }

        let width_ratio = if street.avenue { 1.5 } else { 1.0 };
        let stroke_w = (min_w * width_ratio * scale * 1.5).max(min_w * width_ratio);

        for (sa, sb) in spans {
            let pa = to_screen_pos(sa);
            let pb = to_screen_pos(sb);
            painter.line_segment([pa, pb], Stroke::new(stroke_w, cfg.street_color));
        }

        if street.blocked {
            let mid = (street.a + street.b) * 0.5;
            if view.map_state.explore.is_revealed(game::MapExplore::cell_of(mid)) {
                blocked_crosses.push(to_screen_pos(mid));
            }
        }
    }

    blocked_crosses
}

pub(super) fn draw_blocked_crosses(
    painter: &egui::Painter,
    blocked_crosses: Vec<Pos2>,
    cfg: &MapStreetsConfig,
    scale: f32,
) {
    // 3. Blocked street crosses
    let cross_sz = (3.5 * scale).clamp(2.5, 6.0);
    let cross_stroke = Stroke::new(1.8 * scale.max(0.6), cfg.blocked_color);
    for p in blocked_crosses {
        painter.line_segment(
            [
                pos2(p.x - cross_sz, p.y - cross_sz),
                pos2(p.x + cross_sz, p.y + cross_sz),
            ],
            cross_stroke,
        );
        painter.line_segment(
            [
                pos2(p.x + cross_sz, p.y - cross_sz),
                pos2(p.x - cross_sz, p.y + cross_sz),
            ],
            cross_stroke,
        );
    }
}

pub(super) fn draw_city_label(
    painter: &egui::Painter,
    city: &world::CityLayout,
    view: &MapView<'_>,
    rect: Rect,
    to_screen_pos: &impl Fn(Vec2) -> Pos2,
) {
    // 4. City label "Ashford" at city center
    if game::is_city_center_revealed(city, &view.map_state.explore) {
        let center_pos = to_screen_pos(game::city_center(city));
        if rect.contains(center_pos) {
            painter.text(
                center_pos + vec2(1.0, 1.0),
                Align2::CENTER_CENTER,
                "Ashford",
                FontId::proportional(16.0),
                Color32::from_black_alpha(220),
            );
            painter.text(
                center_pos,
                Align2::CENTER_CENTER,
                "Ashford",
                FontId::proportional(16.0),
                Color32::from_rgb(245, 240, 225),
            );
        }
    }
}

pub(super) fn draw_district_labels(
    painter: &egui::Painter,
    city: &world::CityLayout,
    view: &MapView<'_>,
    rect: Rect,
    zoom_index: usize,
    to_screen_pos: &impl Fn(Vec2) -> Pos2,
) {
    // 5. Small district labels ("Core", "Industrial") when zoomed in
    if zoom_index >= 2 {
        let shadow_col = Color32::from_black_alpha(200);
        let text_col = Color32::from_rgb(215, 210, 195);

        if game::is_district_revealed(city, world::District::Core, &view.map_state.explore)
            && let Some(core_center) = game::district_center(city, world::District::Core)
        {
            let p = to_screen_pos(core_center) + vec2(0.0, 14.0);
            if rect.contains(p) {
                painter.text(
                    p + vec2(1.0, 1.0),
                    Align2::CENTER_CENTER,
                    "Core",
                    FontId::proportional(11.0),
                    shadow_col,
                );
                painter.text(
                    p,
                    Align2::CENTER_CENTER,
                    "Core",
                    FontId::proportional(11.0),
                    text_col,
                );
            }
        }

        if game::is_district_revealed(city, world::District::Industrial, &view.map_state.explore)
            && let Some(ind_center) = game::district_center(city, world::District::Industrial)
        {
            let p = to_screen_pos(ind_center);
            if rect.contains(p) {
                painter.text(
                    p + vec2(1.0, 1.0),
                    Align2::CENTER_CENTER,
                    "Industrial",
                    FontId::proportional(11.0),
                    shadow_col,
                );
                painter.text(
                    p,
                    Align2::CENTER_CENTER,
                    "Industrial",
                    FontId::proportional(11.0),
                    text_col,
                );
            }
        }
    }
}
