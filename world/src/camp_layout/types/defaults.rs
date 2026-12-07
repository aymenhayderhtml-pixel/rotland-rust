//! Default numbers for `data/camp_layout.json` and their serde default hooks.

// data: camp_layout.json wallRadius
pub(super) const DEFAULT_WALL_RADIUS: f32 = 20.0;
// data: camp_layout.json wallSectionLength
pub(super) const DEFAULT_WALL_SECTION_LENGTH: f32 = 4.0;
// data: camp_layout.json gateWidth
pub(super) const DEFAULT_GATE_WIDTH: f32 = 8.0;
// data: camp_layout.json gateOpening
pub(super) const DEFAULT_GATE_OPENING: f32 = 6.0;
// data: camp_layout.json towerRadius
pub(super) const DEFAULT_TOWER_RADIUS: f32 = 17.5;
// data: camp_layout.json workshopOffset
pub(super) const DEFAULT_WORKSHOP_OFFSET: [f32; 2] = [13.5, 3.5];
// data: camp_layout.json doctorOffset
pub(super) const DEFAULT_DOCTOR_OFFSET: [f32; 2] = [-14.0, -13.5];
// data: camp_layout.json mechanicOffset
pub(super) const DEFAULT_MECHANIC_OFFSET: [f32; 2] = [14.5, -12.0];
// data: camp_layout.json gunsmithOffset
pub(super) const DEFAULT_GUNSMITH_OFFSET: [f32; 2] = [-14.0, -7.5];
// data: camp_layout.json stableOffset
pub(super) const DEFAULT_STABLE_OFFSET: [f32; 2] = [-10.5, 9.5];
// data: camp_layout.json stableHalf
pub(super) const DEFAULT_STABLE_HALF: [f32; 2] = [5.5, 4.5];
// data: camp_layout.json kennelOffset
pub(super) const DEFAULT_KENNEL_OFFSET: [f32; 2] = [0.0, 12.5];
// data: camp_layout.json kennelHalf
pub(super) const DEFAULT_KENNEL_HALF: [f32; 2] = [3.5, 3.0];

pub(super) fn default_stable_offset() -> [f32; 2] {
    DEFAULT_STABLE_OFFSET
}

pub(super) fn default_stable_half() -> [f32; 2] {
    DEFAULT_STABLE_HALF
}

pub(super) fn default_kennel_offset() -> [f32; 2] {
    DEFAULT_KENNEL_OFFSET
}

pub(super) fn default_kennel_half() -> [f32; 2] {
    DEFAULT_KENNEL_HALF
}

pub(super) fn default_tower_wood_platform_y() -> f32 {
    DEFAULT_TOWER_WOOD_PLATFORM_Y
}

pub(super) fn default_tower_metal_platform_y() -> f32 {
    DEFAULT_TOWER_METAL_PLATFORM_Y
}

pub(super) fn default_floodlight_corners() -> Vec<usize> {
    DEFAULT_FLOODLIGHT_CORNERS.to_vec()
}

pub(super) fn default_floodlight_lens() -> [f32; 3] {
    DEFAULT_FLOODLIGHT_LENS
}

pub(super) fn default_floodlight_lens_spacing() -> f32 {
    DEFAULT_FLOODLIGHT_LENS_SPACING
}

pub(super) fn default_trader_stall_offset() -> [f32; 2] {
    DEFAULT_TRADER_STALL_OFFSET
}

pub(super) fn default_second_stall_offset() -> [f32; 2] {
    DEFAULT_SECOND_STALL_OFFSET
}

pub(super) fn default_gunsmith_press_offset() -> [f32; 2] {
    DEFAULT_GUNSMITH_PRESS_OFFSET
}

pub(super) fn default_gunsmith_rack_offset() -> [f32; 2] {
    DEFAULT_GUNSMITH_RACK_OFFSET
}

pub(super) fn default_gunsmith_rack_yaw() -> f32 {
    DEFAULT_GUNSMITH_RACK_YAW
}

pub(super) fn default_gunsmith_canopy_offset() -> [f32; 2] {
    DEFAULT_GUNSMITH_CANOPY_OFFSET
}

pub(super) fn default_gunsmith_offset() -> [f32; 2] {
    DEFAULT_GUNSMITH_OFFSET
}

pub(super) fn default_gunsmith_yaw() -> f32 {
    std::f32::consts::PI
}

pub(super) fn default_facing_camp() -> f32 {
    std::f32::consts::PI
}

// data: camp_layout.json towerWoodPlatformY
pub(super) const DEFAULT_TOWER_WOOD_PLATFORM_Y: f32 = 6.0;
// data: camp_layout.json towerMetalPlatformY
pub(super) const DEFAULT_TOWER_METAL_PLATFORM_Y: f32 = 7.0;
// data: camp_layout.json floodlightCorners
pub(super) const DEFAULT_FLOODLIGHT_CORNERS: [usize; 2] = [0, 2];
// data: camp_layout.json floodlightLens
pub(super) const DEFAULT_FLOODLIGHT_LENS: [f32; 3] = [0.0, 5.3581, 0.4629];
// data: camp_layout.json floodlightLensSpacing
pub(super) const DEFAULT_FLOODLIGHT_LENS_SPACING: f32 = 0.8;
// data: camp_layout.json traderStallOffset
pub(super) const DEFAULT_TRADER_STALL_OFFSET: [f32; 2] = [-9.5, -11.5];
// data: camp_layout.json secondStallOffset
pub(super) const DEFAULT_SECOND_STALL_OFFSET: [f32; 2] = [9.5, 11.5];
// data: camp_layout.json gunsmithPressOffset
pub(super) const DEFAULT_GUNSMITH_PRESS_OFFSET: [f32; 2] = [-17.0, -7.5];
// data: camp_layout.json gunsmithRackOffset
pub(super) const DEFAULT_GUNSMITH_RACK_OFFSET: [f32; 2] = [-19.2, -10.5];
// data: camp_layout.json gunsmithRackYaw
pub(super) const DEFAULT_GUNSMITH_RACK_YAW: f32 = -std::f32::consts::FRAC_PI_2;
// data: camp_layout.json gunsmithCanopyOffset
pub(super) const DEFAULT_GUNSMITH_CANOPY_OFFSET: [f32; 2] = [-15.5, -7.5];
// data: camp_layout.json damagedSectionEvery
pub(super) const DEFAULT_DAMAGED_SECTION_EVERY: usize = 2;
// data: camp_layout.json breachGapCoords
pub(super) const DEFAULT_BREACH_GAP_COORDS: [f32; 2] = [-6.0, 6.0];
// data: camp_layout.json redSmokeOffset
pub(super) const DEFAULT_RED_SMOKE_OFFSET: [f32; 2] = [4.5, -13.0];
// data: camp_layout.json settlementModel
pub(super) const DEFAULT_SETTLEMENT_MODEL: &str = "settlement";
// data: camp_layout.json breachedSettlementModel
pub(super) const DEFAULT_BREACHED_SETTLEMENT_MODEL: &str = "settlement_breached";

pub(super) fn default_damaged_section_every() -> usize {
    DEFAULT_DAMAGED_SECTION_EVERY
}

pub(super) fn default_breach_gap_coords() -> Vec<f32> {
    DEFAULT_BREACH_GAP_COORDS.to_vec()
}

pub(super) fn default_red_smoke_offset() -> [f32; 2] {
    DEFAULT_RED_SMOKE_OFFSET
}

pub(super) fn default_settlement_model() -> String {
    DEFAULT_SETTLEMENT_MODEL.to_string()
}

pub(super) fn default_breached_settlement_model() -> String {
    DEFAULT_BREACHED_SETTLEMENT_MODEL.to_string()
}
