//! The motor boat's readout data and key names for the HUD (R50-06b2). Rowing boats have none.

use game::KeyBindings;
use rotland_ui::hud::{MotorHudInfo, MotorKeyNames};
use winit::keyboard::KeyCode;

use super::BoatWorld;

/// The readout for the motor boat, from its state. Always Some: the caller only asks while seated.
pub fn motor_hud_info(bw: &BoatWorld) -> MotorHudInfo {
    let s = &bw.motor;
    MotorHudInfo {
        fuel_litres: s.fuel,
        fuel_fraction: (s.fuel / bw.motor_cfg().tank_litres.max(0.001)).clamp(0.0, 1.0),
        health: s.health,
        max_health: bw.motor_cfg().max_health,
        broken: s.engine_broken(),
    }
}

/// The key names for the motor boat's prompts: movement and interact from the player's settings,
/// refuel (F) and repair (T) are fixed keys, as on the car.
pub fn motor_key_names(kb: &KeyBindings) -> MotorKeyNames {
    MotorKeyNames {
        forward: kb.key_name("move_forward"),
        back: kb.key_name("move_back"),
        left: kb.key_name("move_left"),
        right: kb.key_name("move_right"),
        interact: kb.key_name("interact"),
        refuel: fixed_key(KeyCode::KeyF),
        repair: fixed_key(KeyCode::KeyT),
    }
}

/// The key help bar line while seated in the motor boat.
pub fn motor_key_help(k: &MotorKeyNames) -> String {
    format!(
        "[{}/{}] Drive [{}/{}] Steer [{}] Get out",
        k.forward, k.back, k.left, k.right, k.interact
    )
}

fn fixed_key(key: KeyCode) -> String {
    KeyBindings::key_to_godot_code(key, false)
        .map(KeyBindings::describe)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motor_ride_hud_key_names_come_from_the_settings() {
        let kb = KeyBindings::default();
        let k = motor_key_names(&kb);
        assert_eq!(k.forward, kb.key_name("move_forward"));
        assert_eq!(k.refuel, "F");
        assert_eq!(k.repair, "T");
        assert!(!k.interact.is_empty());
        assert!(motor_key_help(&k).contains("Get out"));
    }
}
