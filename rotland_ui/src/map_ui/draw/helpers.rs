//! Helpers for the full-screen map page drawing, split out of `draw.rs`.

use engine::egui::{self, pos2, vec2, Color32, FontId, Pos2, Rect, Sense};
use glam::Vec2;

use super::{draw_job_icon, LEGEND_RESERVE, WAYPOINT_HIT_PIXELS};
use crate::map_ui::draw_city::draw_city_and_road;
use crate::map_ui::draw_icons::{
    camp_label_rect, draw_bounty_icon, draw_building_icon, draw_camp_icon, draw_camp_warning, draw_car_icon,
    death_label_rect, draw_death_icon, draw_death_label, draw_mega_herd_icon, draw_pen_label, draw_player_icon,
    draw_waypoint_icon, mine_shop_label_rect, pen_label_rect,
};
use crate::map_ui::draw_lake::draw_lake;
use crate::map_ui::pins::{
    draw_layer_toggles, hit_test_pin, hit_test_place, PinDraft, PIN_HIT_PIXELS, PLACE_HIT_PIXELS,
};
use crate::map_ui::pins_draw::{draw_looted_badge, draw_pin_and_poi_layers};
use crate::map_ui::{MapAction, MapUiState, MapView};
use crate::metro_ui::draw_metro_map;

/// Header controls row: centre, zoom, zoom percentage, layer toggles, and Close.
pub(super) fn draw_header(
    ui: &mut egui::Ui,
    state: &mut MapUiState,
    view: &MapView<'_>,
) -> Option<MapAction> {
    let mut action = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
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
        ui.separator();
        if let Some(layer_action) = draw_layer_toggles(ui, view.map_pins.layers) {
            action = Some(layer_action);
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Close").clicked() {
                action = Some(MapAction::Close);
            }
        });
    });
    action
}

/// Allocates the map viewport and handles wheel zoom, drag pan, left-click pin/place actions, and right-click pin popup.
pub(super) fn interact_viewport(
    ui: &mut egui::Ui,
    state: &mut MapUiState,
    view: &MapView<'_>,
) -> (Rect, Vec2, Option<MapAction>) {
    let mut action = None;

    let available_size = ui.available_size() - vec2(0.0, LEGEND_RESERVE); // leave room for legend
    let (rect, response) = ui.allocate_exact_size(
        vec2(available_size.x.max(200.0), available_size.y.max(200.0)),
        Sense::click_and_drag(),
    );

    let view_size = Vec2::new(rect.width(), rect.height());
    let over_popup = state.pin_draft.is_some()
        && state
            .last_popup_rect
            .is_some_and(|r| ui.ctx().pointer_latest_pos().is_some_and(|p| r.contains(p)));

    if !over_popup {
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

        // Left-click: dismiss popup, remove clicked pin, toggle looted place, or clear legacy waypoint
        if response.clicked()
            && let Some(pointer_pos) = response.interact_pointer_pos()
        {
            if state.pin_draft.is_some() {
                state.pin_draft = None;
            } else {
                let local_screen = Vec2::new(pointer_pos.x - rect.min.x, pointer_pos.y - rect.min.y);
                if view.map_pins.layers.pins
                    && let Some(pin_id) = hit_test_pin(
                        &view.map_pins.pins,
                        local_screen,
                        state.centre,
                        state.scale(),
                        view_size,
                        PIN_HIT_PIXELS,
                    )
                {
                    action = Some(MapAction::RemovePin(pin_id));
                } else if let Some(place) = hit_test_place(
                    view,
                    local_screen,
                    state.centre,
                    state.scale(),
                    view_size,
                    PLACE_HIT_PIXELS,
                ) {
                    action = Some(MapAction::SetPlaceLooted {
                        id: place.id,
                        looted: !place.is_looted,
                    });
                } else if let Some(existing_wp) = view.map_state.waypoint {
                    let wp_screen = game::world_to_screen(existing_wp, state.centre, state.scale(), view_size);
                    if (wp_screen - local_screen).length() <= WAYPOINT_HIT_PIXELS {
                        action = Some(MapAction::RemoveMarker);
                    }
                }
            }
        }

        // Right-click: open pin placement & mark-looted popup
        if response.secondary_clicked()
            && let Some(pointer_pos) = response.interact_pointer_pos()
        {
            let local_screen = Vec2::new(pointer_pos.x - rect.min.x, pointer_pos.y - rect.min.y);
            let world_pt = game::screen_to_world(local_screen, state.centre, state.scale(), view_size);
            let nearby_place = hit_test_place(
                view,
                local_screen,
                state.centre,
                state.scale(),
                view_size,
                PLACE_HIT_PIXELS,
            );
            state.pin_draft = Some(PinDraft::new(world_pt, state.last_pin_color, nearby_place));
        }
    }

    (rect, view_size, action)
}

/// Unexplored parchment background and the explored tile texture.
pub(super) fn paint_map_background(
    ui: &egui::Ui,
    painter: &egui::Painter,
    state: &mut MapUiState,
    view: &MapView<'_>,
    rect: Rect,
    view_size: Vec2,
) {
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
}

/// City streets, metro layout and lake layers.
pub(super) fn paint_map_layers(
    painter: &egui::Painter,
    state: &mut MapUiState,
    view: &MapView<'_>,
    rect: Rect,
    view_size: Vec2,
) {
    // Draw city streets, camp road, blocked street marks, and city/district labels
    draw_city_and_road(painter, state, view, rect, view_size);
    // New Halden draws over the Ashford streets (outline and streets once discovered)
    if let Some(layout) = view.generator.and_then(|g| g.metro_layout()) {
        draw_metro_map(
            painter,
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
    draw_lake(painter, state, view, rect, view_size);
}

/// Collected markers and the job pins drawn over them.
pub(super) fn paint_markers(
    painter: &egui::Painter,
    view: &MapView<'_>,
    to_screen_pos: &impl Fn(Vec2) -> Pos2,
) {
    // Draw collected markers
    let markers = game::collect_markers(
        view.map_state,
        view.camps.iter().copied(),
        view.bounties,
    );

    for marker in markers {
        let at = to_screen_pos(marker.position);
        match marker.kind {
            game::MapMarkerKind::Camp => draw_camp_icon(painter, at),
            game::MapMarkerKind::Building => {}
            game::MapMarkerKind::Bounty => draw_bounty_icon(painter, at),
            game::MapMarkerKind::Job => draw_job_icon(painter, at),
            game::MapMarkerKind::Death => draw_death_icon(painter, at),
            game::MapMarkerKind::Waypoint => draw_waypoint_icon(painter, at),
            game::MapMarkerKind::Car => draw_car_icon(painter, at),
        }
    }

    for b in &view.map_state.found {
        let at = to_screen_pos(b.position);
        let letter = game::letter_for(&b.building_type);
        let looted = crate::map_ui::pins::is_building_looted(b, view.map_pins);
        draw_building_icon(painter, at, letter, looted);
        if looted {
            draw_looted_badge(painter, at);
        }
    }

    // R60-10: job pins go over the normal markers (claim pins draw as camp icons)
    for marker in view.job_pins {
        let at = to_screen_pos(marker.position);
        if marker.kind == game::MapMarkerKind::Camp {
            draw_camp_icon(painter, at);
        } else {
            draw_job_icon(painter, at);
        }
    }
}

/// Text annotations: job notices, pen marks, camp warning, mega herds, player arrow and horse.
pub(super) fn draw_annotations(
    painter: &egui::Painter,
    state: &MapUiState,
    view: &MapView<'_>,
    rect: Rect,
    to_screen_pos: &impl Fn(Vec2) -> Pos2,
) {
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

    // Greedy skip: a pen name that would sit on the camp word or an earlier pen name is left off.
    let mut taken: Vec<Rect> = view.camps.iter().map(|c| camp_label_rect(painter, to_screen_pos(*c))).collect();
    if let Some((pos, label)) = view.mine_shop {
        taken.push(mine_shop_label_rect(painter, to_screen_pos(pos), label));
    }
    for (pen, name) in view.pen_marks {
        let at = to_screen_pos(*pen);
        let other = view.pen_marks.iter().find(|(p, _)| p != pen).map_or(at, |(p, _)| to_screen_pos(*p));
        let rect = pen_label_rect(painter, at, other, name);
        if taken.iter().any(|t| t.intersects(rect)) {
            continue;
        }
        taken.push(rect);
        draw_pen_label(painter, at, other, name);
    }

    // v3.1 J3: the "Death" word of a death marker takes the same skip (a camp, mine shop or pen word wins)
    let deaths = game::collect_markers(view.map_state, view.camps.iter().copied(), view.bounties);
    for marker in deaths.iter().filter(|m| m.kind == game::MapMarkerKind::Death) {
        let at = to_screen_pos(marker.position);
        let rect = death_label_rect(painter, at);
        if taken.iter().any(|t| t.intersects(rect)) {
            continue;
        }
        taken.push(rect);
        draw_death_label(painter, at);
    }

    if let (Some(text), Some(camp)) = (view.camp_warning, view.camps.first()) {
        draw_camp_warning(painter, to_screen_pos(*camp), text);
    }

    // R80: nearby wandering mega-herd hints.
    for (pos, label) in view.mega_herds {
        draw_mega_herd_icon(painter, to_screen_pos(*pos), label);
    }

    draw_pin_and_poi_layers(painter, state, view, rect, to_screen_pos);

    // Draw player arrow
    if let Some(player_pos) = view.player_pos {
        let at = to_screen_pos(player_pos);
        draw_player_icon(painter, at, view.player_yaw);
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
}
