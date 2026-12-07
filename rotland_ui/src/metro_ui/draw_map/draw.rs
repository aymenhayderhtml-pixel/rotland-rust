//! Drawing New Halden on the big map and its labels.

use engine::egui::{self, Align2, Color32, FontId, Pos2, Rect, Stroke, pos2, vec2};
use glam::Vec2;

use world::metro::park::park_site;
use world::metro::safehouse::{rooftop_camp_tower, safe_house_tower};
use world::metro::stadium::stadium_site;
use world::metro::subway::subway_stations;
use world::metro::{
    ClimbKind, MetroLayout, MetroSite, MetroWorld, Reserved, army_line_site, climb_towers,
    place_sites,
};

use crate::map_ui::MapUiState;

use super::super::draw_map_tunnels::{R46bMapLines, draw_tunnel_lines};
use super::super::outline::{discovered, site_corners, streets_on_map};
use super::config::MetroMapConfig;
use super::labels::{frame_point, r45_label_for, r46a_label_for, rooftop_label_for};
use super::{
    AVENUE_RATIO, CULL_MARGIN_PX, OUTLINE_WIDTH_PX, SHADOW_ALPHA, SHADOW_OFFSET_PX, ZOOM_BOOST,
};

/// Draws New Halden on the big map: outline, explored streets and the label, once discovered.
#[allow(clippy::too_many_arguments)]
pub fn draw_metro_map(
    painter: &egui::Painter,
    state: &MapUiState,
    explore: &game::MapExplore,
    layout: &MetroLayout,
    metro: Option<&MetroWorld>,
    cfg: &MetroMapConfig,
    rect: Rect,
    view_size: Vec2,
) {
    let site = &layout.site;
    if !discovered(site, explore) {
        return;
    }
    let scale = state.scale();
    let to_screen = |world: Vec2| -> Pos2 {
        let s = game::world_to_screen(world, state.centre, scale, view_size);
        pos2(rect.min.x + s.x, rect.min.y + s.y)
    };

    draw_site_outline(painter, site, &to_screen, cfg);
    draw_metro_streets(painter, state, explore, layout, cfg, scale, view_size, &to_screen);

    let centre = to_screen(site.center);
    if rect.contains(centre) {
        draw_label(painter, centre, &site.name, cfg);
    }

    draw_place_labels(painter, layout, cfg, rect, &to_screen);
    draw_transit_labels(painter, layout, cfg, rect, &to_screen);
    draw_tunnel_lines(painter, &R46bMapLines::from_layout(layout), &to_screen, rect, cfg);
    draw_tower_labels(painter, metro, cfg, rect, &to_screen);
}

fn draw_site_outline(
    painter: &egui::Painter,
    site: &MetroSite,
    to_screen: &impl Fn(Vec2) -> Pos2,
    cfg: &MetroMapConfig,
) {
    let corners = site_corners(site).map(to_screen);
    let outline = Stroke::new(OUTLINE_WIDTH_PX, cfg.outline_color);
    for k in 0..corners.len() {
        painter.line_segment([corners[k], corners[(k + 1) % corners.len()]], outline);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_metro_streets(
    painter: &egui::Painter,
    state: &MapUiState,
    explore: &game::MapExplore,
    layout: &MetroLayout,
    cfg: &MetroMapConfig,
    scale: f32,
    view_size: Vec2,
    to_screen: &impl Fn(Vec2) -> Pos2,
) {
    let site = &layout.site;
    let (vis_min, vis_max) =
        game::map_visible_world_bounds(state.centre, scale, view_size, CULL_MARGIN_PX / scale);
    let min_w = state.streets_cfg.street_min_px;
    for street in streets_on_map(layout, explore) {
        let a = site.to_world(street.a);
        let b = site.to_world(street.b);
        if !game::segment_in_bounds(a, b, vis_min, vis_max, street.width) {
            continue;
        }
        let ratio = if street.avenue { AVENUE_RATIO } else { 1.0 };
        let stroke_w = (min_w * ratio * scale * ZOOM_BOOST).max(min_w * ratio);
        painter.line_segment(
            [to_screen(a), to_screen(b)],
            Stroke::new(stroke_w, cfg.street_color),
        );
    }
}

fn draw_place_labels(
    painter: &egui::Painter,
    layout: &MetroLayout,
    cfg: &MetroMapConfig,
    rect: Rect,
    to_screen: &impl Fn(Vec2) -> Pos2,
) {
    for place in place_sites(layout) {
        let label = match place.kind {
            Reserved::Hospital => "Hospital",
            Reserved::Police => "Police",
            Reserved::FireStation => "Fire Station",
            _ => continue,
        };
        let p = to_screen(place.pos);
        if rect.contains(p) {
            draw_small_label(painter, p, label, cfg);
        }
    }
    if let Some(line) = army_line_site(layout) {
        let p = to_screen(line.origin);
        if rect.contains(p) {
            draw_small_label(painter, p, "Army Line", cfg);
        }
    }
}

fn draw_transit_labels(
    painter: &egui::Painter,
    layout: &MetroLayout,
    cfg: &MetroMapConfig,
    rect: Rect,
    to_screen: &impl Fn(Vec2) -> Pos2,
) {
    let park_c = park_site(layout).map(|s| s.centre);
    let stadium_c = stadium_site(layout).map(|s| s.centre);
    for at in [park_c, stadium_c].into_iter().flatten() {
        let Some(label) = r45_label_for(at, park_c, stadium_c, &cfg.r45) else {
            continue;
        };
        // The park centre can sit beyond the map frame in the default view: its label then
        // rides on the frame edge in the centre's direction, so it still shows.
        let p = frame_point(rect, to_screen(at));
        draw_small_label(painter, p, label, cfg);
    }
    let subway_centres: Vec<Vec2> = subway_stations(layout).iter().map(|s| s.centre).collect();
    for &at in &subway_centres {
        let Some(label) = r46a_label_for(at, &subway_centres, &cfg.r46a) else {
            continue;
        };
        let p = to_screen(at);
        if rect.contains(p) {
            draw_small_label(painter, p, label, cfg);
        }
    }
}

fn draw_tower_labels(
    painter: &egui::Painter,
    metro: Option<&MetroWorld>,
    cfg: &MetroMapConfig,
    rect: Rect,
    to_screen: &impl Fn(Vec2) -> Pos2,
) {
    if let Some(m) = metro {
        let safe = safe_house_tower(m);
        let camp = rooftop_camp_tower(m);
        for plan in climb_towers(m) {
            // The rooftop camp tower shows its own label, not "Stairs" (R44 fix)
            if Some(plan.tower) == camp {
                continue;
            }
            let label = if plan.kind == ClimbKind::Landmark {
                "Radio Mast"
            } else {
                "Stairs"
            };
            let p = to_screen(m.towers[plan.tower].pos);
            if rect.contains(p) {
                draw_small_label(painter, p, label, cfg);
            }
        }
        for idx in [safe, camp].into_iter().flatten() {
            let Some(label) = rooftop_label_for(idx, safe, camp, &cfg.rooftop) else {
                continue;
            };
            let p = to_screen(m.towers[idx].pos);
            if rect.contains(p) {
                draw_small_label(painter, p, label, cfg);
            }
        }
    }
}

fn draw_small_label(painter: &egui::Painter, at: Pos2, text: &str, cfg: &MetroMapConfig) {
    let font = FontId::proportional(11.0);
    painter.text(
        at + vec2(SHADOW_OFFSET_PX, SHADOW_OFFSET_PX),
        Align2::CENTER_CENTER,
        text,
        font.clone(),
        Color32::from_black_alpha(200),
    );
    painter.text(at, Align2::CENTER_CENTER, text, font, cfg.label_color);
}

fn draw_label(painter: &egui::Painter, at: Pos2, text: &str, cfg: &MetroMapConfig) {
    let font = FontId::proportional(cfg.label_size);
    painter.text(
        at + vec2(SHADOW_OFFSET_PX, SHADOW_OFFSET_PX),
        Align2::CENTER_CENTER,
        text,
        font.clone(),
        Color32::from_black_alpha(SHADOW_ALPHA),
    );
    painter.text(at, Align2::CENTER_CENTER, text, font, cfg.label_color);
}
