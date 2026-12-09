//! Where the bunker's hatch sits in the world. The bunker is built in its own local frame (hatch
//! floor at the origin); `BunkerSite` turns that into world metres. The site search is pure: the
//! caller passes the terrain answers as closures.

use std::f32::consts::TAU;

use glam::{Vec2, Vec3};

use super::config::BunkerConfig;
use crate::biome::BiomeId;
use crate::math::smooth_step;
use crate::random::DotnetRandom;

/// Placement of the hatch: its world position (y = ground height there) and the yaw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BunkerSite {
    pub origin: Vec3,
    pub yaw: f32,
}

impl BunkerSite {
    /// Bunker-local metres to world. Forward is `(-sin yaw, -cos yaw)` (AGENTS.md rule 5), so
    /// local +X points that way.
    pub fn to_world(&self, local: Vec3) -> Vec3 {
        let (s, c) = self.yaw.sin_cos();
        let x = -s * local.x + c * local.z;
        let z = -c * local.x - s * local.z;
        self.origin + Vec3::new(x, local.y, z)
    }

    /// World metres to bunker-local (the inverse of `to_world`).
    pub fn to_local(&self, world: Vec3) -> Vec3 {
        let d = world - self.origin;
        let (s, c) = self.yaw.sin_cos();
        Vec3::new(-s * d.x - c * d.z, d.y, c * d.x - s * d.z)
    }

    /// Axis-aligned world bounds (x, z) of the whole bunker, without margin.
    pub fn world_xz_bounds(&self, layout: &super::layout::BunkerLayout) -> (Vec2, Vec2) {
        let (lo, hi) = layout.all_bounds();
        let mut min = Vec2::splat(f32::MAX);
        let mut max = Vec2::splat(f32::MIN);
        for i in 0..8 {
            let pick = |bit: usize, a: f32, b: f32| if i & bit == 0 { a } else { b };
            let corner = Vec3::new(pick(1, lo.x, hi.x), pick(2, lo.y, hi.y), pick(4, lo.z, hi.z));
            let w = self.to_world(corner);
            min = min.min(Vec2::new(w.x, w.z));
            max = max.max(Vec2::new(w.x, w.z));
        }
        (min, max)
    }
}

/// The placed bunker: its layout data and where the hatch stands. Stored once on the world generator.
#[derive(Debug, Clone)]
pub struct BunkerPlacement {
    pub cfg: BunkerConfig,
    pub site: BunkerSite,
}

impl BunkerPlacement {
    /// Ground height around the hatch: flat inside the pad, blended back to `natural` outside it.
    pub fn flatten(&self, x: f32, z: f32, natural: f32) -> f32 {
        let l = self.site.to_local(Vec3::new(x, 0.0, z));
        let half = Vec2::from(self.cfg.site.pad_half_m);
        let d = (Vec2::new(l.x, l.z).abs() - half).max(Vec2::ZERO).length();
        let blend = self.cfg.site.pad_blend_m;
        if d >= blend {
            return natural;
        }
        let pad_y = self.site.origin.y;
        pad_y + (natural - pad_y) * smooth_step(0.0, blend, d)
    }

    /// True where scattered props (trees, rocks) must not stand: the pad grown a little.
    pub fn clears_props(&self, x: f32, z: f32) -> bool {
        let l = self.site.to_local(Vec3::new(x, 0.0, z));
        let half = Vec2::from(self.cfg.site.pad_half_m) + Vec2::splat(2.0);
        l.x.abs() <= half.x && l.z.abs() <= half.y
    }
}

/// Terrain answers the search needs, in world metres.
pub struct SiteInputs<'a> {
    /// Ground height without the bunker.
    pub natural: &'a dyn Fn(f32, f32) -> f32,
    pub biome: &'a dyn Fn(f32, f32) -> BiomeId,
    /// Water, lake shore, river bank, town, road, metro or the mine (too close to the hatch).
    pub is_blocked: &'a dyn Fn(f32, f32) -> bool,
    /// Search centre (world x, z).
    pub centre: Vec2,
}

/// The chosen site. `fallback` is true when no candidate met every rule (the nearest is used).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SiteSearch {
    pub site: BunkerSite,
    pub fallback: bool,
    pub score: f32,
}

/// Finds the hatch. Candidates are grid points in the allowed biomes, nearest first; the flattest
/// one wins (ties nearest first). The yaw is seeded, so the hatch turns the same way every run.
pub fn find_site(cfg: &BunkerConfig, seed: i32, inp: &SiteInputs) -> SiteSearch {
    let biomes: Vec<BiomeId> = cfg.site.biomes.iter().filter_map(|b| BiomeId::from_key(b)).collect();
    let step = cfg.site.step_m;
    let radius = cfg.site.search_radius_m;
    let n = (radius / step).ceil() as i32;
    let mut candidates: Vec<Vec2> = Vec::new();
    for i in -n..=n {
        for j in -n..=n {
            let off = Vec2::new(i as f32, j as f32) * step;
            if off.length() <= radius {
                candidates.push(inp.centre + off);
            }
        }
    }
    candidates.sort_by(|a, b| (*a - inp.centre).length_squared().total_cmp(&(*b - inp.centre).length_squared()));
    let mut best: Option<(f32, Vec2)> = None;
    let mut nearest_allowed: Option<Vec2> = None;
    for p in candidates {
        if !biomes.contains(&(inp.biome)(p.x, p.y)) {
            continue;
        }
        nearest_allowed.get_or_insert(p);
        if (inp.is_blocked)(p.x, p.y) {
            continue;
        }
        let h = (inp.natural)(p.x, p.y);
        let mut lo = h;
        let mut hi = h;
        for (dx, dz) in [(2.0, 0.0), (-2.0, 0.0), (0.0, 2.0), (0.0, -2.0)] {
            let s = (inp.natural)(p.x + dx, p.y + dz);
            lo = lo.min(s);
            hi = hi.max(s);
        }
        let slope = hi - lo;
        if slope > cfg.site.max_slope_m {
            continue;
        }
        let score = slope + (p - inp.centre).length() * 0.001;
        if best.is_none_or(|(b, _)| score < b) {
            best = Some((score, p));
        }
    }
    let mut rng = DotnetRandom::new(seed);
    let yaw = rng.next_double() as f32 * TAU;
    match best {
        Some((score, p)) => {
            let site = BunkerSite { origin: Vec3::new(p.x, (inp.natural)(p.x, p.y), p.y), yaw };
            SiteSearch { site, fallback: false, score }
        }
        None => {
            let p = nearest_allowed.unwrap_or(inp.centre);
            let site = BunkerSite { origin: Vec3::new(p.x, (inp.natural)(p.x, p.y), p.y), yaw };
            SiteSearch { site, fallback: true, score: 0.0 }
        }
    }
}
