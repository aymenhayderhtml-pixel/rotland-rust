//! The worn clothing strip under the bag grid (V10 S2): seven layers, click one to take it off.

use engine::egui::{self, Button, Color32, RichText};
use game::clothing::ClothingSlot;

use super::action::HubAction;
use super::view::HubView;

/// Draws the seven worn layers and the warmth they give. Returns an action when a
/// worn layer is clicked (take it off into the bag).
pub fn draw_wearing(ui: &mut egui::Ui, view: &HubView) -> Option<HubAction> {
    let (Some(state), Some(cfg)) = (view.clothing, view.clothing_cfg) else {
        return None;
    };
    let mut action = None;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Wearing").size(13.0).strong().color(Color32::WHITE));
        // Rounds -0.3 to 0 so the label never reads "warmth -0"
        let warmth = state.warmth_points(cfg);
        let warmth = if warmth.abs() < 0.5 { 0.0 } else { warmth };
        ui.label(
            RichText::new(format!("warmth {warmth:.0}"))
                .size(11.0)
                .color(Color32::from_rgb(150, 190, 220)),
        );
    });
    ui.horizontal_wrapped(|ui| {
        for slot in ClothingSlot::ALL {
            let worn = state.worn(slot);
            let name = worn.map_or("-", |id| view.item_name(id));
            let wet = state.wetness(slot);
            let text = if wet > 0.05 {
                format!("{}: {name} ({:.0}% wet)", slot.name(), wet * 100.0)
            } else {
                format!("{}: {name}", slot.name())
            };
            let button = ui.add_enabled(worn.is_some(), Button::new(RichText::new(text).size(11.0)));
            if button.clicked() {
                action = Some(HubAction::UnequipClothing {
                    slot: slot.id().to_string(),
                });
            }
        }
    });
    action
}
