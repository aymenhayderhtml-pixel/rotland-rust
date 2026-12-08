//! Occlusion culling (V22-S3): a small CPU depth picture of the big solid boxes around the
//! camera, used to skip main-view work that a building already hides.
//!
//! Wiring: `app::render_frame::world_props` collects the occluders and builds the picture,
//! `props::library` asks it about each cell and big object, and `app::stats` reports the counts.
//! Shadows are never occlusion-culled: a hidden tower still casts a visible shadow.

mod buffer;
mod config;
mod occluder;

pub use buffer::OcclusionBuffer;
pub use config::{config, occluder_names};
pub use occluder::{LocalBox, Occluder, OccluderSource, collect_occluders, world_bounds};

/// How much the occlusion pass skipped this frame (reported in `--stats`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OcclusionStats {
    /// Whole prop cells skipped for the main view.
    pub cells: usize,
    /// Placed models skipped for the main view (cell members plus big single objects).
    pub objects: usize,
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
