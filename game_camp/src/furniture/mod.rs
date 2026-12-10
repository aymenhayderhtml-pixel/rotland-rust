//! Placeable furniture (V10 W6 B7): 25 home pieces that reuse the base build
//! system. Shelves, wardrobes, lockers and filing cabinets add camp bank slots,
//! cozy pieces add comfort, and a bench may use the bank's materials when it is
//! within `nearbyChestRangeM`.

mod chests;
mod comfort;
mod config;

pub use chests::{nearby_chests, total_count, ChestSupply};
pub use comfort::comfort_at;
pub use config::{FurnitureConfig, FurnitureDef, FURNITURE_PREFIX};
