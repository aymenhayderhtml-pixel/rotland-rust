//! V10 D5: six landmark POIs (highway pileup, sawmill, dam, airstrip, prison, radio ridge).
//! Each landmark is placed once per world from its seed, then joins the normal POI list.
mod cache;
mod config;
mod place;
mod prepare;

pub use cache::{chunk_pois, store};
pub use config::{LandmarkConfig, LandmarkDef};
pub use place::{find_spot, landmark_pois, landmark_seed, landmark_yaw};
pub use prepare::prepare;
