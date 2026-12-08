//! The rail loop through the outer towns: data, line geometry, graded bed and chunk props.

mod data;
mod height;
mod line;
mod props;
#[cfg(test)]
mod tests;

pub use data::{RailData, StationDef};
pub use height::RailHeightField;
pub use line::{CELL_M, RailLine, RailStation, TrackPoint, chunk_of};
pub use props::{
    PLATFORM_MODEL, SHELTER_MODEL, SIGN_MODEL, TRACK_MODEL, station_props_in_chunk,
    track_props_in_chunk,
};
