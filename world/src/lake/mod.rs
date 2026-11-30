pub mod config;
pub mod generate;
pub mod height;
pub mod island;
pub mod island_content;
pub mod island_loot;
pub mod island_place;
pub mod island_spots;
pub mod layout;
pub mod mesh;
pub mod place;
pub mod types;

pub use config::{
    DocksConfig, IslandConfig, LakeConfig, LakeConfigData, ShoreNoiseConfig, VillageConfig,
};
pub use island::{island_from_config, Island};
pub use layout::LakeLayout;
pub use mesh::{build_lake_water_mesh, LakeWaterMesh};
pub use place::place_lake_props;
pub use types::{
    Dock, FishingSpot, FishingSpotKind, LakeZone, VillageLot,
};

#[cfg(test)]
mod tests;
