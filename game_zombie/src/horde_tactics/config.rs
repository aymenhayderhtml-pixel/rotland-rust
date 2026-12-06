//! Configuration for R83 horde tactics and siege learning, loaded from `data/horde_tactics.json`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Runner flanking configuration.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RunnerTacticsConfig {
    pub flank_share: f32,
    pub flank_waypoint_out_m: f32,
    pub waypoint_reach_m: f32,
    pub flank_spread_m: f32,
}

impl Default for RunnerTacticsConfig {
    fn default() -> Self {
        Self {
            flank_share: 0.65,         // data: horde_tactics.json runner.flankShare
            flank_waypoint_out_m: 10.0, // data: horde_tactics.json runner.flankWaypointOutM
            waypoint_reach_m: 3.5,     // data: horde_tactics.json runner.waypointReachM
            flank_spread_m: 4.0,       // data: horde_tactics.json runner.flankSpreadM
        }
    }
}

/// Brute weak-wall targeting configuration.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BruteTacticsConfig {
    pub target_weakest: bool,
    pub route_margin_m: f32,
}

impl Default for BruteTacticsConfig {
    fn default() -> Self {
        Self {
            target_weakest: true,  // data: horde_tactics.json brute.targetWeakest
            route_margin_m: 8.0,   // data: horde_tactics.json brute.routeMarginM
        }
    }
}

/// Crawler low-profile hitbox and guard evasion configuration.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CrawlerTacticsConfig {
    pub hitbox_height_m: f32,
    pub hitbox_radius_m: f32,
    pub head_radius_m: f32,
    pub guard_miss_bonus: f32,
}

impl Default for CrawlerTacticsConfig {
    fn default() -> Self {
        Self {
            hitbox_height_m: 0.42,  // data: horde_tactics.json crawler.hitboxHeightM
            hitbox_radius_m: 0.25,  // data: horde_tactics.json crawler.hitboxRadiusM
            head_radius_m: 0.12,    // data: horde_tactics.json crawler.headRadiusM
            guard_miss_bonus: 0.35, // data: horde_tactics.json crawler.guardMissBonus
        }
    }
}

/// Sector defence weighting for walls, guards, and player base parts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DefenceWeightsConfig {
    pub wall_health_weight: f32,
    pub guard_weight: f32,
    pub tower_guard_weight: f32,
    pub guard_cover_range_m: f32,
    pub base_part_weight: f32,
    pub base_part_range_m: f32,
}

impl Default for DefenceWeightsConfig {
    fn default() -> Self {
        Self {
            wall_health_weight: 1.0,   // data: horde_tactics.json defence.wallHealthWeight
            guard_weight: 1.5,         // data: horde_tactics.json defence.guardWeight
            tower_guard_weight: 2.0,   // data: horde_tactics.json defence.towerGuardWeight
            guard_cover_range_m: 26.0, // data: horde_tactics.json defence.guardCoverRangeM
            base_part_weight: 0.25,    // data: horde_tactics.json defence.basePartWeight
            base_part_range_m: 8.0,    // data: horde_tactics.json defence.basePartRangeM
        }
    }
}

/// Wall pile-up and climbing limits and speeds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PileTacticsConfig {
    pub cluster_radius_m: f32,
    pub wall_band_m: f32,
    pub min_count_to_stack: usize,
    pub max_stack_height_m: f32,
    pub wood_wall_height_m: f32,
    pub metal_wall_height_m: f32,
    pub concrete_wall_height_m: f32,
    pub climb_rate_mps: f32,
    pub fall_rate_mps: f32,
    pub cross_speed_mps: f32,
    pub inside_inset_m: f32,
    pub max_active_climbers: usize,
    pub max_climbers_per_spot: usize,
    pub max_climb_overs_per_siege: usize,
    pub spot_cooldown_sec: f32,
    pub layer_step_m: f32,
}

impl Default for PileTacticsConfig {
    fn default() -> Self {
        Self {
            cluster_radius_m: 2.8,         // data: horde_tactics.json pile.clusterRadiusM
            wall_band_m: 3.5,              // data: horde_tactics.json pile.wallBandM
            min_count_to_stack: 4,         // data: horde_tactics.json pile.minCountToStack
            max_stack_height_m: 3.4,       // data: horde_tactics.json pile.maxStackHeightM
            wood_wall_height_m: 2.6,       // data: horde_tactics.json pile.woodWallHeightM
            metal_wall_height_m: 3.0,      // data: horde_tactics.json pile.metalWallHeightM
            concrete_wall_height_m: 3.2,   // data: horde_tactics.json pile.concreteWallHeightM
            climb_rate_mps: 1.1,           // data: horde_tactics.json pile.climbRateMps
            fall_rate_mps: 4.0,            // data: horde_tactics.json pile.fallRateMps
            cross_speed_mps: 2.4,          // data: horde_tactics.json pile.crossSpeedMps
            inside_inset_m: 1.6,           // data: horde_tactics.json pile.insideInsetM
            max_active_climbers: 4,        // data: horde_tactics.json pile.maxActiveClimbers
            max_climbers_per_spot: 2,      // data: horde_tactics.json pile.maxClimbersPerSpot
            max_climb_overs_per_siege: 6,  // data: horde_tactics.json pile.maxClimbOversPerSiege
            spot_cooldown_sec: 3.0,        // data: horde_tactics.json pile.spotCooldownSec
            layer_step_m: 0.85,            // data: horde_tactics.json pile.layerStepM
        }
    }
}

impl PileTacticsConfig {
    /// Returns the wall climb height (metres) for camp `walls_level` (capped at `max_stack_height_m`).
    pub fn wall_height_for_level(&self, walls_level: u8) -> f32 {
        let h = match walls_level {
            0 => 0.0,
            1 => self.wood_wall_height_m,
            2 => self.metal_wall_height_m,
            _ => self.concrete_wall_height_m,
        };
        h.min(self.max_stack_height_m)
    }
}

/// Siege learning weights and pre-siege hint strings.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LearningTacticsConfig {
    pub focus_share: f32,
    pub max_focus_share: f32,
    pub min_focus_share: f32,
    pub hit_weight: f32,
    pub weakness_weight: f32,
    pub side_decay: f32,
    pub hint_template: String,
    pub side_labels: HashMap<String, String>,
}

impl Default for LearningTacticsConfig {
    fn default() -> Self {
        let side_labels = HashMap::from([
            ("north".to_string(), "north gate".to_string()),
            ("east".to_string(), "east gate".to_string()),
            ("south".to_string(), "south gate".to_string()),
            ("west".to_string(), "west gate".to_string()),
        ]);
        Self {
            focus_share: 0.55,        // data: horde_tactics.json learning.focusShare
            max_focus_share: 0.70,    // data: horde_tactics.json learning.maxFocusShare
            min_focus_share: 0.25,    // data: horde_tactics.json learning.minFocusShare
            hit_weight: 1.0,          // data: horde_tactics.json learning.hitWeight
            weakness_weight: 1.5,     // data: horde_tactics.json learning.weaknessWeight
            side_decay: 0.65,         // data: horde_tactics.json learning.sideDecay
            hint_template: "They are coming from the {side}".to_string(),
            side_labels,
        }
    }
}

impl LearningTacticsConfig {
    /// Clamped share of siege attackers sent from the learned focus side (never 100%).
    pub fn clamped_focus_share(&self) -> f32 {
        // new: DECISIONS 2026-12-06 (hard upper cap < 1.0 so sieges never send 100% from one side)
        let cap = self.max_focus_share.clamp(self.min_focus_share, 0.85);
        self.focus_share.clamp(self.min_focus_share, cap)
    }
}

/// Top-level horde tactics config loaded from `data/horde_tactics.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HordeTacticsConfig {
    pub runner: RunnerTacticsConfig,
    pub brute: BruteTacticsConfig,
    pub crawler: CrawlerTacticsConfig,
    pub defence: DefenceWeightsConfig,
    pub pile: PileTacticsConfig,
    pub learning: LearningTacticsConfig,
}

impl HordeTacticsConfig {
    /// Parses configuration from JSON text.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// Loads `data/horde_tactics.json` from the repository root.
    pub fn load_default() -> Result<Self, String> {
        let path = paths::repo_path("data/horde_tactics.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&text)
            .map_err(|e| format!("failed to parse {}: {e}", path.display()))
    }
}
