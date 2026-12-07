//! Car visuals: marker positions from the model pack, self-lit emissive meshes
//! (headlight lenses, brake/tail/reverse lights, roof lightbar), and pooled
//! low-poly exhaust/damage smoke VFX.
//!
//! All hand-built meshes here use CCW outward triangle winding (matching the
//! `skinned` pipeline's `FrontFace::Ccw`). A vertex alpha below 255 makes the
//! `lit` shader add a self-lit `glow = 1.0 - alpha` term.

mod markers;
mod mesh;
mod smoke;

#[allow(unused_imports)]
pub use markers::{CarMarkers, SmokeKind};
pub use mesh::CarEmissiveMeshes;
pub use smoke::CarSmokeSystem;
