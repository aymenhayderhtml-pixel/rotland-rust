//! Prop cell grid (V22-S2): a chunk's placed models grouped into square cells, each with one
//! bounding box and the farthest draw range of its members. A cell outside the camera (or sun)
//! view is skipped without touching its objects.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use engine::render::frustum::{aabb_distance_sq, Frustum};
use glam::Vec3;

use super::Placed;
use super::lod::{lod_fade, shadow_lod_for_rule};

/// Small props stop casting shadows beyond this distance (moved from library.rs).
const SMALL_PROP_SHADOW_DIST: f32 = 35.0; // new: PERF R34

/// The model numbers culling needs. `PropLibrary` implements it from the loaded models; tests use a
/// small fake (no GPU needed).
pub trait CullMetrics {
    /// Bounds radius around the placed centre.
    fn radius(&self, model: usize) -> f32;
    /// The box that covers one placed object (default: its centre +- radius).
    fn member_box(&self, p: &Placed) -> (Vec3, Vec3) {
        let r = Vec3::splat(self.radius(p.model));
        (p.centre - r, p.centre + r)
    }
    /// Squared farthest draw distance.
    fn max_range_sq(&self, model: usize) -> f32;
    /// Dither cross-fade band width.
    fn fade_band(&self, model: usize) -> f32;
    /// LOD switch distances (the last one is the visibility range).
    fn ends(&self, model: usize) -> &[f32];
    /// Number of LOD meshes.
    fn lod_count(&self, model: usize) -> usize;
    fn casts_shadow(&self, model: usize) -> bool;
    fn is_small_prop(&self, model: usize) -> bool;
    fn shadow_lod0_only(&self, model: usize) -> bool;
    fn sways(&self, model: usize) -> bool;
}

/// One non-empty cell: a range in `PropCells::indices` plus its covering box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropCell {
    /// Start in `PropCells::indices`.
    pub start: usize,
    /// Number of members.
    pub len: usize,
    /// Covers every member's `centre ± model radius`.
    pub min: Vec3,
    pub max: Vec3,
    /// Largest member `max_range` squared (the same order as the plain range, without rounding).
    pub max_range_sq: f32,
    /// Half the diagonal of the box: a radius that covers every member's own radius.
    pub radius: f32,
}

/// A chunk's placed models grouped by cell, in a fixed cell order.
#[derive(Clone, Debug, Default)]
pub struct PropCells {
    pub cell_size: f32,
    /// Member indices into the chunk's placed list, grouped per cell.
    pub indices: Vec<u32>,
    pub cells: Vec<PropCell>,
}

/// One item for the batcher: a whole cell, or one placed model outside the chunk grid.
pub enum PropGroup<'a> {
    Cell {
        cell: &'a PropCell,
        indices: &'a [u32],
        placed: &'a [Placed],
    },
    One(&'a Placed),
}

impl PropCells {
    /// Groups `placed` into square cells of `cell_size` metres.
    pub fn build(placed: &[Placed], metrics: &impl CullMetrics, cell_size: f32) -> Self {
        assert!(cell_size > 0.0, "prop cell size must be positive");
        let mut groups: BTreeMap<(i32, i32), Vec<u32>> = BTreeMap::new();
        for (i, p) in placed.iter().enumerate() {
            let key = (
                (p.centre.x / cell_size).floor() as i32,
                (p.centre.z / cell_size).floor() as i32,
            );
            groups.entry(key).or_default().push(i as u32);
        }
        let mut indices = Vec::with_capacity(placed.len());
        let mut cells = Vec::with_capacity(groups.len());
        for members in groups.values() {
            let start = indices.len();
            let mut min = Vec3::splat(f32::INFINITY);
            let mut max = Vec3::splat(f32::NEG_INFINITY);
            let mut max_range_sq = 0.0_f32;
            for &i in members {
                let p = &placed[i as usize];
                let (lo, hi) = metrics.member_box(p);
                min = min.min(lo);
                max = max.max(hi);
                max_range_sq = max_range_sq.max(metrics.max_range_sq(p.model));
            }
            indices.extend_from_slice(members);
            cells.push(PropCell {
                start,
                len: members.len(),
                min,
                max,
                max_range_sq,
                radius: (max - min).length() * 0.5,
            });
        }
        Self { cell_size, indices, cells }
    }
}

/// Whether a cell can still draw anything in the main view and in the shadow pass. Only when both
/// are false may the cell be skipped entirely. `lod_scale` multiplies the detail distances, so
/// the camera distance is divided by it before the range test (V22-T3). The shadow reach is not scaled.
#[allow(clippy::too_many_arguments)]
pub fn cell_flags(
    cell: &PropCell,
    camera_pos: Vec3,
    frustum: &Frustum,
    sun_frustum: Option<&Frustum>,
    shadow_distance: f32,
    lod_scale: f32,
) -> (bool, bool) {
    let dist_sq = aabb_distance_sq(camera_pos, cell.min, cell.max);
    let lod_dist_sq = dist_sq / (lod_scale * lod_scale);
    let main = lod_dist_sq <= cell.max_range_sq && frustum.intersects_aabb(cell.min, cell.max);
    let shadow = sun_frustum.is_some_and(|sun| {
        let reach = shadow_distance + cell.radius;
        dist_sq <= reach * reach && sun.intersects_aabb(cell.min, cell.max)
    });
    (main, shadow)
}

/// What one placed model draws this frame (the exact old per-object result, split out so the cell
/// grid can gate it and tests can compare it without a GPU).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObjectDraw {
    /// Up to two active main LODs: (lod, fade, complementary).
    pub main: [(usize, f32, bool); 2],
    pub main_len: usize,
    /// Shadow LOD, if the model casts one.
    pub shadow: Option<usize>,
    /// Wind sway weight (0 or 1).
    pub sway: f32,
}

/// The old per-object draw decision for one placed model, unchanged. `want_main` / `want_shadow`
/// only say the containing cell was not skipped for that pass; every per-object test still runs.
/// `lod_scale` (V22-T3) divides the camera distance for the LOD switches and the visibility range.
/// The shadow reach uses the real distance, so `shadowDistance` stays separate.
#[allow(clippy::too_many_arguments)]
pub fn decide_object(
    p: &Placed,
    metrics: &impl CullMetrics,
    camera_pos: Vec3,
    frustum: &Frustum,
    sun_frustum: Option<&Frustum>,
    shadow_distance: f32,
    want_main: bool,
    want_shadow: bool,
    lod_scale: f32,
) -> Option<ObjectDraw> {
    let dist_sq = p.centre.distance_squared(camera_pos);
    let lod_dist_sq = dist_sq / (lod_scale * lod_scale);
    if lod_dist_sq >= metrics.max_range_sq(p.model) {
        return None;
    }
    let dist = dist_sq.sqrt();
    let lod_dist = lod_dist_sq.sqrt();
    let fades = lod_fade(lod_dist, metrics.ends(p.model), metrics.fade_band(p.model));
    if fades.is_empty() {
        return None;
    }
    let r = Vec3::splat(metrics.radius(p.model));
    let mut out = ObjectDraw {
        main: [(0, 0.0, false); 2],
        main_len: 0,
        shadow: None,
        sway: if metrics.sways(p.model) { 1.0 } else { 0.0 },
    };
    if want_main && frustum.intersects_aabb(p.centre - r, p.centre + r) {
        for (k, &(lod, fade, complementary)) in fades.as_slice().iter().enumerate() {
            out.main[k] = (lod, fade, complementary);
        }
        out.main_len = fades.len();
    }
    if want_shadow && let Some(sun) = sun_frustum {
        let max_shadow = if metrics.is_small_prop(p.model) {
            shadow_distance.min(SMALL_PROP_SHADOW_DIST)
        } else {
            shadow_distance
        };
        if metrics.casts_shadow(p.model)
            && dist < max_shadow + metrics.radius(p.model)
            && sun.intersects_aabb(p.centre - r, p.centre + r)
            && let Some(shadow_lod) = shadow_lod_for_rule(
                fades[0].0,
                metrics.lod_count(p.model),
                lod_dist,
                metrics.shadow_lod0_only(p.model),
            )
        {
            out.shadow = Some(shadow_lod);
        }
    }
    Some(out)
}

#[derive(serde::Deserialize)]
struct ViewCullingConfig {
    #[serde(rename = "propCellSizeM")]
    prop_cell_size_m: f32,
}

/// Prop cell size in metres, from `data/view_culling.json` (read once).
pub fn cell_size_m() -> f32 {
    static SIZE: OnceLock<f32> = OnceLock::new();
    *SIZE.get_or_init(|| {
        let path = paths::repo_path("data/view_culling.json");
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let cfg: ViewCullingConfig = serde_json::from_str(&text)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(cfg.prop_cell_size_m > 0.0, "{}: propCellSizeM must be positive", path.display());
        cfg.prop_cell_size_m
    })
}

#[cfg(test)]
#[path = "cells_tests.rs"]
mod tests;
