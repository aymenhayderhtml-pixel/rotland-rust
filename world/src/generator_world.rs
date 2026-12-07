//! World assembly: data-file construction, city/lake/outer-world attachment, and road heights.
//!
//! Split by topic; the public API stays reachable as `crate::generator_world::WorldGenerator`.

mod construction;
mod constructors;
mod defaults;
mod road_field;

pub(crate) use road_field::RoadHeightField;
