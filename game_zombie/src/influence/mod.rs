//! R79 influence maps (S3): coarse grids that zombies can smell and hear. Scent is the player's recent
//! path, noise is where sounds were made (gunshots, car, screams), kill zones are where zombies died
//! (zombies are wary there) and camp sectors count breaches at the camp wall (the weakest side is where a
//! siege is likely to come). Pure logic; numbers in `data/influence.json`; the caller feeds events in and
//! reads hunt directions out. The maps decay on a throttled timer (`updateSeconds`), not every frame.

mod config;
mod grid;
mod maps;
mod sectors;

pub use config::InfluenceConfig;
pub use grid::Grid;
pub use maps::{InfluenceKind, InfluenceMaps};
pub use sectors::CampSectors;
