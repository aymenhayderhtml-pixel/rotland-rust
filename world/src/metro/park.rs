//! The wild park on the reserved 3x3 park blocks (R45-02): site frame, the data layout
//! (`data/park.json`) and the per-chunk placement (pond, props, crates and the scatter from
//! `park_scatter`). Pure logic, no GPU.
//!
//! Park-local frame: `x` runs along the city's +X and `z` along its +Y, in metres from the park
//! centre. A data `yaw` is relative to the city yaw (as `army_line_yaw` does).

use std::f32::consts::TAU;
use std::sync::OnceLock;

use glam::{Vec2, Vec3};
use serde::Deserialize;

use crate::metro::layout::{MetroLayout, Reserved};
use crate::metro::loot_helpers::{in_chunk, make_spot};
use crate::metro::park_scatter::park_scatter;
use crate::metro::places::PlaceChunk;
use crate::metro::state::MetroWorld;
use crate::scatter::PropInstance;

/// Project path of the park layout.
pub const PARK_DATA: &str = "data/park.json";
/// The pond prop, placed at the pond centre as the first prop of the pond block.
pub const PARK_POND_MODEL: &str = "park_pond";
const POND_LIFT_M: f32 = 0.05; // new: DECISIONS 2026-11-28 (pond sits just above the ground)
const SCALE_ONE: f32 = 1.0; // new: DECISIONS 2026-11-28 (props are built at full size)
const CHUNK_M: f32 = 64.0; // data: metro.json blockSize

/// The pond: a round water disc with a ring of reeds at its edge.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParkPond {
    pub x: f32,
    pub z: f32,
    pub radius_m: f32,
    pub reed_model: String,
    pub reed_count: usize,
    /// Largest distance from the pond centre a reed may stand at.
    pub reed_ring_m: f32,
}

/// One old path, from `from` to `to` in park-local metres.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ParkPath {
    pub from: [f32; 2],
    pub to: [f32; 2],
}

/// One fixed prop of the park (fountain, bandstand, bench, lamp, ...).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ParkProp {
    pub model: String,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
}

/// One loot container of the park (`table` is a `loot_tables.json` key).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ParkCrate {
    pub model: String,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub table: String,
}

/// The whole park layout as data (`data/park.json`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParkLayout {
    /// Name written on the map. // data: park.json mapLabel
    #[serde(default)]
    pub map_label: String,
    /// Half the park's side in metres; the park rect spans `-half_m..half_m` on both axes.
    pub half_m: f32,
    pub pond: ParkPond,
    #[serde(default)]
    pub tree_models: Vec<String>,
    #[serde(default)]
    pub tree_count: usize,
    #[serde(default)]
    pub bush_models: Vec<String>,
    #[serde(default)]
    pub bush_count: usize,
    #[serde(default)]
    pub ground_models: Vec<String>,
    #[serde(default)]
    pub ground_count: usize,
    /// Trees and bushes keep this far from every fixed prop.
    pub clear_radius_m: f32,
    #[serde(default)]
    pub paths: Vec<ParkPath>,
    pub path_slab_spacing_m: f32,
    /// Largest yaw turn (radians) a path slab takes off its path line.
    #[serde(default)]
    pub path_yaw_jitter_rad: f32,
    /// Share of path slabs left out (missing paving).
    #[serde(default)]
    pub path_missing_share: f32,
    /// Share of path slabs pushed sideways (broken walkway).
    #[serde(default)]
    pub path_broken_share: f32,
    /// Largest sideways push (metres) of a broken slab.
    #[serde(default)]
    pub path_broken_offset_m: f32,
    pub path_slab_model: String,
    /// Model laid on top of some path slabs (old paths half covered in leaves).
    pub path_cover_model: String,
    pub path_cover_share: f32,
    #[serde(default)]
    pub props: Vec<ParkProp>,
    #[serde(default)]
    pub crates: Vec<ParkCrate>,
    /// Plant density on the inner street strips, relative to the park's own density.
    #[serde(default)]
    pub inner_street_density_share: f32,
    /// Width of the clear walking lane down each inner strip.
    #[serde(default)]
    pub inner_street_lane_m: f32,
    /// Half the width of a wreck (its footprint keeps out of the lane).
    #[serde(default)]
    pub inner_street_car_half_m: f32,
    /// Wrecks per inner line, [min, max].
    #[serde(default)]
    pub inner_street_cars_per_strip: [usize; 2],
    #[serde(default)]
    pub inner_street_car_models: Vec<String>,
    #[serde(default)]
    pub inner_street_tuft_models: Vec<String>,
    #[serde(default)]
    pub inner_street_tuft_count: usize,
    #[serde(default)]
    pub inner_street_leaf_model: String,
    #[serde(default)]
    pub inner_street_leaf_count: usize,
}

impl ParkLayout {
    /// Parses and validates a `park.json` string.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let layout: ParkLayout = serde_json::from_str(json).map_err(|e| format!("park.json: {e}"))?;
        layout.validate()?;
        Ok(layout)
    }

    /// True when a park-local point lies inside the park rect.
    fn inside(&self, x: f32, z: f32) -> bool {
        x.abs() <= self.half_m && z.abs() <= self.half_m
    }

    fn validate(&self) -> Result<(), String> {
        let pond = &self.pond;
        if self.half_m <= 0.0 || pond.radius_m <= 0.0 || pond.reed_ring_m < pond.radius_m {
            return Err("park.json: halfM and pond radius > 0, reedRingM >= radiusM".into());
        }
        if self.path_slab_spacing_m <= 0.0 || self.clear_radius_m < 0.0 {
            return Err("park.json: pathSlabSpacingM > 0 and clearRadiusM >= 0 required".into());
        }
        let shares = [self.path_cover_share, self.path_missing_share, self.path_broken_share];
        if shares.iter().any(|v| !(0.0..=1.0).contains(v)) || self.path_broken_offset_m < 0.0 {
            return Err("park.json: path shares must be between 0 and 1".into());
        }
        if !(0.0..=1.0).contains(&self.path_cover_share) {
            return Err("park.json: pathCoverShare must be between 0 and 1".into());
        }
        let [car_lo, car_hi] = self.inner_street_cars_per_strip;
        let strips_ok = self.inner_street_density_share >= 0.0
            && self.inner_street_lane_m >= 0.0
            && self.inner_street_car_half_m >= 0.0
            && car_lo <= car_hi;
        let needs_models = (car_hi > 0 && self.inner_street_car_models.is_empty())
            || (self.inner_street_tuft_count > 0 && self.inner_street_tuft_models.is_empty())
            || (self.inner_street_leaf_count > 0 && self.inner_street_leaf_model.is_empty());
        if !strips_ok || needs_models {
            return Err("park.json: inner street values need models and non-negative numbers".into());
        }
        let counts = [
            (self.tree_count, &self.tree_models),
            (self.bush_count, &self.bush_models),
            (self.ground_count, &self.ground_models),
        ];
        if counts.iter().any(|(n, models)| *n > 0 && models.is_empty()) {
            return Err("park.json: a count above zero needs at least one model".into());
        }
        if self.props.iter().any(|p| p.model.is_empty() || !self.inside(p.x, p.z)) {
            return Err("park.json: every prop needs a model and lie inside the park rect".into());
        }
        let bad_crate = self
            .crates
            .iter()
            .any(|c| c.model.is_empty() || c.table.is_empty() || !self.inside(c.x, c.z));
        if bad_crate {
            return Err("park.json: every crate needs a model and table and lie inside the park rect".into());
        }
        Ok(())
    }
}

/// Cached layout loaded from `data/park.json`.
pub fn default_park() -> &'static ParkLayout {
    static CACHE: OnceLock<ParkLayout> = OnceLock::new();
    CACHE.get_or_init(|| {
        let path = paths::repo_path(PARK_DATA);
        let json = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
        ParkLayout::from_json(&json).expect("data/park.json must be valid")
    })
}

/// Where the park sits: `centre` is its middle (world XZ), `yaw` the city yaw (radians),
/// `half` the half sizes of the park rect in city-local metres.
#[derive(Debug, Clone, PartialEq)]
pub struct ParkSite {
    pub centre: Vec2,
    pub yaw: f32,
    pub half: Vec2,
}

/// The park frame from the reserved `Park` blocks, or None when there are none.
pub fn park_site(layout: &MetroLayout) -> Option<ParkSite> {
    let blocks: Vec<_> = layout.blocks.iter().filter(|b| b.reserved == Some(Reserved::Park)).collect();
    let first = blocks.first()?;
    let (mut min, mut max) = first.rect;
    for b in &blocks {
        min = min.min(b.rect.0);
        max = max.max(b.rect.1);
    }
    Some(ParkSite {
        centre: layout.site.to_world((min + max) * 0.5),
        yaw: layout.site.yaw,
        half: (max - min) * 0.5,
    })
}

/// True when world point `p` lies inside the park rect.
pub fn park_contains(site: &ParkSite, p: Vec2) -> bool {
    let local = park_world_to_local(site, p).abs();
    local.x <= site.half.x && local.y <= site.half.y
}

/// The world centre of the pond (used by the flags, R45-06).
pub fn park_pond_world(metro: &MetroWorld) -> Option<Vec2> {
    let site = park_site(&metro.layout)?;
    Some(park_local_to_world(&site, pond_local(default_park())))
}

/// Park-local metres to world XZ.
pub(super) fn park_local_to_world(site: &ParkSite, local: Vec2) -> Vec2 {
    site.centre + rot(local, site.yaw.to_degrees())
}

/// World XZ to park-local metres.
pub(super) fn park_world_to_local(site: &ParkSite, p: Vec2) -> Vec2 {
    rot(p - site.centre, -site.yaw.to_degrees())
}

fn pond_local(layout: &ParkLayout) -> Vec2 {
    Vec2::new(layout.pond.x, layout.pond.z)
}

/// Same rotation as `MetroSite::to_world` / `to_local` (Godot yaw convention, degrees).
fn rot(v: Vec2, deg: f32) -> Vec2 {
    let (s, c) = deg.to_radians().sin_cos();
    Vec2::new(v.x * c + v.y * s, -v.x * s + v.y * c)
}

/// True when a chunk could hold any part of the park (cheap gate before any work).
fn chunk_may_touch(site: &ParkSite, chunk: (i32, i32)) -> bool {
    let centre = Vec2::new((chunk.0 as f32 + 0.5) * CHUNK_M, (chunk.1 as f32 + 0.5) * CHUNK_M);
    (centre - site.centre).length() <= site.half.length() + CHUNK_M
}

/// Every park prop, pond reed, crate and scatter item whose centre falls in `chunk`, at
/// `height(x, z)`. The park has no POI in R45.
pub fn park_in_chunk(
    metro: &MetroWorld,
    chunk: (i32, i32),
    height: &dyn Fn(f32, f32) -> f32,
) -> PlaceChunk {
    let Some(site) = park_site(&metro.layout) else {
        return PlaceChunk::default();
    };
    if !chunk_may_touch(&site, chunk) {
        return PlaceChunk::default();
    }
    let layout = default_park();
    let mut out = PlaceChunk::default();

    let pond = pond_local(layout);
    let pond_w = park_local_to_world(&site, pond);
    if in_chunk(pond_w.x, pond_w.y, chunk) {
        let y = height(pond_w.x, pond_w.y) + POND_LIFT_M;
        out.props.push(PropInstance::new(PARK_POND_MODEL, Vec3::new(pond_w.x, y, pond_w.y), site.yaw, SCALE_ONE));
    }
    for i in 0..layout.pond.reed_count {
        let angle = i as f32 * TAU / layout.pond.reed_count as f32;
        let w = park_local_to_world(&site, pond + Vec2::new(angle.cos(), angle.sin()) * layout.pond.radius_m);
        if in_chunk(w.x, w.y, chunk) {
            let pos = Vec3::new(w.x, height(w.x, w.y), w.y);
            out.props.push(PropInstance::new(layout.pond.reed_model.as_str(), pos, site.yaw, SCALE_ONE));
        }
    }

    for p in &layout.props {
        let w = park_local_to_world(&site, Vec2::new(p.x, p.z));
        if in_chunk(w.x, w.y, chunk) {
            let pos = Vec3::new(w.x, height(w.x, w.y), w.y);
            out.props.push(PropInstance::new(p.model.as_str(), pos, site.yaw + p.yaw, SCALE_ONE));
        }
    }
    for c in &layout.crates {
        let w = park_local_to_world(&site, Vec2::new(c.x, c.z));
        if in_chunk(w.x, w.y, chunk) {
            let pos = Vec3::new(w.x, height(w.x, w.y), w.y);
            out.crates.push(make_spot("park", pos, site.yaw + c.yaw, &c.table, Some(&c.model)));
        }
    }

    for item in park_scatter(metro, &site, layout) {
        let w = park_local_to_world(&site, item.local);
        if in_chunk(w.x, w.y, chunk) {
            let pos = Vec3::new(w.x, height(w.x, w.y), w.y);
            out.props.push(PropInstance::new(item.model, pos, site.yaw + item.yaw, SCALE_ONE));
        }
    }
    out
}
