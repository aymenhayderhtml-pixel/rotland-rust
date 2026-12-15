//! egui 0.37 rendering for the Bag (inventory) tab in the player hub.

use engine::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, FontId, Grid,
    Rect, RichText, Sense, Stroke,
};
use game::{ItemStack, DEFAULT_SLOT_COUNT, HOTBAR_SIZE};


use super::draw_crafting::draw_crafting_subpanel;
use super::action::HubAction;
use super::draw::parse_hex_color;
use super::draw_bag_details::draw_details_panel;
use super::state::HubUiState;
use super::view::HubView;

pub const OVERWEIGHT_RATIO: f32 = 0.9;
pub const OVERWEIGHT_COLOR: Color32 = Color32::from_rgb(255, 89, 89);
pub const NORMAL_WEIGHT_COLOR: Color32 = Color32::from_rgb(217, 217, 217);

pub const SLOT_SIZE: f32 = 56.0;
pub const GRID_COLUMNS: usize = 6;

/// Draws the Bag tab: 6x4 slot grid, crafting list below, details panel on the right.
pub fn draw_bag(
    ui: &mut egui::Ui,
    state: &mut HubUiState,
    view: &HubView,
    icons: &mut crate::hud::IconCache,
) -> Option<HubAction> {
    let mut action = None;

    // --- Header: Title and Weight ---
    ui.horizontal(|ui| {
        ui.label(RichText::new("Bag").size(18.0).strong().color(Color32::WHITE));

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(inv) = view.inventory {
                let (total, max) = match view.carry {
                    Some(carry) => (carry.total_kg, carry.limit_kg),
                    None => (inv.total_weight(), inv.max_weight()),
                };
                let is_over = total > max * OVERWEIGHT_RATIO;
                let color = if is_over { OVERWEIGHT_COLOR } else { NORMAL_WEIGHT_COLOR };
                ui.label(
                    RichText::new(crate::hud::weight::weight_text(total, max))
                        .size(15.0)
                        .strong()
                        .color(color),
                );
            }
        });
    });

    ui.add_space(6.0);
    // V10 P5: sort / quick-stack / search / loadouts
    if let Some(act) = super::draw_bag_toolbar::draw_bag_toolbar(ui, state) {
        action = Some(act);
    }
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(6.0);

    // --- Main layout: Left (Grid + Crafting) and Right (Details) ---
    ui.horizontal(|ui| {
        // Left Column (Grid + Crafting list)
        ui.vertical(|ui| {
            ui.set_width(380.0);

            // 6x4 Slots Grid
            let grid_action = draw_slot_grid(ui, state, view, icons);
            if let Some(act) = grid_action {
                action = Some(act);
            }

            ui.add_space(8.0);
            // V10 S2: the seven worn clothing layers (click to take one off)
            if let Some(act) = super::draw_wearing::draw_wearing(ui, view) {
                action = Some(act);
            }

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);

            // Crafting List under grid
            let craft_action = draw_crafting_subpanel(ui, view);
            if let Some(act) = craft_action {
                action = Some(act);
            }
        });

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(12.0);

        // Right Column: Details Panel
        ui.vertical(|ui| {
            ui.set_width(300.0);
            let selected_stack = view.inventory.and_then(|iv| iv.slot(state.selected_slot())).filter(|s| {
                let name = view.item_def(&s.item_id).map_or("", |d| d.name.as_str());
                super::bag_tools::matches_search(&state.bag_search, name, &s.item_id)
            });
            let detail_icon = selected_stack.and_then(|s| {
                let def = view.item_def(&s.item_id);
                let label = def.map(|d| d.hotbar_label()).unwrap_or(&s.item_id);
                icons.icon_or_label(ui.ctx(), Some(&s.item_id), label)
            });
            let details_action = draw_details_panel(ui, state, view, detail_icon);
            if let Some(act) = details_action {
                action = Some(act);
            }
        });
    });

    action
}

fn draw_slot_grid(
    ui: &mut egui::Ui,
    state: &mut HubUiState,
    view: &HubView,
    icons: &mut crate::hud::IconCache,
) -> Option<HubAction> {
    let mut action = None;
    let inv = view.inventory;
    let slot_count = inv.map(|i| i.slot_count()).unwrap_or(DEFAULT_SLOT_COUNT);

    Grid::new("bag_slot_grid")
        .spacing(vec2(6.0, 6.0))
        .show(ui, |ui| {
            for i in 0..slot_count {
                let stack = inv.and_then(|iv| iv.slot(i));
                let is_equipped = stack.is_some_and(|s| view.is_in_hand(&s.item_id));
                let is_selected = state.selected_slot() == i;
                let is_hotbar = i < HOTBAR_SIZE;

                let (rect, response) = ui.allocate_exact_size(
                    vec2(SLOT_SIZE, SLOT_SIZE),
                    Sense::click_and_drag(),
                );

                // Painter drawing
                let painter = ui.painter();
                draw_slot_background(painter, rect, is_selected, is_equipped, is_hotbar);
                if is_hotbar {
                    draw_hotbar_key(painter, rect, i);
                }
                let mut visible = true;
                if let Some(s) = stack {
                    // V10 P5/P3 RH: the search box filters the grid (hidden slots stay empty and inert)
                    let name = view.item_def(&s.item_id).map_or("", |d| d.name.as_str());
                    visible = super::bag_tools::matches_search(&state.bag_search, name, &s.item_id);
                    if visible {
                        draw_slot_contents(painter, ui.ctx(), rect, s, view, icons);
                    }
                }

                // Clicks and Drag
                if visible
                    && let Some(act) = handle_slot_interaction(&response, state, view, stack, i)
                {
                    action = Some(act);
                }

                if (i + 1) % GRID_COLUMNS == 0 {
                    ui.end_row();
                }
            }
            // V10 S5: quick pouch slots from the worn rig (extra hotbar-like slots in the bag).
            let quick = view.carry.map_or(0, |carry| carry.quick_slots);
            for pouch in 0..quick {
                let (rect, _response) = ui.allocate_exact_size(
                    vec2(SLOT_SIZE, SLOT_SIZE),
                    Sense::hover(),
                );
                draw_pouch_slot(ui.painter(), rect, pouch + 1);
                if (slot_count + pouch) % GRID_COLUMNS == GRID_COLUMNS - 1 {
                    ui.end_row();
                }
            }
        });

    action
}

/// An empty quick pouch slot of the rig, marked "P1".."P4".
fn draw_pouch_slot(painter: &egui::Painter, rect: Rect, number: usize) {
    let color = Color32::from_rgb(180, 150, 90); // new: DECISIONS 2026-12-10 (pouch tint; lead default)
    painter.rect(
        rect,
        CornerRadius::same(4),
        Color32::from_rgba_unmultiplied(26, 26, 26, 220),
        Stroke::new(1.0, color),
        engine::egui::StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        format!("P{number}"),
        FontId::proportional(10.0),
        color,
    );
}

/// Paints the slot background and its selection / equipped / hotbar border.
fn draw_slot_background(
    painter: &egui::Painter,
    rect: Rect,
    is_selected: bool,
    is_equipped: bool,
    is_hotbar: bool,
) {
    let bg_color = Color32::from_rgba_unmultiplied(26, 26, 26, 220); // // godot: HotbarBar.cs:32

    if is_selected && is_equipped {
        // Both in hand and selected: yellow outer border + white inner border (issue 007)
        painter.rect(
            rect,
            CornerRadius::same(4),
            bg_color,
            Stroke::new(2.0, Color32::from_rgb(255, 217, 51)), // // godot: HotbarBar.cs:35
            engine::egui::StrokeKind::Inside,
        );
        painter.rect_stroke(
            rect.shrink(2.0), // // new: DECISIONS 2026-11-21
            CornerRadius::same(2),
            Stroke::new(2.0, Color32::WHITE), // // new: DECISIONS 2026-11-21
            engine::egui::StrokeKind::Inside,
        );
    } else {
        let (border_color, border_width) = if is_selected {
            (Color32::WHITE, 3.0) // // new: DECISIONS 2026-11-21
        } else if is_equipped {
            (Color32::from_rgb(255, 217, 51), 2.0) // // godot: HotbarBar.cs:35
        } else if is_hotbar {
            (Color32::from_rgb(140, 179, 217), 2.0) // // new: DECISIONS 2026-11-21
        } else {
            (Color32::from_rgb(89, 89, 89), 1.0) // // godot: HotbarBar.cs:33
        };

        painter.rect(
            rect,
            CornerRadius::same(4),
            bg_color,
            Stroke::new(border_width, border_color),
            engine::egui::StrokeKind::Inside,
        );
    }
}

/// Hotbar key number top-left (1..6).
fn draw_hotbar_key(painter: &egui::Painter, rect: Rect, i: usize) {
    painter.text(
        pos2(rect.min.x + 4.0, rect.min.y + 2.0),
        Align2::LEFT_TOP,
        (i + 1).to_string(),
        FontId::proportional(11.0),
        Color32::from_rgb(180, 180, 180),
    );
}

/// Paints the item icon (or fallback swatch), stack count and short name.
fn draw_slot_contents(
    painter: &egui::Painter,
    ctx: &egui::Context,
    rect: Rect,
    s: &ItemStack,
    view: &HubView,
    icons: &mut crate::hud::IconCache,
) {
    let def = view.item_def(&s.item_id);
    let label = def.map(|d| d.hotbar_label()).unwrap_or(&s.item_id);
    let texture_id = icons.icon_or_label(ctx, Some(&s.item_id), label);

    if let Some(tid) = texture_id {
        // Draw item icon picture: 44x34 at offset (6, 4) (issue 006)
        let icon_rect = Rect::from_min_size(
            pos2(rect.min.x + 6.0, rect.min.y + 4.0), // // new: DECISIONS 2026-11-21
            vec2(44.0, 34.0),                          // // godot: HotbarBar.cs:64
        );
        painter.image(
            tid,
            icon_rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        // Fallback swatch rectangle
        let color_hex = def.map(|d| d.color.as_str()).unwrap_or("#888888");
        let swatch_color = parse_hex_color(color_hex);
        let swatch_rect = Rect::from_center_size(
            pos2(rect.center().x, rect.center().y - 2.0),
            vec2(26.0, 16.0),
        );
        painter.rect_filled(swatch_rect, CornerRadius::same(2), swatch_color);
    }

    // Count top-right if > 1
    if s.count > 1 {
        painter.text(
            pos2(rect.max.x - 4.0, rect.min.y + 2.0),
            Align2::RIGHT_TOP,
            s.count.to_string(),
            FontId::proportional(11.0),
            Color32::WHITE,
        );
    }

    // Item short name at bottom
    let display_label = if label.len() > 7 { &label[..7] } else { label };
    painter.text(
        pos2(rect.center().x, rect.max.y - 3.0),
        Align2::CENTER_BOTTOM,
        display_label,
        FontId::proportional(10.0),
        Color32::WHITE,
    );
}

/// Handles clicks, right-clicks and drag starts on one slot.
fn handle_slot_interaction(
    response: &egui::Response,
    state: &mut HubUiState,
    view: &HubView,
    stack: Option<&ItemStack>,
    i: usize,
) -> Option<HubAction> {
    let mut action = None;

    if response.clicked() {
        if state.is_dragging() {
            if let Some((from, to)) = state.drop_drag(i) {
                action = Some(HubAction::MoveSlot { from, to });
            }
        } else {
            state.select_slot(i);
        }
    } else if response.secondary_clicked() {
        state.select_slot(i);
        if let Some(s) = stack {
            let is_weapon = view.item_def(&s.item_id).is_some_and(|d| d.is_weapon());
            if is_weapon {
                action = Some(HubAction::EquipItem { slot: i });
            } else {
                action = Some(HubAction::UseItem { slot: i });
            }
        }
    }

    if response.drag_started() {
        state.start_drag(i);
    }

    action
}

