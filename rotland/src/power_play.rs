//! Power in the game: the base's generators, solar panels, battery, poles and floodlights.
//!
//! Every power part is an ordinary build-mode part (see `data/build_parts.json`); this module
//! reads the placed parts, steps the grid (`game_camp::power`), burns fuel from the bag, keeps
//! the battery, gives the floodlights their dynamic lights and shows the power line in the
//! prompt. Fuel and battery are saved under the `power` save key.

use std::collections::HashMap;
use std::sync::OnceLock;

use engine::render::SpotLight;
use game::power::{
    lit_floodlights, step, PowerConfigData, PowerFrame, PowerKind, PowerNode, PowerState,
};
use glam::Vec3;

use crate::app::state::PlaySide;

/// Save key for the fuel and battery (`systems.extra`).
pub const POWER_SAVE_ID: &str = "power";

/// `data/power.json`, read once. None (no power) if the file is broken; the game still runs.
fn config() -> Option<&'static PowerConfigData> {
    static CFG: OnceLock<Option<PowerConfigData>> = OnceLock::new();
    CFG.get_or_init(|| match PowerConfigData::from_repo() {
        Ok(cfg) => Some(cfg),
        Err(e) => {
            eprintln!("power off: {e}");
            None
        }
    })
    .as_ref()
}

/// The base's power state kept between frames and in saves.
#[derive(Default)]
pub struct PowerPlay {
    pub state: PowerState,
    /// Last frame's result (HUD line, lit floodlights).
    pub frame: PowerFrame,
    /// Lights for this frame, at most `maxFloodlights` (filled into free lamp slots).
    pub lights: Vec<SpotLight>,
    /// The "generator is empty" notice was shown.
    warned: bool,
}

impl PowerPlay {
    /// Saves the fuel left per generator and the battery charge.
    pub fn to_save(&self) -> serde_json::Value {
        let fuel: Vec<serde_json::Value> = self
            .state
            .fuel_seconds
            .iter()
            .map(|(id, secs)| serde_json::json!([id, secs]))
            .collect();
        serde_json::json!({ "battery": self.state.battery, "fuel": fuel })
    }

    /// Reads what `to_save` wrote; a missing or broken value keeps the battery empty.
    pub fn restore(&mut self, value: &serde_json::Value) {
        self.state.battery = value.get("battery").and_then(|b| b.as_f64()).unwrap_or(0.0) as f32;
        self.state.fuel_seconds.clear();
        if let Some(list) = value.get("fuel").and_then(|f| f.as_array()) {
            for pair in list {
                if let (Some(id), Some(secs)) = (
                    pair.get(0).and_then(|i| i.as_u64()),
                    pair.get(1).and_then(|s| s.as_f64()),
                ) {
                    self.state.fuel_seconds.insert(id as u32, secs as f32);
                }
            }
        }
    }
}

/// Once a frame: step the grid, refuel generators from the bag, light the floodlights,
/// and show the power line when the player stands near a power part.
pub fn update(dt: f32, play: &mut PlaySide, player: Vec3) {
    let Some(cfg) = config() else {
        return;
    };
    let day = world::daynight::day_factor(play.hour);
    let is_night = day < cfg.night_day_factor;
    let nodes: Vec<PowerNode> = play
        .build_mode
        .base
        .parts
        .iter()
        .filter_map(|p| cfg.part_kind(&p.part).map(|kind| PowerNode::new(p.id, kind, p.position)))
        .collect();

    // Fuel left for parts that no longer exist is dropped.
    let live: std::collections::HashSet<u32> = nodes.iter().map(|n| n.id).collect();
    play.power.state.fuel_seconds.retain(|id, _| live.contains(id));

    let frame = step(&nodes, &mut play.power.state, cfg, is_night, day, dt);
    // Refuel an empty generator (one fuel item) only while the grid wants power.
    if is_night && (frame.deficit_w > 0.0 || !frame.powered.is_empty()) {
        let empty: Vec<u32> = nodes
            .iter()
            .filter(|n| n.kind == PowerKind::Generator)
            .filter(|n| play.power.state.fuel_seconds.get(&n.id).copied().unwrap_or(0.0) <= 0.0)
            .map(|n| n.id)
            .collect();
        if let Some(ps) = play.play.as_mut() {
            for id in empty {
                if ps.inventory.remove(&cfg.generator.fuel_item, 1) {
                    play.power.state.fuel_seconds.insert(id, cfg.generator.fuel_seconds);
                }
            }
        }
    }
    play.power.lights = floodlight_lights(&frame, &nodes, cfg);
    play.power.frame = frame;

    // Prompt: the nearest power part within reach shows what the grid makes and spends.
    let nearest = nodes
        .iter()
        .map(|n| n.pos.distance(player))
        .fold(f32::INFINITY, f32::min);
    if let Some(ps) = play.play.as_mut() {
        if nearest <= cfg.prompt_range_m {
            if !ps.has_prompt() {
                ps.set_prompt(power_text(&play.power.frame, &play.power.state, cfg));
            }
            // A generator part exists and the lights still want more: it is out of fuel.
            let starving = play.power.frame.deficit_w > 0.0
                && nodes.iter().any(|n| n.kind == PowerKind::Generator);
            if starving && !play.power.warned {
                ps.show_toast(format!("Generator needs {}", cfg.generator.fuel_item));
                play.power.warned = true;
            } else if !starving {
                play.power.warned = false;
            }
        } else {
            play.power.warned = false;
        }
    }
}

/// "Power: 120 W in / 60 W out  battery 80%" for the prompt.
fn power_text(frame: &PowerFrame, state: &PowerState, cfg: &PowerConfigData) -> String {
    let charge = if cfg.battery.capacity > 0.0 {
        (state.battery / cfg.battery.capacity).clamp(0.0, 1.0)
    } else {
        0.0
    };
    format!(
        "Power: {:.0} W in / {:.0} W out  battery {:.0}%",
        frame.input_w.max(0.0),
        frame.output_w,
        charge * 100.0
    )
}

/// One light per powered floodlight, capped by the dynamic light budget in the data.
fn floodlight_lights(frame: &PowerFrame, nodes: &[PowerNode], cfg: &PowerConfigData) -> Vec<SpotLight> {
    let by_id: HashMap<u32, Vec3> = nodes
        .iter()
        .filter(|n| n.kind == PowerKind::Floodlight)
        .map(|n| (n.id, n.pos))
        .collect();
    lit_floodlights(&frame.powered, cfg)
        .into_iter()
        .filter_map(|id| {
            let base = *by_id.get(&id)?;
            Some(SpotLight {
                position: base + Vec3::Y * cfg.floodlight.height_m,
                direction: Vec3::NEG_Y,
                range: cfg.floodlight.range_m,
                // new: DECISIONS 2026-12-09 (180 degrees = omni: the small-light shader treats it so)
                angle_deg: 180.0,
                color: Vec3::from_array(cfg.floodlight.color),
                energy: cfg.floodlight.energy,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_roundtrip_keeps_battery_and_fuel() {
        let power = PowerPlay {
            state: PowerState { battery: 1234.5, fuel_seconds: [(7, 42.0)].into_iter().collect() },
            ..Default::default()
        };
        let saved = power.to_save();
        let mut loaded = PowerPlay::default();
        loaded.restore(&saved);
        assert!((loaded.state.battery - 1234.5).abs() < 0.01);
        assert!((loaded.state.fuel_seconds[&7] - 42.0).abs() < 0.01);
    }

    #[test]
    fn broken_save_keeps_an_empty_battery() {
        let mut power = PowerPlay {
            state: PowerState { battery: 99.0, ..Default::default() },
            ..Default::default()
        };
        power.restore(&serde_json::json!({ "battery": "x", "fuel": 3 }));
        assert_eq!(power.state.battery, 0.0);
        assert!(power.state.fuel_seconds.is_empty());
    }
}
