//! Floor finding and the clutter of the mine (MINE-4C): crates, barrels, tables, drills, the danger
//! sign and the ladders. A spot is good when its footprint is air, it is clear of the walking path
//! along every tunnel centre line, and it does not overlap other kit. Pure and deterministic.

use glam::{Vec2, Vec3};

use super::config::MineConfig;
use super::dress::{ClutterRule, MineProp, LADDER};
use super::layout::{node_index, tunnel_ends};
use super::sdf::CarvedShape;
use crate::random::DotnetRandom;

/// The carved shape of the whole mine, asked for floors and air.
pub struct Floor {
    shape: CarvedShape,
    margin: f32,
}

impl Floor {
    pub fn new(cfg: &MineConfig, seed: i32) -> Self {
        Self { shape: CarvedShape::new(cfg, seed), margin: cfg.dress.air_margin_m }
    }

    /// Carved distance at `p` (negative in air, positive in rock).
    pub fn distance(&self, p: Vec3) -> f32 {
        self.shape.distance(p)
    }

    /// True when `p` is air with the margin to spare.
    pub fn is_air(&self, p: Vec3) -> bool {
        self.shape.distance(p) < -self.margin
    }

    /// The floor under (x, z): marches down from `start_y` (which must be air) for `depth_m` and
    /// returns the height where air meets rock. None when `start_y` is rock or no floor is found.
    pub fn floor_y(&self, x: f32, z: f32, start_y: f32, depth_m: f32) -> Option<f32> {
        self.floor_y_step(x, z, start_y, depth_m, 0.1) // new: DECISIONS 2026-12-08 (mine)
    }

    /// `floor_y` with a chosen march step (the detail pass uses a coarser one: it asks many times).
    pub fn floor_y_step(&self, x: f32, z: f32, start_y: f32, depth_m: f32, step: f32) -> Option<f32> {
        let at = |y: f32| Vec3::new(x, y, z);
        if self.shape.distance(at(start_y)) >= 0.0 {
            return None;
        }
        let step = step.max(1e-3);
        let end = start_y - depth_m;
        let mut hi = start_y;
        while hi > end {
            let lo = hi - step;
            if self.shape.distance(at(lo)) >= 0.0 {
                let (mut air, mut rock) = (hi, lo);
                for _ in 0..8 { // new: DECISIONS 2026-12-08 (mine)
                    let mid = 0.5 * (air + rock);
                    if self.shape.distance(at(mid)) < 0.0 {
                        air = mid;
                    } else {
                        rock = mid;
                    }
                }
                return Some(0.5 * (air + rock));
            }
            hi = lo;
        }
        None
    }

    /// The ceiling over (x, z): marches up from `start_y` (which must be air) for at most
    /// `height_m` and returns the last air height before rock. None when no ceiling is found.
    pub fn ceiling_y(&self, x: f32, z: f32, start_y: f32, height_m: f32, step: f32) -> Option<f32> {
        let at = |y: f32| Vec3::new(x, y, z);
        if self.shape.distance(at(start_y)) >= 0.0 {
            return None;
        }
        let step = step.max(1e-3);
        let end = start_y + height_m;
        let mut y = start_y;
        while y < end {
            let next = y + step;
            if self.shape.distance(at(next)) >= 0.0 {
                let (mut air, mut rock) = (y, next);
                for _ in 0..8 { // new: DECISIONS 2026-12-08 (mine)
                    let mid = 0.5 * (air + rock);
                    if self.shape.distance(at(mid)) < 0.0 {
                        air = mid;
                    } else {
                        rock = mid;
                    }
                }
                return Some(air);
            }
            y = next;
        }
        None
    }
}

/// Every tunnel centre line in the mine, as horizontal segments (local x, z).
pub(super) fn tunnel_segments(cfg: &MineConfig) -> Vec<(Vec2, Vec2)> {
    (0..cfg.tunnels.len())
        .map(|t| {
            let (a, b) = tunnel_ends(cfg, t);
            (Vec2::new(a.x, a.z), Vec2::new(b.x, b.z))
        })
        .collect()
}

/// Distance from a point to a segment (horizontal).
pub(super) fn dist_to_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    (p - (a + ab * t)).length()
}

/// The clutter of every rule: each piece goes at a free spot inside its node.
pub fn clutter(cfg: &MineConfig, floor: &Floor, rng: &mut DotnetRandom, out: &mut Vec<MineProp>) {
    let segs = tunnel_segments(cfg);
    let mut occupied: Vec<(Vec2, f32)> = Vec::new();
    for rule in &cfg.dress.clutter {
        let Some(ni) = node_index(cfg, &rule.node) else { continue };
        let node = &cfg.nodes[ni];
        let centre = Vec3::from_array(node.pos);
        let mut spots = candidates(cfg, floor, ni, rule, &segs);
        if rule.nearest {
            let c = Vec2::new(centre.x, centre.z);
            let xz = |p: Vec3| Vec2::new(p.x, p.z);
            spots.sort_by(|a, b| (xz(a.0) - c).length().total_cmp(&(xz(b.0) - c).length()));
        } else {
            shuffle(&mut spots, rng);
            spots.sort_by_key(|s| !s.1);
        }
        let mut placed = 0;
        for (p, _) in spots {
            if placed >= rule.count {
                break;
            }
            let xz = Vec2::new(p.x, p.z);
            if occupied.iter().any(|(o, r)| (*o - xz).length() < r + rule.radius_m + 0.1) { // new: DECISIONS 2026-12-08 (mine)
                continue;
            }
            let front = (Vec2::new(centre.x, centre.z) - xz).normalize_or(Vec2::X);
            occupied.push((xz, rule.radius_m));
            out.push(MineProp { model: rule.model.clone(), local: p, front, part: ni });
            placed += 1;
        }
    }
}

/// Spots in a node (grid over its box, inset): (floor point, against a wall) for every spot whose
/// footprint is air and that keeps the walking path clear.
fn candidates(cfg: &MineConfig, floor: &Floor, ni: usize, rule: &ClutterRule, segs: &[(Vec2, Vec2)]) -> Vec<(Vec3, bool)> {
    let dc = &cfg.dress;
    let node = &cfg.nodes[ni];
    let c = Vec3::from_array(node.pos);
    let s = Vec3::from_array(node.size);
    let half = Vec2::new(s.x - dc.inset_m, s.z - dc.inset_m).max(Vec2::ZERO);
    let step = dc.grid_step_m;
    let r = rule.radius_m;
    let path = cfg.dress.clear_path_m * 0.5 + r;
    let mut out = Vec::new();
    let nx = (2.0 * half.x / step).floor() as i32;
    let nz = (2.0 * half.y / step).floor() as i32;
    for i in 0..=nx {
        for j in 0..=nz {
            let x = c.x - half.x + i as f32 * step;
            let z = c.z - half.y + j as f32 * step;
            let Some(y) = floor.floor_y(x, z, c.y, s.y * 2.0 + 2.0) else { continue };
            let base = Vec3::new(x, y, z);
            let corners = [Vec2::new(1.0, 1.0), Vec2::new(1.0, -1.0), Vec2::new(-1.0, 1.0), Vec2::new(-1.0, -1.0)];
            let footprint_air = corners.iter().all(|k| {
                let q = base + Vec3::new(k.x, 0.2, k.y) * (r * std::f32::consts::FRAC_1_SQRT_2); // new: DECISIONS 2026-12-08 (mine)
                floor.is_air(q)
            });
            if !footprint_air {
                continue;
            }
            let xz = Vec2::new(x, z);
            if segs.iter().any(|(a, b)| dist_to_segment(xz, *a, *b) < path) {
                continue;
            }
            let wall = (0..8).any(|k| { // new: DECISIONS 2026-12-08 (mine)
                let ang = k as f32 * std::f32::consts::FRAC_PI_4;
                let q = base + Vec3::new(ang.cos(), 0.2, ang.sin()) * (r + dc.wall_near_m); // new: DECISIONS 2026-12-08 (mine)
                floor.distance(q) >= 0.0
            });
            out.push((base, wall));
        }
    }
    out
}

/// Fisher-Yates shuffle with the seeded generator (the same picture every run).
pub(super) fn shuffle<T>(items: &mut [T], rng: &mut DotnetRandom) {
    for i in (1..items.len()).rev() {
        let j = (rng.next_double() * (i + 1) as f64) as usize;
        items.swap(i, j.min(i));
    }
}

/// One ladder per node in `ladderNodes`: it stands on the floor against the first wall found from
/// the node centre along a random direction, facing back into the room.
pub fn ladders(cfg: &MineConfig, floor: &Floor, rng: &mut DotnetRandom, out: &mut Vec<MineProp>) {
    for name in &cfg.dress.ladder_nodes {
        let Some(ni) = node_index(cfg, name) else { continue };
        let node = &cfg.nodes[ni];
        let c = Vec3::from_array(node.pos);
        let s = Vec3::from_array(node.size);
        let reach = s.x.max(s.z) * 2.0 + 2.0;
        for _ in 0..60 { // new: DECISIONS 2026-12-08 (mine)
            let ang = (rng.next_double() * std::f64::consts::TAU) as f32;
            let u = Vec2::new(ang.cos(), ang.sin());
            let Some(hit) = first_rock(floor, c, u, reach) else { continue };
            let wall = Vec2::new(c.x, c.z) + u * (hit - cfg.dress.ladder_gap_m); // new: DECISIONS 2026-12-08 (mine)
            let Some(y) = floor.floor_y(wall.x, wall.y, c.y, s.y * 2.0 + 2.0) else { continue };
            let at = Vec3::new(wall.x, y, wall.y);
            let front_pt = at - Vec3::new(u.x, 0.0, u.y) * 0.4 + Vec3::Y * 1.0; // new: DECISIONS 2026-12-08 (mine)
            if !floor.is_air(at + Vec3::Y * 1.0) || !floor.is_air(front_pt) {
                continue;
            }
            out.push(MineProp { model: LADDER.into(), local: at, front: -u, part: ni });
            break;
        }
    }
}

/// Distance from `from` along `u` (horizontal, at the node's height) to the first rock, or None.
pub(super) fn first_rock(floor: &Floor, from: Vec3, u: Vec2, reach: f32) -> Option<f32> {
    let mut d = 0.5;
    while d < reach {
        let q = from + Vec3::new(u.x, 0.0, u.y) * d;
        if floor.distance(q) >= 0.0 {
            return Some(d);
        }
        d += 0.25;
    }
    None
}
