//! Big-map drawing for New Halden: outline, explored streets and the centre label.
//! Nothing is drawn until the city is discovered (no hint before that).

use engine::egui::{self, Align2, Color32, FontId, Pos2, Rect, Stroke, pos2, vec2};
use glam::Vec2;
use world::metro::park::{default_park, park_site};
use world::metro::safehouse::{rooftop_camp_tower, safe_house_tower};
use world::metro::stadium::{default_stadium, stadium_site};
use world::metro::subway::{default_subway, subway_stations};
use world::metro::{ClimbKind, MetroLayout, MetroWorld, Reserved, army_line_site, climb_towers, place_sites};

use crate::map_ui::MapUiState;

use super::draw_map_tunnels::{R46bMapLines, draw_tunnel_lines};
use super::outline::{discovered, site_corners, streets_on_map};

/// Outline line width in screen pixels.
const OUTLINE_WIDTH_PX: f32 = 2.0; // new: DECISIONS 2026-11-26 (outline width from the task)
/// Avenue width multiplier and the zoom boost, same as the Ashford streets in `draw_city.rs`.
const AVENUE_RATIO: f32 = 1.5; // moved: rotland_ui/src/map_ui/draw_city.rs (avenue width)
const ZOOM_BOOST: f32 = 1.5; // moved: rotland_ui/src/map_ui/draw_city.rs (street zoom boost)
/// Extra world margin around the view when culling streets, in screen pixels.
const CULL_MARGIN_PX: f32 = 32.0; // moved: rotland_ui/src/map_ui/draw_city.rs (cull margin)
/// Label shadow offset in screen pixels (same as Ashford).
const SHADOW_OFFSET_PX: f32 = 1.0; // moved: rotland_ui/src/map_ui/draw_city.rs (label shadow)
/// Shadow alpha under the label (same as Ashford).
const SHADOW_ALPHA: u8 = 220; // moved: rotland_ui/src/map_ui/draw_city.rs (label shadow)

/// Colours and label size from `data/map.json` (`metro_*` keys).
#[derive(Debug, Clone, PartialEq)]
pub struct MetroMapConfig {
    pub outline_color: Color32,
    pub street_color: Color32,
    pub label_size: f32,
    pub label_color: Color32,
    /// Map labels for the R44 safe house tower and rooftop camp tower (empty = no label).
    pub rooftop: RooftopMapLabels,
    /// Map labels for the R45 wild park and stadium (empty = no label).
    pub r45: R45MapLabels,
    /// Map label for the R46a subway stations (empty = no label).
    pub r46a: R46aMapLabels,
}

/// Labels for the R45 park and stadium centres, from `park.json` / `stadium.json` (`mapLabel`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct R45MapLabels {
    pub park: String,
    pub stadium: String,
}

/// How far (pixels) an off-frame label is kept inside the map frame.
const LABEL_EDGE_PX: f32 = 16.0; // new: DECISIONS 2026-11-28 (keeps the edge label readable)

/// `p` when it lies in the map frame, else the nearest point of the frame kept `LABEL_EDGE_PX` in.
fn frame_point(rect: Rect, p: Pos2) -> Pos2 {
    if rect.contains(p) {
        return p;
    }
    pos2(
        p.x.clamp(rect.min.x + LABEL_EDGE_PX, rect.max.x - LABEL_EDGE_PX),
        p.y.clamp(rect.min.y + LABEL_EDGE_PX, rect.max.y - LABEL_EDGE_PX),
    )
}

/// How close (metres) a point must be to a centre to take its label.
const R45_MARK_NEAR_M: f32 = 1.0; // new: DECISIONS 2026-11-28

/// The R45 label for the mark at `at`: the park label at the park centre, the stadium label at
/// the stadium centre, None anywhere else or when that label is empty.
pub fn r45_label_for(
    at: Vec2,
    park: Option<Vec2>,
    stadium: Option<Vec2>,
    labels: &R45MapLabels,
) -> Option<&str> {
    let near = |c: Option<Vec2>| c.is_some_and(|c| c.distance(at) <= R45_MARK_NEAR_M);
    let text = if near(park) {
        labels.park.as_str()
    } else if near(stadium) {
        labels.stadium.as_str()
    } else {
        ""
    };
    (!text.is_empty()).then_some(text)
}

/// The subway label, from `data/subway.json` (`mapLabel`). Empty = no label.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct R46aMapLabels {
    pub subway: String,
}

/// The R46a subway label for the mark at `at`: the label when `at` is a station centre (one of
/// `centres`), None anywhere else or when the label text is empty.
pub fn r46a_label_for<'a>(at: Vec2, centres: &[Vec2], labels: &'a R46aMapLabels) -> Option<&'a str> {
    let at_centre = centres.iter().any(|c| c.distance(at) <= R45_MARK_NEAR_M);
    (at_centre && !labels.subway.is_empty()).then_some(labels.subway.as_str())
}

/// Labels for the two R44 rooftop towers, from `data/safe_house.json` (`mapLabel`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RooftopMapLabels {
    pub safe_house: String,
    pub rooftop_camp: String,
}

impl Default for MetroMapConfig {
    fn default() -> Self {
        Self {
            outline_color: Color32::from_rgb(154, 174, 154), // data: map.json metro_outline_color
            street_color: Color32::from_rgb(69, 69, 74),     // data: map.json metro_street_color
            label_size: 16.0,                                // data: map.json metro_label_size
            label_color: Color32::from_rgb(245, 240, 225),   // data: map.json metro_label_color
            rooftop: RooftopMapLabels::default(),
            r45: R45MapLabels::default(),
            r46a: R46aMapLabels::default(),
        }
    }
}

/// The R45 park and stadium labels from their data files.
fn r45_labels_from_repo() -> R45MapLabels {
    R45MapLabels {
        park: default_park().map_label.clone(),
        stadium: default_stadium().map_label.clone(),
    }
}

/// The rooftop tower labels from the safe house data (the `mapLabel` keys). Missing data = no label.
fn rooftop_labels_from_repo() -> RooftopMapLabels {
    RooftopMapLabels {
        safe_house: game::safe_house::SafeHouseConfig::from_repo()
            .map(|c| c.map_label)
            .unwrap_or_default(),
        rooftop_camp: world::metro::safehouse::safe_house_layout()
            .map(|l| l.rooftop_camp.map_label.clone())
            .unwrap_or_default(),
    }
}

/// The label for `tower`, when it is the safe house tower or the rooftop camp tower.
pub fn rooftop_label_for(
    tower: usize,
    safe: Option<usize>,
    camp: Option<usize>,
    labels: &RooftopMapLabels,
) -> Option<&str> {
    let text = if safe == Some(tower) {
        labels.safe_house.as_str()
    } else if camp == Some(tower) {
        labels.rooftop_camp.as_str()
    } else {
        ""
    };
    (!text.is_empty()).then_some(text)
}

impl MetroMapConfig {
    /// Reads the `metro_*` keys of a `data/map.json` text. Missing or bad keys keep their defaults.
    pub fn load(json: &str) -> Self {
        let mut cfg = Self::default();
        let Ok(root) = serde_json::from_str::<serde_json::Value>(json) else {
            return cfg;
        };
        if let Some(c) = root.get("metro_outline_color").and_then(parse_hex) {
            cfg.outline_color = c;
        }
        if let Some(c) = root.get("metro_street_color").and_then(parse_hex) {
            cfg.street_color = c;
        }
        if let Some(s) = root
            .get("metro_label_size")
            .and_then(serde_json::Value::as_f64)
        {
            cfg.label_size = s as f32;
        }
        if let Some(c) = root.get("metro_label_color").and_then(parse_hex) {
            cfg.label_color = c;
        }
        cfg
    }

    /// Reads `data/map.json` from the repo; a missing file gives the defaults.
    pub fn load_default() -> Self {
        let mut cfg = match std::fs::read_to_string(paths::repo_path("data/map.json")) {
            Ok(text) => Self::load(&text),
            Err(_) => Self::default(),
        };
        cfg.rooftop = rooftop_labels_from_repo();
        cfg.r45 = r45_labels_from_repo();
        cfg.r46a = R46aMapLabels { subway: default_subway().map_label.clone() };
        cfg
    }
}

/// Parses a `#rrggbb` string.
fn parse_hex(v: &serde_json::Value) -> Option<Color32> {
    let hex = v.as_str()?.trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let channel = |range: std::ops::Range<usize>| u8::from_str_radix(&hex[range], 16).ok();
    Some(Color32::from_rgb(
        channel(0..2)?,
        channel(2..4)?,
        channel(4..6)?,
    ))
}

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

    let corners = site_corners(site).map(to_screen);
    let outline = Stroke::new(OUTLINE_WIDTH_PX, cfg.outline_color);
    for k in 0..corners.len() {
        painter.line_segment([corners[k], corners[(k + 1) % corners.len()]], outline);
    }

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

    let centre = to_screen(site.center);
    if rect.contains(centre) {
        draw_label(painter, centre, &site.name, cfg);
    }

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
    draw_tunnel_lines(painter, &R46bMapLines::from_layout(layout), &to_screen, rect, cfg);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rooftop_label_is_only_for_the_right_towers() {
        let labels = RooftopMapLabels { safe_house: "Safe House".into(), rooftop_camp: "Rooftop Camp".into() };
        assert_eq!(rooftop_label_for(3, Some(3), Some(9), &labels), Some("Safe House"));
        assert_eq!(rooftop_label_for(9, Some(3), Some(9), &labels), Some("Rooftop Camp"));
        assert_eq!(rooftop_label_for(4, Some(3), Some(9), &labels), None);
        assert_eq!(rooftop_label_for(3, None, None, &labels), None);
    }

    #[test]
    fn off_frame_label_rides_the_frame_edge_in_its_direction() {
        let rect = Rect::from_min_max(pos2(0.0, 100.0), pos2(500.0, 400.0));
        assert_eq!(frame_point(rect, pos2(250.0, 200.0)), pos2(250.0, 200.0));
        // Above the frame: same x, pinned LABEL_EDGE_PX below the top edge.
        assert_eq!(frame_point(rect, pos2(300.0, -40.0)), pos2(300.0, 100.0 + LABEL_EDGE_PX));
        // Far to the right and below: pinned into the bottom-right corner.
        assert_eq!(frame_point(rect, pos2(900.0, 900.0)), pos2(500.0 - LABEL_EDGE_PX, 400.0 - LABEL_EDGE_PX));
    }

    #[test]
    fn r45_label_is_only_at_the_park_and_stadium_centres() {
        let labels = R45MapLabels { park: "Park".into(), stadium: "Stadium".into() };
        let park = Some(Vec2::new(100.0, 0.0));
        let stadium = Some(Vec2::new(-200.0, 50.0));
        assert_eq!(r45_label_for(Vec2::new(100.0, 0.0), park, stadium, &labels), Some("Park"));
        assert_eq!(r45_label_for(Vec2::new(-200.0, 50.0), park, stadium, &labels), Some("Stadium"));
        assert_eq!(r45_label_for(Vec2::new(0.0, 0.0), park, stadium, &labels), None);
        let blank = R45MapLabels { park: String::new(), stadium: "Stadium".into() };
        assert_eq!(r45_label_for(Vec2::new(100.0, 0.0), park, stadium, &blank), None);
    }

    #[test]
    fn r46a_subway_label_is_only_at_the_station_centres() {
        let labels = R46aMapLabels { subway: "Subway".into() };
        let centres = [Vec2::new(100.0, 0.0), Vec2::new(-200.0, 50.0)];
        assert_eq!(r46a_label_for(centres[0], &centres, &labels), Some("Subway"));
        assert_eq!(r46a_label_for(centres[1], &centres, &labels), Some("Subway"));
        assert_eq!(r46a_label_for(Vec2::new(0.0, 0.0), &centres, &labels), None);
        assert_eq!(r46a_label_for(Vec2::new(-200.0, 60.0), &centres, &labels), None);
        let blank = R46aMapLabels::default();
        assert_eq!(r46a_label_for(centres[0], &centres, &blank), None);
    }

    #[test]
    fn empty_label_text_draws_nothing() {
        let labels = RooftopMapLabels { safe_house: String::new(), rooftop_camp: "Rooftop Camp".into() };
        assert_eq!(rooftop_label_for(3, Some(3), Some(9), &labels), None);
        assert_eq!(rooftop_label_for(9, Some(3), Some(9), &labels), Some("Rooftop Camp"));
    }
}
