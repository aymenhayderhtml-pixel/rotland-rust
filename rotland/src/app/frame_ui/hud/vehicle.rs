//! The car dashboard and motor boat readout for the play HUD.

use crate::app::state::{ActorsState, UiState};
use crate::hud;

/// Fills the driving dashboard and the motor boat readout.
pub(super) fn fill_hud_vehicle(state: &mut hud::HudState, actors: &ActorsState, ui: &mut UiState) {
    // Driving dashboard: shown bottom-right while a car is driven
    if let Some(car) = actors.riding.car_id().and(actors.cars.as_ref()).and_then(|c| c.driven_car()) {
        let is_empty = car.tank.is_empty();
        if is_empty && !ui.hud.car_out_of_fuel_notified {
            ui.hud.notify("Car out of fuel", hud::NotificationKind::Warning);
            ui.hud.car_out_of_fuel_notified = true;
        } else if !is_empty {
            ui.hud.car_out_of_fuel_notified = false;
        }
        state.vehicle = Some(hud::VehicleHudInfo {
            speed_kmh: car.speed_kmh(),
            forward_speed: car.forward_speed(),
            rpm: car.engine_rpm,
            fuel_litres: car.tank.litres(),
            fuel_fraction: car.tank.fraction(),
            health: car.condition.current(),
            max_health: car.condition.max(),
            lights_on: car.lights_on,
            handbrake: car.controls.handbrake,
            is_wrecked: car.condition.is_wrecked(),
            is_empty,
            is_flipped: car.body.is_flipped(),
            camera_label: actors.car_camera.mode().label(),
        });
        state.key_labels.key_help = Some(
            "[W/S] Drive [A/D] Steer [Space] Brake [L] Lights [H] Horn [V] Cam [E] Exit".to_string(),
        );
    }
    // Motorbike dashboard (V1): the same card, no lights or handbrake pills
    if let Some(id) = actors.riding.bike_id()
        && let Some(bike) = actors.bikes.as_ref().and_then(|b| b.get(id))
    {
        let is_empty = bike.tank.is_empty();
        if is_empty && !ui.hud.car_out_of_fuel_notified {
            ui.hud.notify("Bike out of fuel", hud::NotificationKind::Warning);
            ui.hud.car_out_of_fuel_notified = true;
        } else if !is_empty {
            ui.hud.car_out_of_fuel_notified = false;
        }
        state.vehicle = Some(hud::VehicleHudInfo {
            speed_kmh: bike.speed_kmh(),
            forward_speed: bike.speed(),
            rpm: 0.0,
            fuel_litres: bike.tank.litres(),
            fuel_fraction: bike.tank.fraction(),
            health: bike.condition.current(),
            max_health: bike.condition.max(),
            lights_on: false,
            handbrake: false,
            is_wrecked: bike.condition.is_wrecked(),
            is_empty,
            is_flipped: false,
            camera_label: actors.car_camera.mode().label(),
        });
        state.key_labels.key_help = Some(
            "[W/S] Throttle [A/D] Steer [Space] Brake [V] Cam [E] Get off".to_string(),
        );
    }
    // Motor boat readout and notices: only while seated in the motor boat (R50-06b2)
    if actors.riding.boat_id() == Some(game::boats::MOTOR_BOAT_ID)
        && let Some(bw) = actors.boats.as_ref()
    {
        let info = crate::boat_world::motor_hud::motor_hud_info(bw);
        let kb = ui.menus.as_ref().map(|m| m.keys.clone()).unwrap_or_default();
        let keys = crate::boat_world::motor_hud::motor_key_names(&kb);
        for notice in hud::motor_notices(&info, &mut ui.hud.motor_notices, &keys) {
            ui.hud.notify(notice.text, hud::NotificationKind::Warning);
        }
        state.key_labels.key_help = Some(crate::boat_world::motor_hud::motor_key_help(&keys));
        state.motor_boat = Some(info);
    }
}
