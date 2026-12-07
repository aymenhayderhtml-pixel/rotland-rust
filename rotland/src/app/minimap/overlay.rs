//! Drawing parts of the round mini-map overlay, split out of `minimap.rs`.

use engine::egui::{self, Align2, Color32, FontId, Stroke, pos2, vec2};
use glam::Vec2;
use game::MapMarker;

use super::super::minimap_draw::{
    draw_camp_outlines, draw_horse_mark, draw_lake_features, draw_marker, draw_mega_herd_marks,
    draw_player, draw_streets_and_road,
};
use super::super::minimap_metro::draw_metro_streets;
use super::super::minimap_noise::{MinimapRings, draw_noise_rings};
use super::{CIRCLE_SEGMENTS, MinimapState};

/// Everything the overlay parts share: the painter, the circle geometry and the map data.
pub(super) struct OverlayCtx<'a> {
    pub painter: &'a egui::Painter,
    pub centre: egui::Pos2,
    pub radius: f32,
    pub disk_r: f32,
    pub scale: f32,
    pub cfg: &'a game::MinimapConfig,
    pub state: &'a MinimapState,
    pub player_xz: Vec2,
    pub yaw: f32,
}

/// The explored terrain texture inside the map disk.
pub(super) fn terrain(c: &OverlayCtx) {
    let cfg = c.cfg;
    let alpha = (cfg.opacity * 255.0).round().clamp(0.0, 255.0) as u8;
    if let (Some(texture), Some((min, max))) = (&c.state.texture, c.state.texture_bounds) {
        let span = max - min;
        if span.x > 0.0 && span.y > 0.0 {
            let tint = Color32::from_rgba_unmultiplied(245, 245, 245, alpha);
            let mut mesh = egui::Mesh::with_texture(texture.id());
            let uv = |w: Vec2| {
                pos2(
                    ((w.x - min.x) / span.x).clamp(0.0, 1.0),
                    ((w.y - min.y) / span.y).clamp(0.0, 1.0),
                )
            };
            mesh.vertices.push(egui::epaint::Vertex {
                pos: c.centre,
                uv: uv(c.player_xz),
                color: tint,
            });
            for i in 0..=CIRCLE_SEGMENTS {
                let a = i as f32 / CIRCLE_SEGMENTS as f32 * std::f32::consts::TAU;
                let d = Vec2::new(a.cos(), a.sin());
                mesh.vertices.push(egui::epaint::Vertex {
                    pos: pos2(c.centre.x + d.x * c.disk_r, c.centre.y + d.y * c.disk_r),
                    uv: uv(c.player_xz + d * cfg.radius_metres),
                    color: tint,
                });
            }
            for i in 0..CIRCLE_SEGMENTS as u32 {
                mesh.add_triangle(0, i + 1, i + 2);
            }
            c.painter.add(egui::Shape::mesh(mesh));
        }
    }
}

/// The outlines of the camp safe zones.
pub(super) fn camp_outlines(c: &OverlayCtx) {
    let camp_outlines = game::collect_minimap_camp_outlines(
        &c.state.camp_sites_scratch,
        c.player_xz,
        c.cfg.radius_metres,
        c.radius,
        c.disk_r - 1.5 * c.scale,
    );
    draw_camp_outlines(c.painter, c.centre, &camp_outlines, c.scale);
}

/// Streets and roads, including New Halden's layout when the player is near it.
pub(super) fn streets(
    c: &OverlayCtx,
    city: Option<&world::CityLayout>,
    metro: Option<&world::metro::MetroLayout>,
) {
    let cfg = c.cfg;
    draw_streets_and_road(
        c.painter,
        c.centre,
        city,
        c.player_xz,
        cfg.radius_metres,
        c.radius,
        c.disk_r - 1.0 * c.scale,
        c.scale,
        &c.state.streets_cfg,
    );

    // New Halden: only when the player is near the city (the layout is big)
    if let Some(layout) = metro.filter(|l| l.near(c.player_xz)) {
        let streets = rotland_ui::metro_ui::minimap_streets(
            layout,
            c.player_xz,
            cfg.radius_metres,
            c.radius,
            c.state.streets_cfg.street_min_px,
        );
        draw_metro_streets(
            c.painter,
            c.centre,
            &streets,
            c.disk_r - 1.0 * c.scale,
            c.scale,
            c.state.streets_cfg.street_color,
        );
    }
}

/// Lake features and rowing boats.
pub(super) fn lake(c: &OverlayCtx, lake: Option<&world::LakeLayout>, boats: &[(Vec2, f32)]) {
    draw_lake_features(
        c.painter,
        c.centre,
        lake,
        boats,
        c.player_xz,
        c.cfg.radius_metres,
        c.radius,
        c.disk_r - 1.0 * c.scale,
        c.scale,
        &c.state.streets_cfg,
    );
}

/// Noise rings (R61-10): guns, car and screams, drawn above the streets and under the markers.
pub(super) fn noise(c: &OverlayCtx, noise_rings: &MinimapRings) {
    let px_per_metre = if c.cfg.radius_metres > 0.0 {
        c.radius / c.cfg.radius_metres
    } else {
        0.0
    };
    draw_noise_rings(c.painter, c.centre, c.player_xz, noise_rings, px_per_metre, c.disk_r - 1.0 * c.scale);
}

/// Map markers, mega-herd labels and zombie dots.
pub(super) fn markers(
    c: &OverlayCtx,
    map: &game::MapState,
    bounties: &[game::BountyDef],
    job_pins: &[MapMarker],
    mega_herds: &[(Vec2, String)],
) {
    let cfg = c.cfg;
    let rim = (c.radius - 7.5 * c.scale).max(c.radius * 0.75);
    let minimap_scale = game::MinimapScale { radius_metres: cfg.radius_metres, radius_px: c.radius, rim_radius_px: rim };
    let markers = game::collect_minimap_markers(
        map,
        c.state.camps_scratch.iter().copied(),
        bounties,
        c.player_xz,
        minimap_scale,
        job_pins,
    );
    for marker in &markers {
        let at = pos2(c.centre.x + marker.offset_px.x, c.centre.y + marker.offset_px.y);
        draw_marker(c.painter, at, marker, c.scale);
    }
    draw_mega_herd_marks(
        c.painter,
        c.centre,
        mega_herds,
        c.player_xz,
        cfg.radius_metres,
        c.radius,
        rim,
        c.scale,
    );
    if cfg.show_zombies {
        let dots = game::collect_minimap_zombies(
            c.state.zombies_scratch.iter().copied(),
            c.player_xz,
            cfg.radius_metres,
            c.radius,
            rim,
        );
        for dot in dots {
            c.painter.circle(
                pos2(c.centre.x + dot.x, c.centre.y + dot.y),
                2.6 * c.scale,
                Color32::from_rgb(235, 55, 55),
                Stroke::new(0.8 * c.scale, Color32::BLACK),
            );
        }
    }
}

/// Player arrow, horse mark, map rim, compass ticks and the north badge.
pub(super) fn player_and_frame(c: &OverlayCtx, horse: Option<(Vec2, f32)>) {
    let cfg = c.cfg;
    draw_player(
        c.painter,
        c.centre,
        c.yaw,
        cfg.player_arrow_size_px * c.scale,
        c.scale,
    );
    // The horse goes over the player arrow: it stands 2 m away and would hide under it (R52-08)
    draw_horse_mark(c.painter, c.centre, horse, c.player_xz, cfg.radius_metres, c.radius, c.disk_r - 1.0 * c.scale);
    c.painter.circle_stroke(
        c.centre,
        c.radius + 0.5 * c.scale,
        Stroke::new(
            cfg.border_width_px * c.scale + 1.4 * c.scale,
            Color32::from_rgba_unmultiplied(0, 0, 0, 200),
        ),
    );
    c.painter.circle_stroke(
        c.centre,
        c.radius,
        Stroke::new(
            cfg.border_width_px * c.scale,
            Color32::from_rgba_unmultiplied(210, 210, 210, 180),
        ),
    );
    for d in [vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(-1.0, 0.0)] {
        c.painter.line_segment(
            [
                c.centre + d * (c.radius - 4.5 * c.scale),
                c.centre + d * (c.radius - c.scale),
            ],
            Stroke::new(1.2 * c.scale, Color32::LIGHT_GRAY),
        );
    }
    let n = pos2(c.centre.x, c.centre.y - c.radius);
    c.painter.circle_filled(
        n,
        8.0 * c.scale,
        Color32::from_rgba_unmultiplied(18, 18, 22, 235),
    );
    c.painter.text(
        n,
        Align2::CENTER_CENTER,
        "N",
        FontId::proportional(11.0 * c.scale),
        Color32::from_rgb(255, 209, 76),
    );
}
