use super::*;

/// One crate entry for a stop-off floor interior (`data/climb_floors.json`, R43-04).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FloorCrateEntry {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub model: String,
    #[serde(default)]
    pub table: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ClimbTowersCount {
    pub midtown: usize,
    pub core: usize,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StopFloorsConfig {
    pub midtown: usize,
    pub core: usize,
    pub landmark: usize,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StopKindWeight {
    pub kind: StopKind,
    pub weight: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MastConfig {
    pub platform_y: f32,
    pub platform_half: f32,
    pub ladder_foot: [f32; 2],
    pub ladder_top: [f32; 2],
}

/// Climb configuration (`climb` in `data/metro.json`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ClimbConfig {
    pub towers: ClimbTowersCount,
    pub min_size: u32,
    pub min_spacing_blocks: i32,
    pub stop_floors: StopFloorsConfig,
    pub stop_kinds: Vec<StopKindWeight>,
    pub stair_b_chance: f32,
    pub stair_zombie_chance: f32,
    pub shaft_centre_z_share: f32,
    pub shaft_size: [f32; 2],
    pub hatch: [f32; 2],
    /// Lobby desk spot on climb towers (x, z shares of the tower size), clear of the stair door.
    pub lobby_desk: [f32; 2],
    pub mast: MastConfig,
}

impl Default for ClimbConfig {
    fn default() -> Self {
        Self {
            towers: ClimbTowersCount { midtown: 2, core: 2 }, // data: metro.json climb
            min_size: 24,                                     // data: metro.json minSize
            min_spacing_blocks: 3,                            // data: metro.json minSpacingBlocks
            stop_floors: StopFloorsConfig { midtown: 2, core: 3, landmark: 4 }, // data: metro.json stopFloors
            stop_kinds: vec![
                StopKindWeight { kind: StopKind::Office, weight: 0.45 }, // data: metro.json stopKinds
                StopKindWeight { kind: StopKind::Flat, weight: 0.35 },   // data: metro.json stopKinds
                StopKindWeight { kind: StopKind::Camp, weight: 0.2 },    // data: metro.json stopKinds
            ],
            stair_b_chance: 0.3,                              // data: metro.json stairBChance
            stair_zombie_chance: 0.12,                        // data: metro.json stairZombieChance
            shaft_centre_z_share: 0.25,                       // data: metro.json shaftCentreZShare
            shaft_size: [4.4, 6.4],                           // data: metro.json shaftSize
            hatch: [3.4, 0.0],                                // data: metro.json hatch
            lobby_desk: [0.18, -0.30],                        // data: metro.json lobbyDesk
            mast: MastConfig {
                platform_y: 18.0,                             // data: metro.json mast
                platform_half: 3.0,                           // data: metro.json platformHalf
                ladder_foot: [0.0, 3.2],                      // data: metro.json ladderFoot
                ladder_top: [0.0, 2.6],                       // data: metro.json ladderTop
            },
        }
    }
}
