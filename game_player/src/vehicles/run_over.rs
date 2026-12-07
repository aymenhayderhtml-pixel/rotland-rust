use std::collections::HashMap;
use glam::{Quat, Vec3};

use game_core::damage::DamageInfo;
use crate::vehicles::config::VehicleConfigData;

// godot: Vehicles/CarRunOver.cs:16
const COOLDOWN_FRAMES: u64 = 60;

/// Hits targets in the car's path (port of scripts/Vehicles/CarRunOver.cs).
#[derive(Clone, Debug, Default)]
pub struct CarRunOver {
    pub(crate) hits: u32,
    frame: u64,
    last_hit_frame: HashMap<u64, u64>,
}

impl CarRunOver {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn hits(&self) -> u32 {
        self.hits
    }

    /// Checks targets against the car's path, returning hits (entity_id, damage_info, knockback).
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        car_pos: Vec3,
        car_rot: Quat,
        speed_kmh: f32,
        is_active: bool,
        is_wrecked: bool,
        cfg: &VehicleConfigData,
        targets: &[(u64, Vec3)],
    ) -> Vec<(u64, DamageInfo, Vec3)> {
        self.frame += 1;
        if !is_active || is_wrecked || speed_kmh < cfg.run_over_min_kmh {
            return Vec::new();
        }

        let inv_rot = car_rot.inverse();
        let mut results = Vec::new();

        for &(id, target_pos) in targets {
            let local = inv_rot * (target_pos - car_pos);
            let in_path = local.x.abs() <= cfg.hit_half_width
                && local.z >= -cfg.hit_front
                && local.z <= cfg.hit_back;

            if !in_path || self.recent(id) {
                continue;
            }

            self.last_hit_frame.insert(id, self.frame);
            self.hits += 1;

            let mut away = target_pos - car_pos;
            away.y = 0.0;
            let away = if away.length_squared() < 1e-4 {
                car_rot * -Vec3::Z
            } else {
                away.normalize()
            };
            // Knockback scales with speed, preserving the old minimums
            let kb_speed = cfg.run_over_knockback_mps.max(speed_kmh * cfg.run_over_knockback_per_kmh);
            let kb_up = (cfg.run_over_knock_up_base + speed_kmh * cfg.run_over_knock_up_per_kmh)
                .min(cfg.run_over_knock_up_max);
            let knockback = away * kb_speed + Vec3::Y * kb_up;
            let damage_amount = speed_kmh * cfg.run_over_damage_per_kmh;

            let info = DamageInfo {
                amount: damage_amount,
                source: None,
                hit_point: target_pos,
                direction: away,
                damage_type: "car".to_string(),
                headshot: false,
                leg_hit: false,
            };

            results.push((id, info, knockback));
        }

        self.prune();
        results
    }

    fn recent(&self, id: u64) -> bool {
        self.last_hit_frame
            .get(&id)
            .is_some_and(|&f| self.frame - f < COOLDOWN_FRAMES)
    }

    fn prune(&mut self) {
        // godot: Vehicles/CarRunOver.cs:91
        if self.last_hit_frame.len() < 32 {
            return;
        }
        let current_frame = self.frame;
        self.last_hit_frame
            .retain(|_, &mut f| current_frame - f < COOLDOWN_FRAMES);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_over_knockback_uses_config() {
        let cfg = VehicleConfigData {
            run_over_knockback_mps: 3.0,
            run_over_knockback_per_kmh: 0.25,
            run_over_knock_up_base: 2.0,
            run_over_knock_up_per_kmh: 0.05,
            run_over_knock_up_max: 4.0,
            ..Default::default()
        };

        let mut tracker = CarRunOver::new();
        let targets = [(1u64, Vec3::new(0.0, 0.0, -1.0))];
        // At 60 km/h: horizontal = max(3.0, 60 * 0.25) = 15.0; up = min(2.0 + 60 * 0.05, 4.0) = 4.0
        let hits = tracker.step(Vec3::ZERO, Quat::IDENTITY, 60.0, true, false, &cfg, &targets);
        assert_eq!(hits.len(), 1);
        let kb = hits[0].2;
        assert!((kb.z + 15.0).abs() < 1e-4, "expected -15.0 along -Z, got {}", kb.z);
        assert!((kb.y - 4.0).abs() < 1e-4, "expected 4.0 up, got {}", kb.y);
    }
}
