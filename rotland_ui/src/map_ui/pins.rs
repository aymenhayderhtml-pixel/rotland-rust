//! Custom pin placement popup, layer toggles, and hit-testing for the big map.

use engine::egui::{
    self, pos2, vec2, Color32, CornerRadius, Frame, Margin, Order, Pos2, Rect, RichText, Stroke,
};
use glam::Vec2;

use super::action::MapAction;
use super::state::MapUiState;
use super::view::MapView;

/// Pixel hit radius when clicking a custom pin to remove it.
// new: DECISIONS 2026-12-09 (big map pin click hit radius in screen pixels)
pub const PIN_HIT_PIXELS: f32 = 14.0;

/// Pixel hit radius when clicking a discovered building or town to mark it looted.
// new: DECISIONS 2026-12-09 (big map place click hit radius in screen pixels)
pub const PLACE_HIT_PIXELS: f32 = 16.0;

/// Nearby discovered building or town under the cursor, offered for quick "Mark Looted" toggling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NearbyPlaceTarget {
    pub id: String,
    pub name: String,
    pub is_looted: bool,
}

/// Active right-click pin-placement popup draft held in `MapUiState`.
#[derive(Debug, Clone, PartialEq)]
pub struct PinDraft {
    pub world_pos: Vec2,
    pub color: game::PinColor,
    pub label: String,
    pub nearby_place: Option<NearbyPlaceTarget>,
    pub(crate) just_opened: bool,
}

impl PinDraft {
    pub fn new(
        world_pos: Vec2,
        color: game::PinColor,
        nearby_place: Option<NearbyPlaceTarget>,
    ) -> Self {
        Self {
            world_pos,
            color,
            label: String::new(),
            nearby_place,
            just_opened: true,
        }
    }
}

/// Human-readable building name for map tooltips and looted-place labels.
pub fn building_display_name(building_type: &str) -> &'static str {
    match building_type {
        "cabin" => "Cabin",
        "house_small" => "House",
        "gas_station" => "Gas Station",
        "barn" => "Barn",
        "shed" => "Shed",
        "watchtower" => "Watchtower",
        _ => "Building",
    }
}

/// Returns whether a discovered building counts as looted (from crates or manual mark).
pub fn is_building_looted(building: &game::MapBuilding, pins: &game::MapPinsState) -> bool {
    building.looted || pins.is_looted(&building.id)
}

/// Draws the four layer toggle buttons (`Towns`, `Traders`, `Pins`, `Mine`) in the map header.
pub(super) fn draw_layer_toggles(
    ui: &mut egui::Ui,
    layers: game::MapLayerToggles,
) -> Option<MapAction> {
    let mut action = None;
    for layer in game::MapLayer::ALL {
        let on = layers.is_enabled(layer);
        let text_color = if on {
            Color32::from_rgb(235, 245, 225)
        } else {
            Color32::from_rgb(130, 135, 140)
        };
        let fill = if on {
            Color32::from_rgb(48, 72, 54)
        } else {
            Color32::from_rgb(34, 36, 40)
        };
        let btn = egui::Button::new(RichText::new(layer.label()).size(12.0).color(text_color))
            .fill(fill);
        if ui.add(btn).clicked() {
            action = Some(MapAction::ToggleLayer(layer));
        }
    }
    action
}

/// Returns the nearest custom pin id within `hit_px` of `local_screen`, if any.
pub fn hit_test_pin(
    pins: &[game::MapPin],
    local_screen: Vec2,
    centre: Vec2,
    scale: f32,
    view_size: Vec2,
    hit_px: f32,
) -> Option<u64> {
    let mut best: Option<(u64, f32)> = None;
    for pin in pins {
        let screen = game::world_to_screen(pin.position, centre, scale, view_size);
        let d = (screen - local_screen).length();
        if d <= hit_px && best.is_none_or(|(_, prev)| d < prev) {
            best = Some((pin.id, d));
        }
    }
    best.map(|(id, _)| id)
}

/// Returns the nearest discovered building or town within `hit_px` of `local_screen`.
pub fn hit_test_place(
    view: &MapView<'_>,
    local_screen: Vec2,
    centre: Vec2,
    scale: f32,
    view_size: Vec2,
    hit_px: f32,
) -> Option<NearbyPlaceTarget> {
    let mut best: Option<(NearbyPlaceTarget, f32)> = None;

    for b in &view.map_state.found {
        let screen = game::world_to_screen(b.position, centre, scale, view_size);
        let d = (screen - local_screen).length();
        if d <= hit_px && best.as_ref().is_none_or(|(_, prev)| d < *prev) {
            best = Some((
                NearbyPlaceTarget {
                    id: b.id.clone(),
                    name: building_display_name(&b.building_type).to_string(),
                    is_looted: is_building_looted(b, view.map_pins),
                },
                d,
            ));
        }
    }

    if view.map_pins.layers.towns
        && let Some(world_gen) = view.generator
    {
        for town in world_gen.towns() {
            let screen = game::world_to_screen(town.center, centre, scale, view_size);
            let d = (screen - local_screen).length();
            if d <= hit_px && best.as_ref().is_none_or(|(_, prev)| d < *prev) {
                let id = game::MapPinsState::town_place_id(&town.key);
                let is_looted = view.map_pins.is_looted(&id);
                best = Some((
                    NearbyPlaceTarget {
                        id,
                        name: town.name.clone(),
                        is_looted,
                    },
                    d,
                ));
            }
        }
    }

    best.map(|(target, _)| target)
}

/// Draws the right-click popup to place a pin (6 colours + short label) or mark a place looted.
pub(super) fn draw_pin_popup(
    ctx: &egui::Context,
    rect: Rect,
    state: &mut MapUiState,
    to_screen_pos: &impl Fn(Vec2) -> Pos2,
) -> Option<MapAction> {
    let Some(draft) = state.pin_draft.as_mut() else {
        state.last_popup_rect = None;
        return None;
    };

    let anchor = to_screen_pos(draft.world_pos);
    let popup_w = 224.0;
    let popup_h = if draft.nearby_place.is_some() { 170.0 } else { 118.0 };
    let px = (anchor.x + 10.0)
        .clamp(rect.min.x + 6.0, (rect.max.x - popup_w - 6.0).max(rect.min.x + 6.0));
    let py = (anchor.y + 10.0)
        .clamp(rect.min.y + 6.0, (rect.max.y - popup_h - 6.0).max(rect.min.y + 6.0));

    let mut action = None;
    let mut close_popup = false;

    let area_resp = egui::Area::new(egui::Id::unique("map_pin_popup"))
        .fixed_pos(pos2(px, py))
        .order(Order::Tooltip)
        .show(ctx, |ui| {
            Frame::NONE
                .fill(Color32::from_rgb(26, 30, 36))
                .inner_margin(Margin::same(10))
                .corner_radius(CornerRadius::same(6))
                .stroke(Stroke::new(1.5, Color32::from_rgb(100, 110, 125)))
                .show(ui, |ui| {
                    ui.set_width(popup_w - 20.0);
                    draw_popup_body(ui, draft, &mut action, &mut close_popup);
                });
        });

    if let Some(MapAction::AddPin { color, .. }) = &action {
        state.last_pin_color = *color;
    }
    state.last_popup_rect = Some(area_resp.response.rect);
    if close_popup {
        state.pin_draft = None;
        state.last_popup_rect = None;
    }
    action
}

fn draw_popup_body(
    ui: &mut egui::Ui,
    draft: &mut PinDraft,
    action: &mut Option<MapAction>,
    close_popup: &mut bool,
) {
    if let Some(place) = &draft.nearby_place {
        ui.label(RichText::new(&place.name).size(13.0).strong().color(Color32::WHITE));
        let loot_label = if place.is_looted { "Unmark Looted" } else { "Mark Looted" };
        if ui.button(loot_label).clicked() {
            *action = Some(MapAction::SetPlaceLooted {
                id: place.id.clone(),
                looted: !place.is_looted,
            });
            *close_popup = true;
        }
        ui.separator();
    }

    ui.label(
        RichText::new("Place Map Pin")
            .size(13.0)
            .strong()
            .color(Color32::from_rgb(230, 235, 240)),
    );

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 0.0);
        for color in game::PinColor::ALL {
            let [r, g, b] = color.rgb();
            let stroke = if draft.color == color {
                Stroke::new(2.0, Color32::WHITE)
            } else {
                Stroke::new(1.0, Color32::from_rgb(40, 44, 50))
            };
            let btn = egui::Button::new("")
                .fill(Color32::from_rgb(r, g, b))
                .stroke(stroke)
                .min_size(vec2(24.0, 20.0));
            if ui.add(btn).on_hover_text(color.label()).clicked() {
                draft.color = color;
            }
        }
    });

    let edit_resp = ui.add(
        egui::TextEdit::singleline(&mut draft.label)
            .char_limit(game::MAX_PIN_LABEL_LEN)
            .desired_width(ui.available_width())
            .hint_text("Short label (optional)"),
    );
    if draft.just_opened {
        edit_resp.request_focus();
        draft.just_opened = false;
    }

    let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter))
        && (edit_resp.has_focus() || edit_resp.lost_focus());

    ui.horizontal(|ui| {
        if ui.button("Place Pin").clicked() || enter_pressed {
            *action = Some(MapAction::AddPin {
                position: draft.world_pos,
                color: draft.color,
                label: game::sanitize_pin_label(&draft.label),
            });
            *close_popup = true;
        }
        if ui.button("Cancel").clicked() {
            *close_popup = true;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_test_pin_finds_nearest_within_radius() {
        let mut pins = game::MapPinsState::new();
        let id1 = pins.add_pin(Vec2::new(0.0, 0.0), game::PinColor::Red, "One");
        let id2 = pins.add_pin(Vec2::new(10.0, 0.0), game::PinColor::Blue, "Two");

        let view_size = Vec2::new(800.0, 600.0);
        let centre = Vec2::ZERO;
        let scale = 1.0;
        let s1 = game::world_to_screen(Vec2::new(0.0, 0.0), centre, scale, view_size);
        let s2 = game::world_to_screen(Vec2::new(10.0, 0.0), centre, scale, view_size);

        assert_eq!(
            hit_test_pin(&pins.pins, s1 + Vec2::new(2.0, 0.0), centre, scale, view_size, PIN_HIT_PIXELS),
            Some(id1)
        );
        assert_eq!(
            hit_test_pin(&pins.pins, s2 - Vec2::new(1.0, 0.0), centre, scale, view_size, PIN_HIT_PIXELS),
            Some(id2)
        );
        assert_eq!(
            hit_test_pin(&pins.pins, s1 + Vec2::new(50.0, 0.0), centre, scale, view_size, PIN_HIT_PIXELS),
            None
        );
    }

    #[test]
    fn building_looted_combines_auto_and_manual_marks() {
        let b = game::MapBuilding::new("poi_1", "cabin", Vec2::ZERO, false);
        let mut pins = game::MapPinsState::new();
        assert!(!is_building_looted(&b, &pins));

        pins.set_looted("poi_1", true);
        assert!(is_building_looted(&b, &pins));
    }

    #[test]
    fn building_display_name_covers_known_types() {
        assert_eq!(building_display_name("gas_station"), "Gas Station");
        assert_eq!(building_display_name("watchtower"), "Watchtower");
        assert_eq!(building_display_name("other"), "Building");
    }
}
