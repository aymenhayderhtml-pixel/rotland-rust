//! City street, camp road, and label rendering for the big map view.

use engine::egui::{self, pos2, Color32, Pos2, Rect};
use glam::Vec2;

use super::state::MapUiState;
use super::view::MapView;

mod streets;
use streets::{
    draw_blocked_crosses, draw_camp_road, draw_city_label, draw_city_streets,
    draw_district_labels, draw_towns_and_trailheads,
};

/// Visual styling configuration for city streets and camp road on the big map.
#[derive(Debug, Clone, PartialEq)]
pub struct MapStreetsConfig {
    pub street_color: Color32,
    pub road_color: Color32,
    pub blocked_color: Color32,
    pub street_min_px: f32,
}

impl Default for MapStreetsConfig {
    fn default() -> Self {
        Self {
            street_color: Color32::from_rgba_unmultiplied(
                game::CITY_STREET_COLOR[0],
                game::CITY_STREET_COLOR[1],
                game::CITY_STREET_COLOR[2],
                game::CITY_STREET_COLOR[3],
            ),
            road_color: Color32::from_rgba_unmultiplied(
                game::CITY_ROAD_COLOR[0],
                game::CITY_ROAD_COLOR[1],
                game::CITY_ROAD_COLOR[2],
                game::CITY_ROAD_COLOR[3],
            ),
            blocked_color: Color32::from_rgba_unmultiplied(
                game::CITY_BLOCKED_COLOR[0],
                game::CITY_BLOCKED_COLOR[1],
                game::CITY_BLOCKED_COLOR[2],
                game::CITY_BLOCKED_COLOR[3],
            ),
            street_min_px: game::CITY_STREET_MIN_PX,
        }
    }
}

impl MapStreetsConfig {
    pub fn load_default() -> Self {
        Self::load(&paths::repo_path("data/minimap.json"))
    }

    pub fn load(path: &std::path::Path) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) else {
            return Self::default();
        };
        let mut cfg = Self::default();
        if let Some(c) = val.get("street_color").and_then(parse_color) {
            cfg.street_color = c;
        }
        if let Some(c) = val.get("road_color").and_then(parse_color) {
            cfg.road_color = c;
        }
        if let Some(c) = val.get("blocked_color").and_then(parse_color) {
            cfg.blocked_color = c;
        }
        if let Some(w) = val.get("street_min_px").and_then(|v| v.as_f64()) {
            cfg.street_min_px = (w as f32).max(0.5);
        }
        cfg
    }
}

fn parse_color(v: &serde_json::Value) -> Option<Color32> {
    match v {
        serde_json::Value::String(s) => {
            let hex = s.trim_start_matches('#');
            if hex.len() == 6 {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                Some(Color32::from_rgb(r, g, b))
            } else if hex.len() == 8 {
                let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
                let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
                let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
                let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
                Some(Color32::from_rgba_unmultiplied(r, g, b, a))
            } else {
                None
            }
        }
        serde_json::Value::Array(arr) => {
            if arr.len() == 3 {
                let r = arr[0].as_u64()? as u8;
                let g = arr[1].as_u64()? as u8;
                let b = arr[2].as_u64()? as u8;
                Some(Color32::from_rgb(r, g, b))
            } else if arr.len() == 4 {
                let r = arr[0].as_u64()? as u8;
                let g = arr[1].as_u64()? as u8;
                let b = arr[2].as_u64()? as u8;
                let a = arr[3].as_u64()? as u8;
                Some(Color32::from_rgba_unmultiplied(r, g, b, a))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Draws city streets, camp road, blocked street crosses, city/district labels, outer towns, and trailheads.
pub fn draw_city_and_road(
    painter: &egui::Painter,
    state: &MapUiState,
    view: &MapView<'_>,
    rect: Rect,
    view_size: Vec2,
) {
    let Some(world_gen) = view.generator else {
        return;
    };

    let scale = state.scale();
    let cfg = &state.streets_cfg;
    let min_w = cfg.street_min_px;

    let to_screen_pos = |world: Vec2| -> Pos2 {
        let s = game::world_to_screen(world, state.centre, scale, view_size);
        pos2(rect.min.x + s.x, rect.min.y + s.y)
    };

    draw_towns_and_trailheads(painter, world_gen, view, rect, &to_screen_pos);

    let Some(city) = world_gen.city() else {
        return;
    };

    let (vis_min, vis_max) =
        game::map_visible_world_bounds(state.centre, scale, view_size, 32.0 / scale);

    draw_camp_road(
        painter, city, view, cfg, min_w, scale, vis_min, vis_max, &to_screen_pos,
    );

    // 2. City streets: early out if city bounding box is not in view
    let city_min = city.origin;
    let city_max = city.origin + Vec2::splat(city.size);
    if game::segment_in_bounds(city_min, city_max, vis_min, vis_max, 32.0) {
        let blocked_crosses = draw_city_streets(
            painter, city, view, cfg, min_w, scale, vis_min, vis_max, &to_screen_pos,
        );

        draw_blocked_crosses(painter, blocked_crosses, cfg, scale);
        draw_city_label(painter, city, view, rect, &to_screen_pos);
        draw_district_labels(painter, city, view, rect, state.zoom_index, &to_screen_pos);
    }
}
