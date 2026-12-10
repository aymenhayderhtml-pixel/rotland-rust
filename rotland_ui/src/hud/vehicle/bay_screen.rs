//! Vehicle bay screen (V10 W6 V2): the V3 hood inspect panel grown into a small garage list.
//!
//! The game fills a [`VehicleBayView`] with the car's wear parts and bolt-on armor rows, and
//! this draws them with keyboard and mouse and returns what the player picked.

use engine::egui::{
    self, Align2, Color32, CornerRadius, Frame, Id, Margin, Order, RichText, Stroke, Vec2,
};

use super::part_colour;

/// One row in the bay: a wear part or an armor piece.
#[derive(Clone, Debug, PartialEq)]
pub struct BayRow {
    /// Stable row id, such as `part:engine` or `armor:bullbar`.
    pub id: String,
    /// Name the row shows.
    pub name: String,
    /// Short state text: `OK`, `LOW`, `FITTED`, `IN BAG`, ...
    pub state: String,
    /// Bar fill 0..1 for wear parts; `None` draws no bar.
    pub fraction: Option<f32>,
    /// What the action key would do, such as `Fit armor_bullbar`.
    pub hint: String,
    /// True when the action key has something to use.
    pub enabled: bool,
}

/// Everything the vehicle bay draws.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VehicleBayView {
    pub title: String,
    /// Hull line in the header, such as `Hull 240 / 450`.
    pub hull: String,
    /// Fuel line in the header, such as `Fuel 32.0 / 60 L`.
    pub fuel: String,
    pub rows: Vec<BayRow>,
    /// Key help under the list.
    pub footer: String,
    /// Last result line (`Fitted bullbar`), drawn on the right.
    pub status: String,
}

/// What the bay returned this frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VehicleBayAction {
    /// Use the row at this index.
    Use(usize),
    /// Close the bay.
    Close,
}

/// Picked row and the last status line, kept while the bay is open.
#[derive(Clone, Debug, Default)]
pub struct VehicleBayUiState {
    pub selected: usize,
    pub status: String,
}

impl VehicleBayUiState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Keeps the picked row inside a list that may have shrunk.
    pub fn clamp(&mut self, rows: usize) {
        self.selected = self.selected.min(rows.saturating_sub(1));
    }
}

/// Draws the centred vehicle bay. Returns `Some` when the player acts or closes it.
pub fn draw_vehicle_bay(
    ctx: &egui::Context,
    state: &mut VehicleBayUiState,
    view: &VehicleBayView,
) -> Option<VehicleBayAction> {
    state.clamp(view.rows.len());
    let mut action = None;

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        return Some(VehicleBayAction::Close);
    }
    if !view.rows.is_empty() {
        let rows = view.rows.len();
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
            state.selected = (state.selected + 1) % rows;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
            state.selected = (state.selected + rows - 1) % rows;
        }
        let use_key = ctx.input(|i| {
            i.key_pressed(egui::Key::X)
                || i.key_pressed(egui::Key::E)
                || i.key_pressed(egui::Key::Enter)
        });
        if use_key && view.rows[state.selected].enabled {
            action = Some(VehicleBayAction::Use(state.selected));
        }
    }

    draw_backdrop(ctx);

    egui::Area::new(Id::unique("vehicle_bay_content"))
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .order(Order::Foreground)
        .show(ctx, |ui| {
            Frame::NONE
                .fill(Color32::from_rgb(23, 26, 31))
                .inner_margin(Margin::same(14))
                .corner_radius(CornerRadius::same(8))
                .stroke(Stroke::new(2.0, Color32::from_rgb(89, 97, 107)))
                .show(ui, |ui| {
                    ui.set_width(600.0);
                    draw_header(ui, view);
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(6.0);
                    egui::ScrollArea::vertical()
                        .max_height(380.0)
                        .show(ui, |ui| {
                            for (i, row) in view.rows.iter().enumerate() {
                                if draw_row(ui, row, i == state.selected) {
                                    state.selected = i;
                                }
                            }
                        });
                    ui.add_space(6.0);
                    ui.separator();
                    draw_footer(ui, state, view);
                });
        });

    action
}

fn draw_backdrop(ctx: &egui::Context) {
    let screen = ctx.content_rect();
    egui::Area::new(Id::unique("vehicle_bay_background"))
        .fixed_pos(screen.min)
        .order(Order::Foreground)
        .show(ctx, |ui| {
            ui.painter()
                .rect_filled(screen, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 150));
            ui.allocate_rect(screen, egui::Sense::click_and_drag());
        });
}

fn draw_header(ui: &mut egui::Ui, view: &VehicleBayView) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(&view.title).size(18.0).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(&view.fuel)
                    .size(12.0)
                    .color(Color32::from_rgb(224, 176, 58)),
            );
            ui.label(
                RichText::new(&view.hull)
                    .size(12.0)
                    .color(Color32::from_rgb(160, 200, 170)),
            );
        });
    });
}

/// Draws one row. Returns true when it was clicked (the caller selects it).
fn draw_row(ui: &mut egui::Ui, row: &BayRow, selected: bool) -> bool {
    let fill = if selected {
        Color32::from_rgb(48, 54, 62)
    } else {
        Color32::from_rgb(29, 32, 37)
    };
    let border = if selected {
        Color32::from_rgb(128, 138, 150)
    } else {
        Color32::from_rgb(45, 49, 55)
    };
    let text = if row.enabled {
        Color32::from_rgb(226, 229, 233)
    } else {
        Color32::from_rgb(150, 154, 159)
    };
    let response = Frame::NONE
        .fill(fill)
        .inner_margin(Margin::symmetric(8, 5))
        .corner_radius(CornerRadius::same(4))
        .stroke(Stroke::new(1.0, border))
        .show(ui, |ui| {
            ui.set_width(560.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(&row.name).strong().color(text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(&row.state).size(11.0).color(state_colour(row)));
                });
            });
            if let Some(fraction) = row.fraction {
                let width = ui.available_width();
                let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 5.0), egui::Sense::hover());
                let colour = part_colour(fraction);
                ui.painter()
                    .rect_filled(rect, 2.0, Color32::from_rgb(52, 55, 58));
                let mut filled = rect;
                filled.set_width(rect.width() * fraction.clamp(0.0, 1.0));
                ui.painter().rect_filled(filled, 2.0, colour);
            }
            ui.label(
                RichText::new(&row.hint)
                    .size(10.0)
                    .color(Color32::from_rgb(150, 156, 162)),
            );
        })
        .response;
    response.clicked()
}

fn state_colour(row: &BayRow) -> Color32 {
    if let Some(fraction) = row.fraction {
        return part_colour(fraction);
    }
    if row.enabled {
        Color32::from_rgb(120, 200, 140)
    } else {
        Color32::from_rgb(150, 154, 159)
    }
}

fn draw_footer(ui: &mut egui::Ui, state: &VehicleBayUiState, view: &VehicleBayView) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(&view.footer)
                .size(10.0)
                .color(Color32::from_rgb(170, 176, 182)),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let status = if state.status.is_empty() {
                &view.status
            } else {
                &state.status
            };
            ui.label(
                RichText::new(status)
                    .size(10.0)
                    .color(Color32::from_rgb(200, 205, 210)),
            );
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(enabled: bool, fraction: Option<f32>) -> BayRow {
        BayRow {
            id: "armor:bullbar".into(),
            name: "Bullbar".into(),
            state: "IN BAG".into(),
            fraction,
            hint: "Fit armor_bullbar".into(),
            enabled,
        }
    }

    #[test]
    fn clamp_keeps_the_pick_inside_the_list() {
        let mut state = VehicleBayUiState {
            selected: 9,
            ..VehicleBayUiState::new()
        };
        state.clamp(3);
        assert_eq!(state.selected, 2);
        state.clamp(0);
        assert_eq!(state.selected, 0);
    }

    #[test]
    fn row_colour_follows_the_bar_or_the_action() {
        assert_eq!(state_colour(&row(true, Some(0.9))), part_colour(0.9));
        assert_eq!(
            state_colour(&row(true, None)),
            Color32::from_rgb(120, 200, 140)
        );
        assert_eq!(
            state_colour(&row(false, None)),
            Color32::from_rgb(150, 154, 159)
        );
    }

    #[test]
    fn bay_renders_cleanly_with_no_action_by_default() {
        let ctx = egui::Context::default();
        let mut state = VehicleBayUiState::new();
        let view = VehicleBayView {
            title: "Red 4x4".into(),
            hull: "Hull 300 / 300".into(),
            fuel: "Fuel 40.0 / 40 L".into(),
            rows: vec![row(true, Some(1.0)), row(false, None)],
            footer: "[X] fit  [Up/Down] pick  [Esc] close".into(),
            status: String::new(),
        };
        let mut action = None;
        let mut out = ctx.run_pass(egui::RawInput::default(), |ctx| {
            action = draw_vehicle_bay(ctx, &mut state, &view);
        });
        out.textures_delta.clear();
        assert_eq!(action, None);
    }
}
