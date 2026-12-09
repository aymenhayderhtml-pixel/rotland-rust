//! Drawing routines for the full-screen map page (egui 0.37).
//!
//! Port of Godot C# scripts/UI/MapView.cs and scripts/UI/HubMapPage.cs.

use engine::egui::{self, pos2, vec2, Color32, FontId, Key, Pos2, Rect};
use glam::Vec2;

use super::action::MapAction;
use super::pins::draw_pin_popup;
use super::state::MapUiState;
use super::view::MapView;

mod helpers;
use helpers::{draw_annotations, draw_header, interact_viewport, paint_map_background, paint_map_layers, paint_markers};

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
    "Arrow: you | House: camp | C H G B S T: cabin, house, gas, barn, shed, tower (grey = searched) | Gold M: mine shop \
    | Red ring: bounty | Blue square: job | Orange ring: mega-herd | Skull: death | Grey car: parked car | Red rings at camp: siege warning | Gold diamond: waypoint. \
    Right-click: place pin or mark looted | Click pin: remove | Click place: mark looted | Drag to pan, wheel to zoom.";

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
    // 1. Esc key closes an open pin popup first, otherwise closes the map
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        if state.pin_draft.is_some() {
            state.pin_draft = None;
            state.last_popup_rect = None;
            return None;
        }
        return Some(MapAction::Close);
    }
    ui.set_max_height(map_height_for_screen(ui.ctx().content_rect().height()));

    let mut action = None;
    ui.vertical(|ui| {
        // 2. Header controls row
        if let Some(header_action) = draw_header(ui, state, view) {
            action = Some(header_action);
        }

        ui.add_space(4.0);

        // 3. Main map viewport area
        let (rect, view_size, interaction) = interact_viewport(ui, state, view);
        if interaction.is_some() {
            action = interaction;
        }

        // 4. Painting
        let painter = ui.painter_at(rect);

        paint_map_background(ui, &painter, state, view, rect, view_size);
        paint_map_layers(&painter, state, view, rect, view_size);

        let centre = state.centre;
        let scale = state.scale();
        let to_screen_pos = move |world: Vec2| -> Pos2 {
            let s = game::world_to_screen(world, centre, scale, view_size);
            pos2(rect.min.x + s.x, rect.min.y + s.y)
        };
        paint_markers(&painter, view, &to_screen_pos);
        draw_annotations(&painter, state, view, rect, &to_screen_pos);

        if let Some(popup_action) = draw_pin_popup(ui.ctx(), rect, state, &to_screen_pos) {
            action = Some(popup_action);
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
