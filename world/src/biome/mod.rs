use serde::{Deserialize, Serialize};

pub mod ambient;
pub mod layout;
pub mod registry;

pub use ambient::ambient_temperature;
pub use layout::{BiomeSample, SectorConfig, TierConfig, WorldLayout, WorldLayoutData};
pub use registry::{BiomeDef, BiomeGround, BiomeHeight, BiomeRegistry};

/// The ten biomes of the open world. Plains and Forest keep discriminants 0 and 1 for golden
/// save/test compatibility; the first six are the original ring, the last four (R10 wave 3 W2)
/// are the Badlands, Coastal Cliffs, Taiga and Birch Woods sectors.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BiomeId {
    // new: DECISIONS 2026-11-25
    Plains = 0,
    // new: DECISIONS 2026-11-25
    Forest = 1,
    // new: DECISIONS 2026-11-25
    Desert = 2,
    // new: DECISIONS 2026-11-25
    Snow = 3,
    // new: DECISIONS 2026-11-25
    Swamp = 4,
    // new: DECISIONS 2026-11-25
    Mountains = 5,
    // new: DECISIONS 2026-12-09 (V10 W2: four extra overworld biomes, appended so old saves keep their ids)
    Badlands = 6,
    // new: DECISIONS 2026-12-09
    CoastalCliffs = 7,
    // new: DECISIONS 2026-12-09
    Taiga = 8,
    // new: DECISIONS 2026-12-09
    BirchWoods = 9,
}

impl BiomeId {
    // new: DECISIONS 2026-11-25
    pub const COUNT: usize = 10;

    // new: DECISIONS 2026-11-25
    pub const ALL: [BiomeId; Self::COUNT] = [
        BiomeId::Plains,
        BiomeId::Forest,
        BiomeId::Desert,
        BiomeId::Snow,
        BiomeId::Swamp,
        BiomeId::Mountains,
        BiomeId::Badlands,
        BiomeId::CoastalCliffs,
        BiomeId::Taiga,
        BiomeId::BirchWoods,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            BiomeId::Plains => "plains",
            BiomeId::Forest => "forest",
            BiomeId::Desert => "desert",
            BiomeId::Snow => "snow",
            BiomeId::Swamp => "swamp",
            BiomeId::Mountains => "mountains",
            BiomeId::Badlands => "badlands",
            BiomeId::CoastalCliffs => "coastal_cliffs",
            BiomeId::Taiga => "taiga",
            BiomeId::BirchWoods => "birch_woods",
        }
    }

    pub fn from_key(key: &str) -> Option<BiomeId> {
        match key {
            "plains" => Some(BiomeId::Plains),
            "forest" => Some(BiomeId::Forest),
            "desert" => Some(BiomeId::Desert),
            "snow" => Some(BiomeId::Snow),
            "swamp" => Some(BiomeId::Swamp),
            "mountains" => Some(BiomeId::Mountains),
            "badlands" => Some(BiomeId::Badlands),
            "coastal_cliffs" => Some(BiomeId::CoastalCliffs),
            "taiga" => Some(BiomeId::Taiga),
            "birch_woods" => Some(BiomeId::BirchWoods),
            _ => None,
        }
    }

    pub const fn index(self) -> usize {
        self as usize
    }
}
