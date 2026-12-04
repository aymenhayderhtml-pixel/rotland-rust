//! Configuration for camp nights loaded from `data/camp_nights.json`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Fast-forward timing and damage multipliers used during `--camp-night=` test runs.
/// `wall_damage_mult` applies to siege and breach nights only; probes use `probe_wall_damage_mult`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CampNightsTestMode {
    pub attack_delay_sec: f32,
    pub spawn_dist_m: f32,
    pub wall_damage_mult: f32,
    pub probe_wall_damage_mult: f32,
}

impl Default for CampNightsTestMode {
    fn default() -> Self {
        Self {
            attack_delay_sec: 3.0,  // data: camp_nights.json testMode.attackDelaySec
            spawn_dist_m: 30.0,     // data: camp_nights.json testMode.spawnDistM
            wall_damage_mult: 10.0, // data: camp_nights.json testMode.wallDamageMult
            probe_wall_damage_mult: 1.0, // data: camp_nights.json testMode.probeWallDamageMult
        }
    }
}

/// Tuning loaded from `data/camp_nights.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CampNightsConfig {
    pub siege_every_nights: i32,
    pub warning_hours: f32,
    pub attack_delay_sec: f32,
    pub probe_size: usize,
    pub siege_size: usize,
    pub siege_brutes: usize,
    pub spawn_dist_m: f32,
    pub near_camp_m: f32,
    pub wall_reach_m: f32,
    pub attack_spot_out_m: f32,
    pub max_wall_attackers: usize,
    pub wall_dps: HashMap<String, f32>,
    pub default_wall_dps: f32,
    pub away_siege_wall_damage_frac: f32,
    pub guard_post_inset_m: f32,
    pub repair_per_press: u32,
    pub repair_reach_m: f32,
    pub repair_order: Vec<String>,
    pub damaged_below_frac: f32,
    /// Probes: each attacker bangs the wall once (one Bang), then gives up for the night.
    pub probe_bangs_once: bool,
    pub test_mode: CampNightsTestMode,
}

impl Default for CampNightsConfig {
    fn default() -> Self {
        let wall_dps = HashMap::from([
            ("walker".to_string(), 1.0),   // data: camp_nights.json wallDps
            ("runner".to_string(), 0.8),   // data: camp_nights.json wallDps
            ("crawler".to_string(), 0.5),  // data: camp_nights.json wallDps
            ("screamer".to_string(), 0.4), // data: camp_nights.json wallDps
            ("brute".to_string(), 8.0),    // data: camp_nights.json wallDps
            ("frozen".to_string(), 1.0),   // data: camp_nights.json wallDps
            ("husk".to_string(), 0.6),     // data: camp_nights.json wallDps
            ("bloater".to_string(), 1.0),  // data: camp_nights.json wallDps
        ]);
        Self {
            siege_every_nights: 5,           // data: camp_nights.json siegeEveryNights
            warning_hours: 24.0,             // data: camp_nights.json warningHours
            attack_delay_sec: 30.0,          // data: camp_nights.json attackDelaySec
            probe_size: 6,                   // data: camp_nights.json probeSize
            siege_size: 20,                  // data: camp_nights.json siegeSize
            siege_brutes: 2,                 // data: camp_nights.json siegeBrutes
            spawn_dist_m: 60.0,              // data: camp_nights.json spawnDistM
            near_camp_m: 150.0,              // data: camp_nights.json nearCampM
            wall_reach_m: 3.0,               // data: camp_nights.json wallReachM
            attack_spot_out_m: 1.2,          // data: camp_nights.json attackSpotOutM
            max_wall_attackers: 24,          // data: camp_nights.json maxWallAttackers
            wall_dps,
            default_wall_dps: 0.8,           // data: camp_nights.json defaultWallDps
            away_siege_wall_damage_frac: 0.5, // data: camp_nights.json awaySiegeWallDamageFrac
            guard_post_inset_m: 3.0,         // data: camp_nights.json guardPostInsetM
            repair_per_press: 5,             // data: camp_nights.json repairPerPress
            repair_reach_m: 3.0,             // data: camp_nights.json repairReachM
            repair_order: vec![
                "wood".to_string(),          // data: camp_nights.json repairOrder
                "scrap_metal".to_string(),   // data: camp_nights.json repairOrder
            ],
            damaged_below_frac: 0.5,         // data: camp_nights.json damagedBelowFrac
            probe_bangs_once: true,          // data: camp_nights.json probeBangsOnce
            test_mode: CampNightsTestMode::default(),
        }
    }
}

impl CampNightsConfig {
    /// Parses camp-nights configuration from JSON text.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// Loads camp-nights configuration from `data/camp_nights.json`.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/camp_nights.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&text)
            .map_err(|e| format!("failed to parse {}: {e}", path.display()))
    }

    /// Wall damage per second for a zombie kind, clamped at 0 or above.
    pub fn wall_dps_for(&self, kind: &str) -> f32 {
        self.wall_dps
            .get(kind)
            .copied()
            .unwrap_or(self.default_wall_dps)
            .max(0.0)
    }
}
