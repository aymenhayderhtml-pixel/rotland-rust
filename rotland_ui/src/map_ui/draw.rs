//! Drawing routines for the full-screen map page (egui 0.37).
//!
//! Port of Godot C# scripts/UI/MapView.cs and scripts/UI/HubMapPage.cs.

use engine::egui::{self, pos2, vec2, Color32, FontId, Key, Pos2, Rect, Sense};
use glam::Vec2;

use super::action::MapAction;
use super::draw_city::draw_city_and_road;
use crate::metro_ui::draw_metro_map;
use super::draw_lake::draw_lake;
use super::draw_icons::{
    draw_bounty_icon, draw_building_icon, draw_camp_icon, draw_camp_warning, draw_car_icon,
    draw_death_icon, draw_mega_herd_icon, draw_pen_label, draw_player_icon, draw_waypoint_icon,
};
use super::state::MapUiState;
use super::view::MapView;

const WAYPOINT_HIT_PIXELS: f32 = 14.0;

/// Space the hub panel uses outside the map page, in points: its margins, tab row, separators,
/// status line and footer (R60-11 fix 2, measured on the 1920x980 picture).
const HUB_CHROME_HEIGHT: f32 = 230.0; // new: DECISIONS 2026-12-05 (hub panel chrome, measured)
/// Smallest map page height, in points.
const MAP_MIN_HEIGHT: f32 = 300.0; // new: DECISIONS 2026-12-05 (smallest usable map page)
/// Room under the viewport for the legend (two lines) and its spacing.
const LEGEND_RESERVE: f32 = 44.0; // new: DECISIONS 2026-12-05 (the legend is two lines at 12 pt)
/// Fill of a job pin: a blue square, so it reads apart from the red bounty ring (R60-11).
const JOB_PIN_RGB: [u8; 3] = [70, 170, 235]; // new: DECISIONS 2026-12-05 (job pins need their own colour)

const LEGEND_TEXT: &str =
    "Arrow: you | House: camp | C H G B S T: cabin, house, gas, barn, shed, tower (grey = searched) \
    | Red ring: bounty | Blue square: job | Orange ring: mega-herd | Skull: death | Grey car: parked car | Red rings at camp: siege warning | Gold diamond: waypoint. \
    Drag to pan, wheel to zoom, right-click to set or clear waypoint.";

/// Pure: the map page height for a screen of the given height, in points (R60-11 fix 2).
/// The map is sized from the real free height, so the hub tab row and Close (Esc) stay on screen.
pub fn map_height_for_screen(screen_height: f32) -> f32 {
    (screen_height - HUB_CHROME_HEIGHT).max(MAP_MIN_HEIGHT)
}

/// Central drawing function for the full-screen map UI.
/// Returns an action if a button or interaction was triggered this frame.
// Godot: HubMapPage.cs and MapView.cs
pub fn draw_map(
    ui: &mut egui::Ui,
    state: &mut MapUiState,
    view: &MapView<'_>,
) -> Option<MapAction> {
    let mut action = None;

    // 1. Esc key closes the map
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        return Some(MapAction::Close);
    }
    ui.set_max_height(map_height_for_screen(ui.ctx().content_rect().height()));

    ui.vertical(|ui| {
        // 2. Header controls row
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
            if ui.button("Centre on me").clicked() {
                state.centre_on_player(view.player_pos);
            }
            if ui.button("Zoom in").clicked() {
                state.zoom(1);
            }
            if ui.button("Zoom out").clicked() {
                state.zoom(-1);
            }
            let zoom_pct = (state.scale() / game::SCALES[game::MAP_DEFAULT_ZOOM] * 100.0).round() as i32;
            ui.label(format!("{zoom_pct}%"));

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Close").clicked() {
                    action = Some(MapAction::Close);
                }
            });
        });

        ui.add_space(4.0);

        // 3. Main map viewport area
        let available_size = ui.available_size() - vec2(0.0, LEGEND_RESERVE); // leave room for legend
        let (rect, response) = ui.allocate_exact_size(
            vec2(available_size.x.max(200.0), available_size.y.max(200.0)),
            Sense::click_and_drag(),
        );

        let view_size = Vec2::new(rect.width(), rect.height());

        // Mouse wheel zooming
        let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
        if response.hovered() && scroll_y.abs() > 0.0 {
            if scroll_y > 0.0 {
                state.zoom(1);
            } else {
                state.zoom(-1);
            }
        }

        // Drag panning
        if response.dragged() {
            state.pan(response.drag_delta());
        }

        // Right-click waypoint toggle
        if response.secondary_clicked()
            && let Some(pointer_pos) = response.interact_pointer_pos()
        {
            let local_screen = Vec2::new(pointer_pos.x - rect.min.x, pointer_pos.y - rect.min.y);
            if let Some(existing_wp) = view.map_state.waypoint {
                let wp_screen = game::world_to_screen(existing_wp, state.centre, state.scale(), view_size);
                if (wp_screen - local_screen).length() <= WAYPOINT_HIT_PIXELS {
                    action = Some(MapAction::RemoveMarker);
                } else {
                    let world_pt = game::screen_to_world(local_screen, state.centre, state.scale(), view_size);
                    action = Some(MapAction::AddMarker(world_pt));
                }
            } else {
                let world_pt = game::screen_to_world(local_screen, state.centre, state.scale(), view_size);
                action = Some(MapAction::AddMarker(world_pt));
            }
        }

        // 4. Painting
        let painter = ui.painter_at(rect);

        // Unexplored parchment background
        painter.rect_filled(
            rect,
            0.0,
            Color32::from_rgb(
                game::UNEXPLORED_COLOR[0],
                game::UNEXPLORED_COLOR[1],
                game::UNEXPLORED_COLOR[2],
            ),
        );

        // Tile texture overlay
        state.ensure_texture(ui.ctx(), view.generator, &view.map_state.explore);
        if let (Some(texture), Some((min_world, max_world))) = (&state.texture, state.texture_bounds) {
            let s_min = game::world_to_screen(min_world, state.centre, state.scale(), view_size);
            let s_max = game::world_to_screen(max_world, state.centre, state.scale(), view_size);
            let img_rect = Rect::from_min_max(
                pos2(rect.min.x + s_min.x, rect.min.y + s_min.y),
                pos2(rect.min.x + s_max.x, rect.min.y + s_max.y),
            );
            painter.image(
                texture.id(),
                img_rect,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }

        // Draw city streets, camp road, blocked street marks, and city/district labels
        draw_city_and_road(&painter, state, view, rect, view_size);
        // New Halden draws over the Ashford streets (outline and streets once discovered)
        if let Some(layout) = view.generator.and_then(|g| g.metro_layout()) {
            draw_metro_map(
                &painter,
                state,
                &view.map_state.explore,
                layout,
                view.generator.and_then(|g| g.metro_world()),
                &state.metro_cfg,
                rect,
                view_size,
            );
        }

        // Draw lake water, shore outline, docks, village lots, fishing spots, and label
        draw_lake(&painter, state, view, rect, view_size);

        let to_screen_pos = |world: Vec2| -> Pos2 {
            let s = game::world_to_screen(world, state.centre, state.scale(), view_size);
            pos2(rect.min.x + s.x, rect.min.y + s.y)
        };

        // Draw collected markers
        let markers = game::collect_markers(
            view.map_state,
            view.camps.iter().copied(),
            view.bounties,
        );

        for marker in markers {
            let at = to_screen_pos(marker.position);
            match marker.kind {
                game::MapMarkerKind::Camp => draw_camp_icon(&painter, at),
                game::MapMarkerKind::Building => {
                    let letter = game::letter_for(&marker.building_type);
                    draw_building_icon(&painter, at, letter, marker.dim);
                }
                game::MapMarkerKind::Bounty => draw_bounty_icon(&painter, at),
                game::MapMarkerKind::Job => draw_job_icon(&painter, at),
                game::MapMarkerKind::Death => draw_death_icon(&painter, at),
                game::MapMarkerKind::Waypoint => draw_waypoint_icon(&painter, at),
                game::MapMarkerKind::Car => draw_car_icon(&painter, at),
            }
        }

        // R60-10: job pins go over the normal markers
        for marker in view.job_pins {
            draw_job_icon(&painter, to_screen_pos(marker.position));
        }

        // R60-10: job notices as small muted lines in the top-left corner
        for (i, note) in view.job_notes.iter().enumerate() {
            painter.text(
                rect.min + vec2(6.0, 6.0 + i as f32 * 14.0),
                egui::Align2::LEFT_TOP,
                note.as_str(),
                FontId::proportional(12.0),
                Color32::from_rgb(170, 170, 170),
            );
        }

        for (pen, name) in view.pen_marks {
            let at = to_screen_pos(*pen);
            let other = view.pen_marks.iter().find(|(p, _)| p != pen).map_or(at, |(p, _)| to_screen_pos(*p));
            draw_pen_label(&painter, at, other, name);
        }

        if let (Some(text), Some(camp)) = (view.camp_warning, view.camps.first()) {
            draw_camp_warning(&painter, to_screen_pos(*camp), text);
        }

        // R80: nearby wandering mega-herd hints.
        for (pos, label) in view.mega_herds {
            draw_mega_herd_icon(&painter, to_screen_pos(*pos), label);
        }

        // Draw player arrow
        if let Some(player_pos) = view.player_pos {
            let at = to_screen_pos(player_pos);
            draw_player_icon(&painter, at, view.player_yaw);
        }

        // The owned horse (R52-08): a brown dot with its label, drawn over the arrow (it stands near)
        if let Some((pos, _yaw)) = view.horse {
            let at = to_screen_pos(pos);
            // new: DECISIONS 2026-12-03 (R52-08 horse mark on the big map: size and colour, as the mini-map)
            painter.circle(at, 5.0, Color32::from_rgb(150, 90, 40), egui::Stroke::new(1.0, Color32::from_black_alpha(220)));
            painter.text(
                at + egui::vec2(0.0, -8.0),
                egui::Align2::CENTER_BOTTOM,
                "Your horse",
                FontId::proportional(12.0),
                Color32::WHITE,
            );
        }

        ui.add_space(4.0);

        // 5. Legend
        ui.label(
            egui::RichText::new(LEGEND_TEXT)
                .font(FontId::proportional(12.0))
                .color(Color32::from_rgb(180, 180, 180)),
        );
    });

    action
}

/// Job pin (R60-11): a blue square with a white edge. Not a ring, so it never looks like a bounty.
fn draw_job_icon(painter: &egui::Painter, at: Pos2) {
    let fill = Color32::from_rgb(JOB_PIN_RGB[0], JOB_PIN_RGB[1], JOB_PIN_RGB[2]);
    let square = Rect::from_center_size(at, vec2(16.0, 16.0));
    painter.rect_filled(square, 2.0, fill);
    painter.rect_stroke(square, 2.0, egui::Stroke::new(2.0, Color32::WHITE), egui::StrokeKind::Inside);
}

#[cfg(test)]
mod map_size_tests {
    use super::{HUB_CHROME_HEIGHT, MAP_MIN_HEIGHT, map_height_for_screen};

    #[test]
    fn job_fix_map_height_takes_the_free_screen_height() {
        assert_eq!(map_height_for_screen(980.0), 980.0 - HUB_CHROME_HEIGHT);
        assert!(map_height_for_screen(1200.0) > map_height_for_screen(980.0));
    }

    #[test]
    fn job_fix_map_height_never_drops_below_the_minimum() {
        assert_eq!(map_height_for_screen(300.0), MAP_MIN_HEIGHT);
    }
}

#[cfg(test)]
mod legend_tests {
    use super::LEGEND_TEXT;

    #[test]
    fn job_fix_legend_names_the_job_pin() {
        assert!(LEGEND_TEXT.contains("Blue square: job"));
    }

    #[test]
    fn legend_names_the_parked_car_icon() {
        assert!(LEGEND_TEXT.contains("parked car"));
        assert!(LEGEND_TEXT.contains("Skull: death"));
    }

    #[test]
    fn night_hud_legend_names_the_camp_warning() {
        assert!(LEGEND_TEXT.contains("Red rings at camp: siege warning"));
    }
}
