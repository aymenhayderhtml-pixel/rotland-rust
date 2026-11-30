//! The river boat (R50-08): the one free rowing boat on the `mire_creek` stretch. This file holds the
//! stretch (its arc length, the nearest river point), the water rule, the mooring spot and the exit spot.
//! The river's water and ground come from the world generator; the rowing rules are in `game_player`.

use std::cell::Cell;

use game::boats::{Boat, BoatConfig, RIVER_BOAT_ID, RiverBoatConfig, river_hull_fits};
use glam::Vec2;
use world::{River, WorldGenerator};

/// How many segments either side of the last hit the nearest-point search looks first (about 400 m).
const HINT_WINDOW_SEGMENTS: usize = 16;
/// Beyond this distance (m) from the hint the search gives up and looks along the whole river.
const HINT_MAX_DIST_M: f32 = 30.0;
/// Step (m) of the mooring scan from the river centre towards a bank.
// new: DECISIONS 2026-11-30 (scan step for the mooring spot, a tenth of a metre)
/// Step (m) along the stretch when looking for a mooring spot with room to row.
// new: DECISIONS 2026-11-30 (search step along the stretch, 2 m)
const MOOR_SEARCH_STEP_M: f32 = 2.0;
const MOOR_SCAN_STEP_M: f32 = 0.1;

/// One river stretch: a copy of the river's polyline with its arc length, and the stretch settings.
/// The last nearest segment is kept, so a boat that moves a little costs only a few segment tests.
#[derive(Clone, Debug)]
pub struct RiverReach {
    pub cfg: RiverBoatConfig,
    points: Vec<Vec2>,
    /// Arc length (m) at each point (`arc[0] == 0`).
    arc: Vec<f32>,
    widths: Vec<f32>,
    hint: Cell<usize>,
}

/// The nearest point of the river to a position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RiverHit {
    /// Distance (m) from the position to the river centre line.
    pub dist: f32,
    /// Arc length (m) of the nearest point along the river.
    pub arc: f32,
    /// River width (m) at that point.
    pub width: f32,
    /// Segment index of the hit.
    pub segment: usize,
}

impl RiverReach {
    /// Copies the river's polyline. `river` is found by name in `RiverNetwork::rivers()` by the caller.
    pub fn new(river: &River, cfg: RiverBoatConfig) -> Self {
        let mut arc = Vec::with_capacity(river.points.len());
        let mut total = 0.0f32;
        for (i, p) in river.points.iter().enumerate() {
            if i > 0 {
                total += (*p - river.points[i - 1]).length();
            }
            arc.push(total);
        }
        Self {
            cfg,
            points: river.points.clone(),
            arc,
            widths: river.widths.clone(),
            hint: Cell::new(0),
        }
    }

    /// Total length (m) of the river polyline.
    pub fn river_length_m(&self) -> f32 {
        self.arc.last().copied().unwrap_or(0.0)
    }

    /// Distance and arc of the closest point on one segment, with the width there.
    fn segment_hit(&self, i: usize, p: Vec2) -> RiverHit {
        let a = self.points[i];
        let b = self.points[i + 1];
        let ab = b - a;
        let len2 = ab.length_squared().max(1e-9);
        let t = ((p - a).dot(ab) / len2).clamp(0.0, 1.0);
        let q = a + ab * t;
        let seg_len = len2.sqrt();
        RiverHit {
            dist: (q - p).length(),
            arc: self.arc[i] + seg_len * t,
            width: self.widths[i] + (self.widths[i + 1] - self.widths[i]) * t,
            segment: i,
        }
    }

    /// The closest river point to `p`. Looks near the last hit first; the whole river only when
    /// the boat has moved far from it.
    pub fn nearest(&self, p: Vec2) -> Option<RiverHit> {
        let segs = self.points.len().checked_sub(1)?;
        if segs == 0 {
            return None;
        }
        let hint = self.hint.get().min(segs - 1);
        let lo = hint.saturating_sub(HINT_WINDOW_SEGMENTS);
        let hi = (hint + HINT_WINDOW_SEGMENTS).min(segs - 1);
        let best = (lo..=hi)
            .map(|i| self.segment_hit(i, p))
            .min_by(|a, b| a.dist.total_cmp(&b.dist))?;
        let best = if best.dist > HINT_MAX_DIST_M {
            (0..segs)
                .map(|i| self.segment_hit(i, p))
                .min_by(|a, b| a.dist.total_cmp(&b.dist))?
        } else {
            best
        };
        self.hint.set(best.segment);
        Some(best)
    }

    /// True when `p` lies on the stretch: its nearest river point is inside `[startM, endM]` and
    /// `p` is within half the river width (plus 1 m) of the centre line.
    pub fn in_stretch(&self, p: Vec2) -> bool {
        match self.nearest(p) {
            Some(hit) => {
                hit.arc >= self.cfg.start_m
                    && hit.arc <= self.cfg.end_m()
                    && hit.dist <= hit.width * 0.5 + 1.0
            }
            None => false,
        }
    }

    /// Centre point and downstream tangent at arc length `s` (clamped to the river).
    pub fn point_at_arc(&self, s: f32) -> (Vec2, Vec2) {
        let total = self.river_length_m();
        let s = s.clamp(0.0, total);
        let i = match self.arc.iter().position(|&a| a >= s) {
            Some(0) | None => 0,
            Some(k) => k - 1,
        }
        .min(self.points.len().saturating_sub(2));
        let a = self.points[i];
        let b = self.points[i + 1];
        let seg_len = (b - a).length().max(1e-6);
        let t = ((s - self.arc[i]) / seg_len).clamp(0.0, 1.0);
        (a + (b - a) * t, (b - a).normalize_or_zero())
    }

    /// Stretch start and end as arc lengths (m).
    pub fn stretch_arc(&self) -> (f32, f32) {
        (self.cfg.start_m, self.cfg.end_m())
    }
}

/// The yaw whose forward direction is `dir` (AGENTS rule 7: forward = (-sin yaw, -cos yaw)).
pub fn yaw_for_direction(dir: Vec2) -> f32 {
    (-dir.x).atan2(-dir.y)
}

/// The river water rule: the surface height where the river is deep enough, None elsewhere.
/// Depth is the surface minus the ground at the point (`data: river_boat.json minDepthM`).
pub fn river_water<'a>(
    wgen: &'a WorldGenerator,
    min_depth_m: f32,
) -> impl Fn(Vec2) -> Option<f32> + 'a {
    move |p: Vec2| {
        let level = wgen.rivers().water_at(p.x, p.y)?;
        (level - wgen.height(p.x, p.y) >= min_depth_m).then_some(level)
    }
}

/// The river surface under the boat centre (no depth rule: the boat may be on a bank, in its own
/// stretch). None when the centre is not over river water.
pub fn surface_at(wgen: &WorldGenerator, p: Vec2) -> Option<f32> {
    wgen.rivers().water_at(p.x, p.y)
}

/// The mooring spot: the stretch start plus `spawnNearStartM`, beside the bank with the smaller free
/// gap, `mooringGapM` in from the edge of the water the hull may use.
pub fn river_spot(reach: &RiverReach, wgen: &WorldGenerator, cfg: &BoatConfig) -> Boat {
    let first = reach.cfg.start_m + reach.cfg.spawn_near_start_m;
    let mut fallback: Option<Boat> = None;
    let mut s = first;
    while s <= first + reach.cfg.moor_search_m {
        let spot = moored_at(reach, wgen, cfg, s);
        if has_room_and_bank(reach, wgen, cfg, &spot) {
            return spot;
        }
        fallback.get_or_insert(spot);
        s += MOOR_SEARCH_STEP_M;
    }
    fallback.unwrap_or_else(|| moored_at(reach, wgen, cfg, first))
}

/// True when the boat has `moorRoomM` of clear water ahead and astern, and a dry bank in reach.
fn has_room_and_bank(reach: &RiverReach, wgen: &WorldGenerator, cfg: &BoatConfig, boat: &Boat) -> bool {
    let water = river_water(wgen, reach.cfg.min_depth_m);
    let in_stretch = |p: Vec2| reach.in_stretch(p);
    let fwd = boat.forward();
    let mut d = MOOR_SCAN_STEP_M * 5.0;
    while d <= reach.cfg.moor_room_m + 1e-3 {
        for p in [boat.pos + fwd * d, boat.pos - fwd * d] {
            if !river_hull_fits(p, boat.yaw, &water, &in_stretch, cfg) {
                return false;
            }
        }
        d += MOOR_SCAN_STEP_M * 5.0;
    }
    let (_, dry) = exit_point(boat, wgen, &reach.cfg, cfg);
    dry
}

/// The moored spot at arc length `arc`: the centre line there, the hull set `moorGapM` in from the
/// edge of the deep-enough water on the nearer bank, facing downstream.
fn moored_at(reach: &RiverReach, wgen: &WorldGenerator, cfg: &BoatConfig, arc: f32) -> Boat {
    let water = river_water(wgen, reach.cfg.min_depth_m);
    let in_stretch = |p: Vec2| reach.in_stretch(p);
    let (centre, tangent) = reach.point_at_arc(arc);
    let yaw = yaw_for_direction(tangent);
    let right = Vec2::new(-tangent.y, tangent.x);
    let max_out = |side: f32| -> f32 {
        let mut last = 0.0f32;
        let mut o = 0.0f32;
        while o <= 12.0 {
            let p = centre + right * side * o;
            if !river_hull_fits(p, yaw, &water, &in_stretch, cfg) {
                break;
            }
            last = o;
            o += MOOR_SCAN_STEP_M;
        }
        last
    };
    let (out_r, out_l) = (max_out(1.0), max_out(-1.0));
    // The side with the smaller free gap: the boat lies against that bank.
    let (side, out) = if out_r <= out_l { (1.0, out_r) } else { (-1.0, out_l) };
    // Stand off from the edge so the boat can row away (not pinned on the bank), yet the bank is in reach
    let gap = (out - reach.cfg.moor_gap_m).max(0.0);
    let pos = centre + right * side * gap;
    Boat {
        id: RIVER_BOAT_ID.to_string(),
        pos,
        yaw,
        speed: 0.0,
    }
}

/// Where the player lands when getting out: the nearest dry point on either side of the hull within
/// `exitDryWithinM` (dry = not river water). With no dry point, the water beside the boat.
pub fn exit_point(boat: &Boat, wgen: &WorldGenerator, cfg: &RiverBoatConfig, bw: &BoatConfig) -> (Vec2, bool) {
    let fwd = boat.forward();
    let right = Vec2::new(-fwd.y, fwd.x);
    let hw = bw.hull_half_width_m;
    let step = cfg.exit_side_step_m.max(0.1);
    let mut d = hw + step;
    while d - hw <= cfg.exit_dry_within_m + 1e-4 {
        for side in [1.0f32, -1.0] {
            let p = boat.pos + right * side * d;
            if surface_at(wgen, p).is_none() {
                return (p, true);
            }
        }
        d += step;
    }
    (boat.pos + right * (hw + step), false)
}

/// The boat's surface height for its floating model (the surface under its centre, or `fallback`).
pub fn float_height(wgen: &WorldGenerator, boat: &Boat, fallback: f32) -> f32 {
    surface_at(wgen, boat.pos).unwrap_or(fallback)
}

/// The river boat's stretch in the world (`data/river_boat.json`, found by river name). None when the
/// world has no river of that name.
pub fn reach_for_world(wgen: &WorldGenerator) -> Option<RiverReach> {
    let cfg = RiverBoatConfig::from_repo().unwrap_or_else(|e| {
        log::warn!("river_boat.json not loaded, using defaults: {e}");
        RiverBoatConfig::default()
    });
    let net = wgen.rivers();
    let idx = net.data().rivers.iter().position(|r| r.name == cfg.river_name)?;
    let river = net.rivers().get(idx)?;
    Some(RiverReach::new(river, cfg))
}
