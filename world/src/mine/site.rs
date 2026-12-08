//! Where the mine sits in the world. The mine is built in its own local frame (mouth at 0, ramp
//! toward -X, +X out of the mouth); `MineSite` turns that into world metres. The site search is pure:
//! the caller passes the terrain answers as closures.

use std::f32::consts::TAU;

use glam::{IVec3, Vec2, Vec3};

use super::config::MineConfig;
use super::layout;
use super::site_hill::{face_rise, hill_face, pad_border_contains};
use super::mesh::blocks_near_mine;
use super::sdf::CarvedShape;
use crate::math::smooth_step;

/// Placement of the mine: the mouth's world position (y = ground height there) and the yaw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MineSite {
    pub origin: Vec3,
    pub yaw: f32,
}

impl MineSite {
    /// Mine-local metres to world. Yaw turns the local frame; forward is `(-sin yaw, -cos yaw)`
    /// (AGENTS.md rule 7), so local +X points out of the mouth in that direction.
    pub fn to_world(&self, local: Vec3) -> Vec3 {
        let (s, c) = self.yaw.sin_cos();
        let x = -s * local.x + c * local.z;
        let z = -c * local.x - s * local.z;
        self.origin + Vec3::new(x, local.y, z)
    }

    /// World metres to mine-local (the inverse of `to_world`).
    pub fn to_local(&self, world: Vec3) -> Vec3 {
        let d = world - self.origin;
        let (s, c) = self.yaw.sin_cos();
        Vec3::new(-s * d.x - c * d.z, d.y, c * d.x - s * d.z)
    }

    /// Axis-aligned world bounds (x, z) of the whole mine, without any margin.
    pub fn world_xz_bounds(&self, cfg: &MineConfig) -> (Vec2, Vec2) {
        let (lo, hi) = layout::all_bounds(cfg);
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

/// The placed mine: its layout data and where it stands. Stored once on the world generator.
#[derive(Debug, Clone)]
pub struct MinePlacement {
    pub cfg: MineConfig,
    pub site: MineSite,
}

impl MinePlacement {
    /// Ground height after the mouth pad: flat at the mouth height inside the pad, blended back
    /// to `natural` outside it. Applied as the last step of the terrain height.
    pub fn flatten(&self, x: f32, z: f32, natural: f32) -> f32 {
        let l = self.site.to_local(Vec3::new(x, 0.0, z));
        pad_height(natural, l.x, l.z, self.site.origin.y, &self.cfg)
    }

    /// True where scattered props (trees, rocks) must not stand: the pad grown by `propClearM`.
    pub fn clears_props(&self, x: f32, z: f32) -> bool {
        let l = self.site.to_local(Vec3::new(x, 0.0, z));
        let (centre, half) = pad_rect(&self.cfg, self.cfg.site.prop_clear_m);
        let d = (Vec2::new(l.x, l.z) - centre).abs();
        d.x <= half.x && d.y <= half.y
    }

    /// True inside the pad and its packed-dirt border (painted on the ground, MINE-2C).
    pub fn pad_border_contains(&self, x: f32, z: f32) -> bool {
        pad_border_contains(&self.cfg, &self.site, x, z)
    }
}

/// Height at mine-local (x, z) after the pad: `mouth_y` inside the pad rectangle (centre half a
/// pad out from the mouth on +X), blending to `natural` over `padBlendM` outside it.
pub fn pad_height(natural: f32, local_x: f32, local_z: f32, mouth_y: f32, cfg: &MineConfig) -> f32 {
    let (centre, half) = pad_rect(cfg, 0.0);
    let d = ((Vec2::new(local_x, local_z) - centre).abs() - half).max(Vec2::ZERO).length();
    let blend = cfg.site.pad_blend_m;
    if d >= blend {
        return natural;
    }
    mouth_y + (natural - mouth_y) * smooth_step(0.0, blend, d)
}

/// The flat pad as a mine-local rectangle (centre, half sizes): from `portalCutM` into the hill to
/// the far side of the pad, grown by `grow` metres on every side.
pub fn pad_rect(cfg: &MineConfig, grow: f32) -> (Vec2, Vec2) {
    let h = Vec2::from(cfg.site.pad_half_m);
    let cut = cfg.site.portal_cut_m;
    let centre = Vec2::new(h.x - cut * 0.5, 0.0);
    (centre, Vec2::new(h.x + cut * 0.5, h.y) + Vec2::splat(grow))
}

/// Terrain answers the search needs, in world metres.
pub struct SiteInputs<'a> {
    /// Ground height without the mine.
    pub natural: &'a dyn Fn(f32, f32) -> f32,
    pub is_mountain: &'a dyn Fn(f32, f32) -> bool,
    /// Water, lake shore, river bank, town, road or metro ground (too close to the pad to use).
    pub is_blocked: &'a dyn Fn(f32, f32) -> bool,
    /// Search centre (world x, z).
    pub centre: Vec2,
}

/// The chosen site. `fallback` is true when no candidate met every rule (the best one is used).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SiteSearch {
    pub site: MineSite,
    pub fallback: bool,
    pub score: f32,
}

/// Finds the mouth. Candidates are mountain-biome grid points, nearest first, each tried with every
/// yaw step. Sites that pass the hillside rule are ranked steepest first (in `riseStepM` steps),
/// nearest first within a step; the first that also meets the cover rule wins.
pub fn find_site(cfg: &MineConfig, seed: i32, inp: &SiteInputs) -> SiteSearch {
    let shape = CarvedShape::new(cfg, seed);
    let blocks = blocks_near_mine(cfg);
    let mut hits: Vec<(f32, MineSite)> = Vec::new();
    let mut steepest: Option<(f32, MineSite)> = None;
    for cand in candidates(cfg, inp.centre) {
        if !(inp.is_mountain)(cand.x, cand.y) {
            continue;
        }
        let mouth_y = (inp.natural)(cand.x, cand.y);
        for k in 0..cfg.site.yaw_steps {
            let yaw = k as f32 * TAU / cfg.site.yaw_steps as f32;
            let site = MineSite { origin: Vec3::new(cand.x, mouth_y, cand.y), yaw };
            if let Some(rise) = hill_face(cfg, &site, inp) {
                hits.push((rise, site));
            }
            let rise = face_rise(cfg, &site, inp);
            if steepest.is_none_or(|(b, _)| rise > b) {
                steepest = Some((rise, site));
            }
        }
    }
    let step = cfg.site.rise_step_m;
    hits.sort_by_key(|(rise, _)| std::cmp::Reverse((rise / step).floor() as i32));
    for (_, site) in &hits {
        let (fits, score) = check_cover(cfg, &shape, &blocks, inp, site);
        if fits {
            return SiteSearch { site: *site, fallback: false, score };
        }
    }
    if let Some((_, site)) = hits.first() {
        eprintln!("warning: mine site: no hillside spot passes the cover rule, using the steepest at {:?}", site.origin);
        return SiteSearch { site: *site, fallback: true, score: 0.0 };
    }
    if let Some((_, site)) = steepest {
        eprintln!("warning: mine site: no spot passes the hillside rule, using the steepest at {:?}", site.origin);
        return SiteSearch { site, fallback: true, score: 0.0 };
    }
    eprintln!("warning: mine site: no mountain spot near the search centre");
    let c = inp.centre;
    let site = MineSite { origin: Vec3::new(c.x, (inp.natural)(c.x, c.y), c.y), yaw: 0.0 };
    SiteSearch { site, fallback: true, score: 0.0 }
}

/// Grid points within the search radius, nearest to `centre` first.
fn candidates(cfg: &MineConfig, centre: Vec2) -> Vec<Vec2> {
    let (r, step) = (cfg.site.search_radius_m, cfg.site.step_m);
    let n = (r / step).ceil() as i32;
    let mut out = Vec::new();
    for i in -n..=n {
        for j in -n..=n {
            let off = Vec2::new(i as f32, j as f32) * step;
            if off.length() <= r {
                out.push(centre + off);
            }
        }
    }
    out.sort_by(|a, b| (*a - centre).length_squared().total_cmp(&(*b - centre).length_squared()));
    out
}

/// Whether one site meets the cover rule, and a score (passing cover samples) for the fallback.
fn check_cover(cfg: &MineConfig, shape: &CarvedShape, blocks: &[IVec3], inp: &SiteInputs, site: &MineSite) -> (bool, f32) {
    let min_cover = cfg.site.min_cover_m;
    let mut good = 0usize;
    let mut fits = true;
    cover_margins(cfg, shape, blocks, site, inp.natural, |_, margin| {
        if margin >= min_cover {
            good += 1;
            true
        } else {
            fits = false;
            false
        }
    });
    (fits, good as f32)
}

/// Mine-local points checked against the blocked rule: the mouth and a 3x3 grid over the pad.
pub(super) fn pad_points(cfg: &MineConfig) -> Vec<Vec2> {
    let h = Vec2::from(cfg.site.pad_half_m);
    let mut out = vec![Vec2::ZERO];
    for i in 0..3 {
        for j in 0..3 {
            out.push(Vec2::new(h.x * i as f32, h.y * (j as f32 - 1.0)));
        }
    }
    out
}

/// Cover rule, for each block column of the mine: calls `visit(local_xz, margin)` where margin is
/// the natural ground minus the top of the carved air (in metres). Samples within `exemptNearMouthM`
/// of the mouth, and columns with no air, are skipped. Stops early when `visit` returns false.
pub fn cover_margins(
    cfg: &MineConfig,
    shape: &CarvedShape,
    blocks: &[IVec3],
    site: &MineSite,
    natural: &dyn Fn(f32, f32) -> f32,
    mut visit: impl FnMut(Vec2, f32) -> bool,
) {
    let (bm, exempt) = (cfg.block_m, cfg.site.exempt_near_mouth_m);
    for b in blocks {
        let min = b.as_vec3() * bm;
        let max = min + Vec3::splat(bm);
        let mid = (min + max) * 0.5;
        let pts = [
            Vec2::new(min.x, min.z),
            Vec2::new(max.x, min.z),
            Vec2::new(min.x, max.z),
            Vec2::new(max.x, max.z),
            Vec2::new(mid.x, mid.z),
        ];
        for p in pts {
            if p.length() <= exempt {
                continue;
            }
            let Some(top) = carved_top(shape, p, min.y, max.y, cfg.voxel_m) else {
                continue;
            };
            let w = site.to_world(Vec3::new(p.x, 0.0, p.y));
            let margin = natural(w.x, w.z) - (site.origin.y + top);
            if !visit(p, margin) {
                return;
            }
        }
    }
}

/// Highest mine-local y in `[lo, hi]` (scanned down in `step`) where the point is air.
fn carved_top(shape: &CarvedShape, p: Vec2, lo: f32, hi: f32, step: f32) -> Option<f32> {
    let mut y = hi;
    while y >= lo {
        if shape.distance(Vec3::new(p.x, y, p.y)) < 0.0 {
            return Some(y);
        }
        y -= step;
    }
    None
}
