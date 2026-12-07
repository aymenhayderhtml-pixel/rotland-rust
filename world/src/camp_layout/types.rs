//! Type definitions and layout configuration for camp upgrades.

use std::collections::HashMap;
use std::path::Path;
use serde::{Deserialize, Serialize};

/// Upgrade levels for the camp lines (pure values so `world` does not depend on `game`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CampLevels {
    pub walls: u8,
    pub guards: u8,
    pub workshop: u8,
    pub traders: u8,
    #[serde(default)]
    pub gunsmith: u8,
}

/// One tower corner position and local orientation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TowerCorner {
    pub x: f32,
    pub z: f32,
    #[serde(default)]
    pub yaw: f32,
}

/// Visual damage state of the camp perimeter walls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WallLook {
    #[default]
    Whole,
    Damaged,
    Breached,
}

impl WallLook {
    /// Computes the wall look from current HP, max HP, and the damaged threshold fraction.
    pub fn from_hp(hp: f32, max: f32, damaged_below: f32) -> Self {
        if max <= 0.0 {
            Self::Whole
        } else if hp <= 0.0 {
            Self::Breached
        } else if hp / max < damaged_below {
            Self::Damaged
        } else {
            Self::Whole
        }
    }
}

/// Visual state of camp walls and the siege warning smoke prop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CampNightLook {
    pub wall: WallLook,
    pub red_smoke: bool,
}

// data: camp_layout.json wallRadius
const DEFAULT_WALL_RADIUS: f32 = 20.0;
// data: camp_layout.json wallSectionLength
const DEFAULT_WALL_SECTION_LENGTH: f32 = 4.0;
// data: camp_layout.json gateWidth
const DEFAULT_GATE_WIDTH: f32 = 8.0;
// data: camp_layout.json gateOpening
const DEFAULT_GATE_OPENING: f32 = 6.0;
// data: camp_layout.json towerRadius
const DEFAULT_TOWER_RADIUS: f32 = 17.5;
// data: camp_layout.json workshopOffset
const DEFAULT_WORKSHOP_OFFSET: [f32; 2] = [13.5, 3.5];
// data: camp_layout.json doctorOffset
const DEFAULT_DOCTOR_OFFSET: [f32; 2] = [-14.0, -13.5];
// data: camp_layout.json mechanicOffset
const DEFAULT_MECHANIC_OFFSET: [f32; 2] = [14.5, -12.0];
// data: camp_layout.json gunsmithOffset
const DEFAULT_GUNSMITH_OFFSET: [f32; 2] = [-14.0, -7.5];
// data: camp_layout.json stableOffset
const DEFAULT_STABLE_OFFSET: [f32; 2] = [-10.5, 9.5];
// data: camp_layout.json stableHalf
const DEFAULT_STABLE_HALF: [f32; 2] = [5.5, 4.5];
// data: camp_layout.json kennelOffset
const DEFAULT_KENNEL_OFFSET: [f32; 2] = [0.0, 12.5];
// data: camp_layout.json kennelHalf
const DEFAULT_KENNEL_HALF: [f32; 2] = [3.5, 3.0];

fn default_stable_offset() -> [f32; 2] {
    DEFAULT_STABLE_OFFSET
}

fn default_stable_half() -> [f32; 2] {
    DEFAULT_STABLE_HALF
}

fn default_kennel_offset() -> [f32; 2] {
    DEFAULT_KENNEL_OFFSET
}

fn default_kennel_half() -> [f32; 2] {
    DEFAULT_KENNEL_HALF
}

fn default_tower_wood_platform_y() -> f32 {
    DEFAULT_TOWER_WOOD_PLATFORM_Y
}

fn default_tower_metal_platform_y() -> f32 {
    DEFAULT_TOWER_METAL_PLATFORM_Y
}

fn default_floodlight_corners() -> Vec<usize> {
    DEFAULT_FLOODLIGHT_CORNERS.to_vec()
}

fn default_floodlight_lens() -> [f32; 3] {
    DEFAULT_FLOODLIGHT_LENS
}

fn default_floodlight_lens_spacing() -> f32 {
    DEFAULT_FLOODLIGHT_LENS_SPACING
}

fn default_trader_stall_offset() -> [f32; 2] {
    DEFAULT_TRADER_STALL_OFFSET
}

fn default_second_stall_offset() -> [f32; 2] {
    DEFAULT_SECOND_STALL_OFFSET
}

fn default_gunsmith_press_offset() -> [f32; 2] {
    DEFAULT_GUNSMITH_PRESS_OFFSET
}

fn default_gunsmith_rack_offset() -> [f32; 2] {
    DEFAULT_GUNSMITH_RACK_OFFSET
}

fn default_gunsmith_rack_yaw() -> f32 {
    DEFAULT_GUNSMITH_RACK_YAW
}

fn default_gunsmith_canopy_offset() -> [f32; 2] {
    DEFAULT_GUNSMITH_CANOPY_OFFSET
}

fn default_gunsmith_offset() -> [f32; 2] {
    DEFAULT_GUNSMITH_OFFSET
}

fn default_gunsmith_yaw() -> f32 {
    std::f32::consts::PI
}

fn default_facing_camp() -> f32 {
    std::f32::consts::PI
}

// data: camp_layout.json towerWoodPlatformY
const DEFAULT_TOWER_WOOD_PLATFORM_Y: f32 = 6.0;
// data: camp_layout.json towerMetalPlatformY
const DEFAULT_TOWER_METAL_PLATFORM_Y: f32 = 7.0;
// data: camp_layout.json floodlightCorners
const DEFAULT_FLOODLIGHT_CORNERS: [usize; 2] = [0, 2];
// data: camp_layout.json floodlightLens
const DEFAULT_FLOODLIGHT_LENS: [f32; 3] = [0.0, 5.3581, 0.4629];
// data: camp_layout.json floodlightLensSpacing
const DEFAULT_FLOODLIGHT_LENS_SPACING: f32 = 0.8;
// data: camp_layout.json traderStallOffset
const DEFAULT_TRADER_STALL_OFFSET: [f32; 2] = [-9.5, -11.5];
// data: camp_layout.json secondStallOffset
const DEFAULT_SECOND_STALL_OFFSET: [f32; 2] = [9.5, 11.5];
// data: camp_layout.json gunsmithPressOffset
const DEFAULT_GUNSMITH_PRESS_OFFSET: [f32; 2] = [-17.0, -7.5];
// data: camp_layout.json gunsmithRackOffset
const DEFAULT_GUNSMITH_RACK_OFFSET: [f32; 2] = [-19.2, -10.5];
// data: camp_layout.json gunsmithRackYaw
const DEFAULT_GUNSMITH_RACK_YAW: f32 = -std::f32::consts::FRAC_PI_2;
// data: camp_layout.json gunsmithCanopyOffset
const DEFAULT_GUNSMITH_CANOPY_OFFSET: [f32; 2] = [-15.5, -7.5];
// data: camp_layout.json damagedSectionEvery
const DEFAULT_DAMAGED_SECTION_EVERY: usize = 2;
// data: camp_layout.json breachGapCoords
const DEFAULT_BREACH_GAP_COORDS: [f32; 2] = [-6.0, 6.0];
// data: camp_layout.json redSmokeOffset
const DEFAULT_RED_SMOKE_OFFSET: [f32; 2] = [4.5, -13.0];
// data: camp_layout.json settlementModel
const DEFAULT_SETTLEMENT_MODEL: &str = "settlement";
// data: camp_layout.json breachedSettlementModel
const DEFAULT_BREACHED_SETTLEMENT_MODEL: &str = "settlement_breached";

fn default_damaged_section_every() -> usize {
    DEFAULT_DAMAGED_SECTION_EVERY
}

fn default_breach_gap_coords() -> Vec<f32> {
    DEFAULT_BREACH_GAP_COORDS.to_vec()
}

fn default_red_smoke_offset() -> [f32; 2] {
    DEFAULT_RED_SMOKE_OFFSET
}

fn default_settlement_model() -> String {
    DEFAULT_SETTLEMENT_MODEL.to_string()
}

fn default_breached_settlement_model() -> String {
    DEFAULT_BREACHED_SETTLEMENT_MODEL.to_string()
}

/// Configuration layout data loaded from `data/camp_layout.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CampLayoutConfigData {
    pub wall_radius: f32,
    pub wall_section_length: f32,
    pub gate_width: f32,
    pub gate_opening: f32,
    pub tower_radius: f32,
    pub tower_corners: Vec<TowerCorner>,
    pub guard_tower_corners: HashMap<String, Vec<usize>>,
    pub workshop_offset: [f32; 2],
    #[serde(default)]
    pub workshop_yaw: f32,
    pub doctor_offset: [f32; 2],
    #[serde(default)]
    pub doctor_yaw: f32,
    pub mechanic_offset: [f32; 2],
    #[serde(default)]
    pub mechanic_yaw: f32,
    /// Horse pen (stable) centre in camp-local metres, and its yaw on top of the camp yaw.
    #[serde(default = "default_stable_offset")]
    pub stable_offset: [f32; 2],
    #[serde(default)]
    pub stable_yaw: f32,
    /// Half sizes of the stable pen zone (x, z), used by the pen safety check.
    #[serde(default = "default_stable_half")]
    pub stable_half: [f32; 2],
    /// Dog pen (kennel) centre, yaw and half sizes, same meaning as the stable.
    #[serde(default = "default_kennel_offset")]
    pub kennel_offset: [f32; 2],
    #[serde(default)]
    pub kennel_yaw: f32,
    #[serde(default = "default_kennel_half")]
    pub kennel_half: [f32; 2],
    #[serde(default = "default_gunsmith_offset")]
    pub gunsmith_offset: [f32; 2],
    #[serde(default = "default_gunsmith_yaw")]
    pub gunsmith_yaw: f32,
    /// Height of the wood tower's gun platform (guard stands here).
    #[serde(default = "default_tower_wood_platform_y")]
    pub tower_wood_platform_y: f32,
    /// Height of the metal tower's gun platform (guard stands here).
    #[serde(default = "default_tower_metal_platform_y")]
    pub tower_metal_platform_y: f32,
    /// Tower corner indices that get a floodlight mast at guards level 3 (no tower there).
    #[serde(default = "default_floodlight_corners")]
    pub floodlight_corners: Vec<usize>,
    /// Midpoint between the two lamp glass centres in the floodlight model local space (Y up), for the night glow.
    #[serde(default = "default_floodlight_lens")]
    pub floodlight_lens: [f32; 3],
    /// Half the X distance between the two lamp glass centres (the glass sits at lens +/- this in X).
    #[serde(default = "default_floodlight_lens_spacing")]
    pub floodlight_lens_spacing: f32,
    #[serde(default = "default_trader_stall_offset")]
    pub trader_stall_offset: [f32; 2],
    #[serde(default = "default_facing_camp")]
    pub trader_stall_yaw: f32,
    #[serde(default = "default_second_stall_offset")]
    pub second_stall_offset: [f32; 2],
    #[serde(default)]
    pub second_stall_yaw: f32,
    #[serde(default = "default_gunsmith_press_offset")]
    pub gunsmith_press_offset: [f32; 2],
    #[serde(default = "default_facing_camp")]
    pub gunsmith_press_yaw: f32,
    #[serde(default = "default_gunsmith_rack_offset")]
    pub gunsmith_rack_offset: [f32; 2],
    #[serde(default = "default_gunsmith_rack_yaw")]
    pub gunsmith_rack_yaw: f32,
    #[serde(default = "default_gunsmith_canopy_offset")]
    pub gunsmith_canopy_offset: [f32; 2],
    #[serde(default = "default_facing_camp")]
    pub gunsmith_canopy_yaw: f32,
    #[serde(default = "default_damaged_section_every")]
    pub damaged_section_every: usize,
    #[serde(default = "default_breach_gap_coords")]
    pub breach_gap_coords: Vec<f32>,
    #[serde(default = "default_red_smoke_offset")]
    pub red_smoke_offset: [f32; 2],
    /// Camp settlement model with its base palisade whole.
    #[serde(default = "default_settlement_model")]
    pub settlement_model: String,
    /// Camp settlement model with the palisade gaps beside the gate (walls Breached).
    #[serde(default = "default_breached_settlement_model")]
    pub breached_settlement_model: String,
}

impl Default for CampLayoutConfigData {
    fn default() -> Self {
        let mut guard_corners = HashMap::new();
        guard_corners.insert("1".to_string(), vec![1]);
        guard_corners.insert("2".to_string(), vec![1]);
        guard_corners.insert("3".to_string(), vec![1, 3]);

        Self {
            wall_radius: DEFAULT_WALL_RADIUS,
            wall_section_length: DEFAULT_WALL_SECTION_LENGTH,
            gate_width: DEFAULT_GATE_WIDTH,
            gate_opening: DEFAULT_GATE_OPENING,
            tower_radius: DEFAULT_TOWER_RADIUS,
            tower_corners: vec![
                TowerCorner { x: -DEFAULT_TOWER_RADIUS, z: -DEFAULT_TOWER_RADIUS, yaw: 0.0 },
                TowerCorner { x: DEFAULT_TOWER_RADIUS, z: -DEFAULT_TOWER_RADIUS, yaw: 0.0 },
                TowerCorner { x: DEFAULT_TOWER_RADIUS, z: DEFAULT_TOWER_RADIUS, yaw: std::f32::consts::PI },
                TowerCorner { x: -DEFAULT_TOWER_RADIUS, z: DEFAULT_TOWER_RADIUS, yaw: std::f32::consts::PI },
            ],
            guard_tower_corners: guard_corners,
            workshop_offset: DEFAULT_WORKSHOP_OFFSET,
            workshop_yaw: 0.0,
            doctor_offset: DEFAULT_DOCTOR_OFFSET,
            doctor_yaw: 0.0,
            mechanic_offset: DEFAULT_MECHANIC_OFFSET,
            mechanic_yaw: 0.0,
            stable_offset: DEFAULT_STABLE_OFFSET,
            stable_yaw: 0.0,
            stable_half: DEFAULT_STABLE_HALF,
            kennel_offset: DEFAULT_KENNEL_OFFSET,
            kennel_yaw: 0.0,
            kennel_half: DEFAULT_KENNEL_HALF,
            gunsmith_offset: DEFAULT_GUNSMITH_OFFSET,
            gunsmith_yaw: std::f32::consts::PI,
            tower_wood_platform_y: DEFAULT_TOWER_WOOD_PLATFORM_Y,
            tower_metal_platform_y: DEFAULT_TOWER_METAL_PLATFORM_Y,
            floodlight_corners: DEFAULT_FLOODLIGHT_CORNERS.to_vec(),
            floodlight_lens: DEFAULT_FLOODLIGHT_LENS,
            floodlight_lens_spacing: DEFAULT_FLOODLIGHT_LENS_SPACING,
            trader_stall_offset: DEFAULT_TRADER_STALL_OFFSET,
            trader_stall_yaw: std::f32::consts::PI,
            second_stall_offset: DEFAULT_SECOND_STALL_OFFSET,
            second_stall_yaw: 0.0,
            gunsmith_press_offset: DEFAULT_GUNSMITH_PRESS_OFFSET,
            gunsmith_press_yaw: std::f32::consts::PI,
            gunsmith_rack_offset: DEFAULT_GUNSMITH_RACK_OFFSET,
            gunsmith_rack_yaw: DEFAULT_GUNSMITH_RACK_YAW,
            gunsmith_canopy_offset: DEFAULT_GUNSMITH_CANOPY_OFFSET,
            gunsmith_canopy_yaw: std::f32::consts::PI,
            damaged_section_every: DEFAULT_DAMAGED_SECTION_EVERY,
            breach_gap_coords: DEFAULT_BREACH_GAP_COORDS.to_vec(),
            red_smoke_offset: DEFAULT_RED_SMOKE_OFFSET,
            settlement_model: DEFAULT_SETTLEMENT_MODEL.to_string(),
            breached_settlement_model: DEFAULT_BREACHED_SETTLEMENT_MODEL.to_string(),
        }
    }
}

impl CampLayoutConfigData {
    /// The camp settlement model for a wall look: the breached one only when the walls are Breached.
    pub fn settlement_model_for(&self, wall: WallLook) -> &str {
        if wall == WallLook::Breached {
            &self.breached_settlement_model
        } else {
            &self.settlement_model
        }
    }

    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, std::io::Error> {
        let content = std::fs::read_to_string(path)?;
        let data: Self = serde_json::from_str(&content)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(data)
    }

    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    pub fn load_default() -> Self {
        let path = paths::repo_path("data/camp_layout.json");
        if path.is_file() {
            Self::load_from_file(&path).unwrap_or_else(|e| {
                eprintln!("camp_layout.json: {e}");
                Self::default()
            })
        } else {
            Self::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_default_uses_the_repo_layout() {
        let path = paths::repo_path("data/camp_layout.json");
        let from_file = CampLayoutConfigData::load_from_file(&path).expect("repo camp_layout.json loads");
        let loaded = CampLayoutConfigData::load_default();
        assert_eq!(loaded, from_file);
        assert_eq!(loaded.wall_radius, 20.0);
    }
}
