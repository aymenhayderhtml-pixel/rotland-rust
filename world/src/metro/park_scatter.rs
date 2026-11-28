//! The wild park's scatter (R45-02): path slabs with leaf cover, trees, bushes and ground
//! clutter, plus the inner street strips (`park_strips`). Drawn once per park from a seed built
//! from the city layout, so every chunk that asks gets the same list. Pure logic, no GPU.
//!
//! Local frame: park-local metres (see `metro::park`). Models are plain base names; the forest
//! LOD code adds the `_lod1` / `_lod2` variants by itself when they exist in the pack.

use std::f32::consts::{FRAC_PI_2, TAU};

use glam::Vec2;

use crate::metro::loot_helpers::mix_seed;
use crate::metro::park::{ParkLayout, ParkSite, park_local_to_world};
use crate::metro::park_strips::park_strip_items;
use crate::metro::state::MetroWorld;
use crate::random::DotnetRandom;

/// Seed salt for the park scatter (keeps it apart from the other city scatters).
const PARK_SALT: &[u8] = b"park";
/// No scatter this close to the park rect edge (metres).
const EDGE_M: f32 = 2.0; // new: DECISIONS 2026-11-28
/// Plants keep this far from the pond edge (metres).
const POND_CLEAR_M: f32 = 1.0; // new: DECISIONS 2026-11-28
/// Half the width of a park path (path width 3 m).
const PATH_HALF_WIDTH_M: f32 = 1.5; // new: DECISIONS 2026-11-28
/// Trees and bushes keep this far past a path's edge.
const PATH_CLEAR_M: f32 = 0.5; // new: DECISIONS 2026-11-28
/// Random draws allowed per wanted item before the group stops (rejection sampling).
pub(super) const ATTEMPTS_PER_ITEM: usize = 60; // new: DECISIONS 2026-11-28

/// One scattered model: park-local position and yaw relative to the city yaw.
#[derive(Debug, Clone, PartialEq)]
pub struct ScatterItem {
    pub model: String,
    pub local: Vec2,
    pub yaw: f32,
}

/// Every scatter item of the whole park, in a fixed order (the inner street strips last).
pub fn park_scatter(metro: &MetroWorld, site: &ParkSite, layout: &ParkLayout) -> Vec<ScatterItem> {
    let mut rng = DotnetRandom::new(mix_seed(&metro.layout.site, 0, 0, PARK_SALT));
    let blockers = Blockers::new(metro, site, layout);
    let mut out = Vec::new();
    path_items(&mut rng, &blockers, &mut out);
    let plant_clear = Some(PATH_HALF_WIDTH_M + PATH_CLEAR_M);
    scatter_group(&mut rng, &blockers, &layout.tree_models, layout.tree_count, plant_clear, &mut out);
    scatter_group(&mut rng, &blockers, &layout.bush_models, layout.bush_count, plant_clear, &mut out);
    scatter_group(&mut rng, &blockers, &layout.ground_models, layout.ground_count, None, &mut out);
    out.extend(park_strip_items(metro, site, layout));
    out
}

/// What a new item may not touch: the park edge, streets, the pond, fixed props and paths.
pub(super) struct Blockers<'a> {
    metro: &'a MetroWorld,
    site: &'a ParkSite,
    layout: &'a ParkLayout,
    pond: Vec2,
}

impl<'a> Blockers<'a> {
    pub(super) fn new(metro: &'a MetroWorld, site: &'a ParkSite, layout: &'a ParkLayout) -> Self {
        Blockers { metro, site, layout, pond: Vec2::new(layout.pond.x, layout.pond.z) }
    }

    /// True when a spot is inside the park edge, off the pond and clear of the fixed props.
    pub(super) fn plant_ok(&self, local: Vec2) -> bool {
        let inside = local.x.abs() <= self.site.half.x - EDGE_M && local.y.abs() <= self.site.half.y - EDGE_M;
        inside && !self.in_pond(local, POND_CLEAR_M) && !self.near_fixed_prop(local)
    }

    fn on_street(&self, local: Vec2) -> bool {
        self.metro.layout.street_at(park_local_to_world(self.site, local)).is_some()
    }

    fn in_pond(&self, local: Vec2, extra: f32) -> bool {
        (local - self.pond).length() <= self.layout.pond.radius_m + extra
    }

    fn near_fixed_prop(&self, local: Vec2) -> bool {
        let clear = self.layout.clear_radius_m;
        let props = self.layout.props.iter().map(|p| Vec2::new(p.x, p.z));
        let crates = self.layout.crates.iter().map(|c| Vec2::new(c.x, c.z));
        props.chain(crates).any(|p| (local - p).length() < clear)
    }

    fn near_path(&self, local: Vec2, clear: f32) -> bool {
        self.layout
            .paths
            .iter()
            .any(|p| segment_distance(local, Vec2::from(p.from), Vec2::from(p.to)) <= clear)
    }

    /// A free spot for a plant (`path_clear` None for ground clutter, which may lie on paths).
    fn free(&self, local: Vec2, path_clear: Option<f32>) -> bool {
        self.plant_ok(local)
            && !self.on_street(local)
            && !path_clear.is_some_and(|c| self.near_path(local, c))
    }
}

/// Path slabs laid end to end along every path (long side along the line), with a little yaw
/// turn, some slabs missing and some pushed sideways (broken walkway). Some slabs get a leaf cover.
fn path_items(rng: &mut DotnetRandom, b: &Blockers, out: &mut Vec<ScatterItem>) {
    let spacing = b.layout.path_slab_spacing_m;
    let cover_share = f64::from(b.layout.path_cover_share);
    let missing_share = f64::from(b.layout.path_missing_share);
    let broken_share = f64::from(b.layout.path_broken_share);
    for path in &b.layout.paths {
        let from = Vec2::from(path.from);
        let delta = Vec2::from(path.to) - from;
        let len = delta.length();
        if len <= 0.0 {
            continue;
        }
        let dir = delta / len;
        let side = Vec2::new(-dir.y, dir.x);
        // The slab's long side is its local X; `dir_yaw` + a quarter turn lays X along `dir`.
        let base_yaw = dir_yaw(dir) + FRAC_PI_2;
        let steps = (len / spacing).floor() as usize;
        for i in 0..=steps {
            let along = from + dir * (i as f32 * spacing).min(len);
            let missing = rng.next_double() < missing_share;
            let covered = rng.next_double() < cover_share;
            let broken = rng.next_double() < broken_share;
            let push = (rng.next_double() as f32 * 2.0 - 1.0) * b.layout.path_broken_offset_m;
            let turn = (rng.next_double() as f32 * 2.0 - 1.0) * b.layout.path_yaw_jitter_rad;
            if missing {
                continue;
            }
            let local = if broken { along + side * push } else { along };
            if b.on_street(local) || b.in_pond(local, 0.0) {
                continue;
            }
            let yaw = base_yaw + turn;
            out.push(ScatterItem { model: b.layout.path_slab_model.clone(), local, yaw });
            if covered {
                out.push(ScatterItem { model: b.layout.path_cover_model.clone(), local, yaw });
            }
        }
    }
}

/// Places `count` items of random `models` on free spots (rejection sampling, fixed order).
fn scatter_group(
    rng: &mut DotnetRandom,
    b: &Blockers,
    models: &[String],
    count: usize,
    path_clear: Option<f32>,
    out: &mut Vec<ScatterItem>,
) {
    if models.is_empty() {
        return;
    }
    let mut placed = 0;
    for _ in 0..count * ATTEMPTS_PER_ITEM {
        if placed >= count {
            break;
        }
        let local = Vec2::new(
            (rng.next_double() as f32 * 2.0 - 1.0) * b.site.half.x,
            (rng.next_double() as f32 * 2.0 - 1.0) * b.site.half.y,
        );
        if !b.free(local, path_clear) {
            continue;
        }
        let model = &models[rng.next(models.len() as i32) as usize];
        let yaw = rng.next_double() as f32 * TAU;
        out.push(ScatterItem { model: model.clone(), local, yaw });
        placed += 1;
    }
}

/// Distance from `p` to the segment `a`..`b`.
fn segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(f32::EPSILON)).clamp(0.0, 1.0);
    (a + ab * t - p).length()
}

/// Godot yaw that faces `dir` (forward = `(-sin yaw, -cos yaw)`), as `army_line` uses.
pub(super) fn dir_yaw(dir: Vec2) -> f32 {
    (-dir.x).atan2(-dir.y)
}
