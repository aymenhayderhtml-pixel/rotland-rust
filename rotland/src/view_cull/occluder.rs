//! Occluder boxes (V22-S3): big solid boxes near the camera, collected from placed models.
//!
//! A model only offers an occluder box when the library marks it as a solid building mass
//! (a big building or a tower floor). The box is an *inner* box, shrunk inside the model's
//! bounds, and it is turned into a world box that is guaranteed to stay inside the model
//! even after the model's yaw: the yaw only rotates the box, so an axis-aligned square of
//! half-size `min(hx, hz) / (|sin| + |cos|)` fits inside it in every direction.

use engine::render::frustum::aabb_distance_sq;
use glam::{Mat4, Vec3};

use super::config::CullConfig;
use crate::props::Placed;

/// An inner box in a model's own space (origin at its feet, like the pack models).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocalBox {
    pub centre: Vec3,
    pub half: Vec3,
}

/// What a model library can say about a model: its solid inner box, if it is an occluder.
pub trait OccluderSource {
    fn occluder_box(&self, model: usize) -> Option<LocalBox>;
}

/// A world-space axis-aligned occluder box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Occluder {
    pub min: Vec3,
    pub max: Vec3,
}

impl Occluder {
    /// The eight corners (min/max combinations).
    pub fn corners(&self) -> [Vec3; 8] {
        let (a, b) = (self.min, self.max);
        [
            Vec3::new(a.x, a.y, a.z),
            Vec3::new(b.x, a.y, a.z),
            Vec3::new(a.x, b.y, a.z),
            Vec3::new(b.x, b.y, a.z),
            Vec3::new(a.x, a.y, b.z),
            Vec3::new(b.x, a.y, b.z),
            Vec3::new(a.x, b.y, b.z),
            Vec3::new(b.x, b.y, b.z),
        ]
    }
}

/// Collects the nearest occluder boxes from `placed`, dropping tiny, far-away and camera-touching
/// ones. At most `max_occluders` are kept, sorted from nearest to farthest.
pub fn collect_occluders<'a>(
    placed: impl Iterator<Item = &'a Placed>,
    source: &impl OccluderSource,
    camera: Vec3,
    cfg: &CullConfig,
) -> Vec<Occluder> {
    let mut found: Vec<(f32, Occluder)> = Vec::new();
    for p in placed {
        let Some(local) = source.occluder_box(p.model) else { continue };
        let Some(box3) = world_occluder(&local, &p.matrix) else { continue };
        let size = box3.max - box3.min;
        if size.x < cfg.min_occluder_size || size.z < cfg.min_occluder_size || size.y <= 0.0 {
            continue;
        }
        let dist_sq = aabb_distance_sq(camera, box3.min, box3.max);
        if dist_sq <= cfg.occluder_near * cfg.occluder_near {
            continue;
        }
        found.push((dist_sq, box3));
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.truncate(cfg.max_occluders);
    found.into_iter().map(|(_, o)| o).collect()
}

/// Turns a model-space inner box into a world box that stays inside it for the placement's
/// translation + yaw + uniform scale (the only transform `PropLibrary::place` builds).
pub(super) fn world_occluder(local: &LocalBox, matrix: &Mat4) -> Option<Occluder> {
    let scale = matrix.x_axis.length();
    if !scale.is_finite() || scale <= 0.0 {
        return None;
    }
    // R_y(yaw) sends +X to (cos, 0, -sin).
    let yaw = (-matrix.x_axis.z).atan2(matrix.x_axis.x);
    let (sin, cos) = yaw.sin_cos();
    let dir_sum = sin.abs() + cos.abs();
    let half = local.half * scale;
    let square = half.x.min(half.z) / dir_sum.max(f32::EPSILON);
    let centre = matrix.transform_point3(local.centre);
    if !centre.is_finite() || !square.is_finite() {
        return None;
    }
    let ext = Vec3::new(square, half.y, square);
    Some(Occluder { min: centre - ext, max: centre + ext })
}
