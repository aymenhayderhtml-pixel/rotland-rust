//! Opens the vehicle bay with Y next to a parked car, and draws it each frame.
//! G is already the dog key, so the bay uses Y.

use engine::Input;
use engine::egui;
use glam::Vec3;
use winit::keyboard::KeyCode;

use crate::app::state::{ActorsState, PlaySide, UiState};
use game::VehicleArmorConfig;
use rotland_ui::hud::vehicle::{VehicleBayAction, draw_vehicle_bay};

use super::play::{VehicleBayPlay, apply};
use super::view::build_view;

/// The key that opens the bay.
pub const KEY: KeyCode = KeyCode::KeyY;
/// The prompt text shown while a parked car is in reach.
pub const PROMPT: &str = "[Y] Vehicle bay";

/// The id of the car in reach of the player when on foot (not driving or riding).
pub fn car_in_reach(actors: &ActorsState, ppos: Vec3) -> Option<String> {
    let cars = actors.cars.as_ref()?;
    if actors.riding.car_id().is_some() {
        return None;
    }
    let reach = VehicleArmorConfig::shared().fit_reach_m;
    cars.live_cars()
        .filter(|c| c.body.position.distance(ppos) < reach)
        .min_by(|a, b| {
            a.body
                .position
                .distance(ppos)
                .total_cmp(&b.body.position.distance(ppos))
        })
        .map(|c| c.id.clone())
}

/// Y next to a parked car opens its bay (not while another screen is open or the player types).
pub fn on_key(input: &Input, dev_typing: bool, actors: &ActorsState, ui: &mut UiState) {
    if dev_typing || ui.screen_open() || !input.pressed(KEY) {
        return;
    }
    let Some(pose) = actors.player_pose() else {
        return;
    };
    if let Some(id) = car_in_reach(actors, pose.position) {
        ui.vehicle_bay = Some(VehicleBayPlay::new(id));
        ui.cursor_captured = false;
    }
}

/// Draws the open bay, applies the player's pick, and closes it on Esc or the close action.
pub fn draw(ctx: &egui::Context, ui: &mut UiState, actors: &mut ActorsState, play: &mut PlaySide) {
    let (Some(bay), Some(play_state)) = (ui.vehicle_bay.as_mut(), play.play.as_mut()) else {
        return;
    };
    let Some(car) = actors
        .cars
        .as_mut()
        .and_then(|c| c.get_mut(&bay.car_id))
    else {
        ui.vehicle_bay = None;
        ui.cursor_captured = true;
        return;
    };
    let view = build_view(car, &play_state.inventory, VehicleArmorConfig::shared());
    bay.screen.clamp(view.rows.len());
    let Some(action) = draw_vehicle_bay(ctx, &mut bay.screen, &view) else {
        return;
    };
    match action {
        VehicleBayAction::Close => {
            ui.vehicle_bay = None;
            ui.cursor_captured = true;
        }
        VehicleBayAction::Use(row) => {
            apply(bay, car, &mut play_state.inventory, row);
        }
    }
}
