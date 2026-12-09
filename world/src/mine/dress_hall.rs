//! Big hall set pieces (MINE-8E): the office, hoist, cage, generator, ore chute, sorting table,
//! stairs and walkway in the halls and caverns. Every piece stands on the carved floor, keeps the
//! walking path and the rail line clear, sits in the outer wall band and does not overlap the kit
//! already placed (or another set piece). Pure and deterministic. Numbers: `dress.hall` in
//! data/mine.json; the models and their sizes are the MINE-8D kit (tools/blender/hq/mine_hall.py).

use std::collections::BTreeMap;

use glam::{Vec2, Vec3};
use serde::Deserialize;

use super::config::{MineConfig, NodeKind};
use super::dress::MineProp;
use super::dress_clutter::{dist_to_segment, Floor};
use super::layout::{node_index, tunnel_ends, tunnel_nodes};

/// The `hall` block of data/mine.json `dress`: the set pieces of the halls and caverns.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HallConfig {
    pub grid_step_m: f32,
    pub footprint_lift_m: f32,
    pub wall_frac: f32,
    pub max_bury_m: f32,
    pub max_float_m: f32,
    pub piece_gap_m: f32,
    pub rail_gap_m: f32,
    pub chute_rail_max_m: f32,
    pub near_max_m: f32,
    pub walkway_gap_m: f32,
    pub stairs_gap_m: f32,
    pub stairs_back_m: f32,
    pub stairs_front_m: f32,
    pub radius_m: BTreeMap<String, f32>,
    pub size_m: BTreeMap<String, PlanSize>,
    /// Which models are long: their footprint is a segment along this axis, not a circle.
    pub segments: BTreeMap<String, SegmentAxis>,
    /// The standing kit already in the mine (clutter, carts, the ladder) and its footprint radius.
    pub existing_radius_m: BTreeMap<String, f32>,
    pub plans: Vec<HallPlan>,
}

/// The plan size of one model: `width` along its X axis, `depth` along its front (Y).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanSize {
    pub width_m: f32,
    pub depth_m: f32,
}

/// The axis a long model's footprint runs along.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SegmentAxis {
    Side,
    Front,
}

/// What one node gets, in placement order (run, wall, near pairs, rail).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HallPlan {
    pub node: String,
    #[serde(default)]
    pub run: Option<RunPlan>,
    #[serde(default)]
    pub wall: Vec<String>,
    /// `[piece, target]`: the piece is placed against the target's side.
    #[serde(default)]
    pub near: Vec<[String; 2]>,
    #[serde(default)]
    pub rail: Vec<String>,
}

/// A walkway run along one wall, with stairs at its far end.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunPlan {
    pub walkway: String,
    pub stairs: String,
    pub walkway_count: usize,
    pub stairs_count: usize,
}

impl HallConfig {
    fn radius(&self, model: &str) -> f32 {
        self.radius_m.get(model).copied().unwrap_or(1.0)
    }

    fn size(&self, model: &str) -> Vec2 {
        self.size_m.get(model).map(|s| Vec2::new(s.width_m, s.depth_m)).unwrap_or(Vec2::ZERO)
    }
}

/// A floor footprint in plan: a circle or a capsule (a segment with a half width).
#[derive(Debug, Clone, Copy)]
pub(super) enum Foot {
    Circle { c: Vec2, r: f32 },
    Segment { a: Vec2, b: Vec2, r: f32 },
}

impl Foot {
    fn radius(&self) -> f32 {
        match *self {
            Foot::Circle { r, .. } | Foot::Segment { r, .. } => r,
        }
    }

    /// Free gap between the two footprints (negative when they overlap).
    pub(super) fn gap(&self, other: &Foot) -> f32 {
        let d = match (*self, *other) {
            (Foot::Circle { c: a, .. }, Foot::Circle { c: b, .. }) => a.distance(b),
            (Foot::Circle { c, .. }, Foot::Segment { a, b, .. })
            | (Foot::Segment { a, b, .. }, Foot::Circle { c, .. }) => dist_to_segment(c, a, b),
            (Foot::Segment { a, b, .. }, Foot::Segment { a: c, b: d, .. }) => segment_distance(a, b, c, d),
        };
        d - self.radius() - other.radius()
    }
}

/// The footprint of one prop, when the hall config knows its shape (existing kit or a set piece).
pub(super) fn prop_foot(cfg: &MineConfig, p: &MineProp) -> Option<Foot> {
    let hc = &cfg.dress.hall;
    let c = Vec2::new(p.local.x, p.local.z);
    let front = Vec2::new(p.front.x, p.front.y);
    if let Some(axis) = hc.segments.get(&p.model) {
        let side = Vec2::new(-front.y, front.x);
        let size = hc.size(&p.model);
        return Some(match axis {
            SegmentAxis::Side => {
                let half = (size.x * 0.5 - size.y * 0.5).max(0.0);
                Foot::Segment { a: c - side * half, b: c + side * half, r: size.y * 0.5 }
            }
            SegmentAxis::Front => {
                let r = size.x * 0.5;
                Foot::Segment {
                    a: c - front * (hc.stairs_back_m - r).max(0.0),
                    b: c + front * (hc.stairs_front_m - r).max(0.0),
                    r,
                }
            }
        });
    }
    let r = hc.radius_m.get(&p.model).or_else(|| hc.existing_radius_m.get(&p.model)).copied()?;
    Some(Foot::Circle { c, r })
}

/// Sample points of a footprint: the centre of a circle, or points along a capsule.
pub(super) fn foot_samples(foot: &Foot) -> Vec<(Vec2, f32)> {
    match *foot {
        Foot::Circle { c, r } => vec![(c, r)],
        Foot::Segment { a, b, r } => {
            let n = ((b - a).length() / 0.5).ceil().max(1.0) as usize; // sample every 0.5 m
            (0..=n).map(|i| (a + (b - a) * (i as f32 / n as f32), r)).collect()
        }
    }
}

/// Places the hall set pieces after the rest of the kit is in `out`.
pub fn hall(cfg: &MineConfig, floor: &Floor, out: &mut Vec<MineProp>) {
    let mut placed: Vec<(usize, Foot)> = out.iter().filter_map(|p| prop_foot(cfg, p).map(|f| (p.part, f))).collect();
    for plan in &cfg.dress.hall.plans {
        let Some(node) = node_index(cfg, &plan.node) else { continue };
        if !matches!(cfg.nodes[node].kind, NodeKind::Hall | NodeKind::Cavern) {
            continue;
        }
        let mut hall = Hall::new(cfg, floor, node, &mut placed, out);
        hall.place_plan(plan);
    }
}

/// How one piece is placed.
#[derive(Clone, Copy)]
enum Mode {
    /// Against a wall, front to the open floor.
    Wall,
    /// Against a wall, within `nearMaxM` of a target point.
    Near(Vec3),
    /// Against a wall beside the rail line, front to the rails.
    Rail,
}

/// One hall or cavern being dressed.
struct Hall<'a> {
    cfg: &'a MineConfig,
    floor: &'a Floor,
    node: usize,
    centre: Vec3,
    half: Vec3,
    rails: Vec<(Vec2, Vec2)>,
    placed: &'a mut Vec<(usize, Foot)>,
    out: &'a mut Vec<MineProp>,
}

/// A floor spot that passed the layout rules.
struct Spot {
    local: Vec3,
    front: Vec2,
    rail: f32,
}

impl<'a> Hall<'a> {
    fn new(
        cfg: &'a MineConfig,
        floor: &'a Floor,
        node: usize,
        placed: &'a mut Vec<(usize, Foot)>,
        out: &'a mut Vec<MineProp>,
    ) -> Self {
        let n = &cfg.nodes[node];
        Self {
            cfg,
            floor,
            node,
            centre: Vec3::from_array(n.pos),
            half: Vec3::from_array(n.size),
            rails: rail_segments(cfg, node),
            placed,
            out,
        }
    }

    fn radius(&self, model: &str) -> f32 {
        self.cfg.dress.hall.radius(model)
    }

    fn size(&self, model: &str) -> Vec2 {
        self.cfg.dress.hall.size(model)
    }

    /// Normalised plan radius: 0 at the node centre, 1 at its box edge.
    fn k_at(&self, p: Vec2) -> f32 {
        ((p - Vec2::new(self.centre.x, self.centre.z)) / Vec2::new(self.half.x, self.half.z)).length()
    }

    /// The nearest rail point to `p`.
    fn rail_at(&self, p: Vec2) -> (f32, Vec2) {
        let mut best = (f32::MAX, p);
        for (a, b) in &self.rails {
            let q = closest_on_segment(p, *a, *b);
            let d = (q - p).length();
            if d < best.0 {
                best = (d, q);
            }
        }
        best
    }

    /// The grid of spots over the node box, inset by `dress.insetM`.
    fn grid(&self) -> Vec<Vec2> {
        let half = Vec2::new(self.half.x - self.cfg.dress.inset_m, self.half.z - self.cfg.dress.inset_m).max(Vec2::ZERO);
        let step = self.cfg.dress.hall.grid_step_m.max(1e-3);
        let nx = (2.0 * half.x / step).floor() as i32;
        let nz = (2.0 * half.y / step).floor() as i32;
        let mut out = Vec::new();
        for i in 0..=nx {
            for j in 0..=nz {
                out.push(Vec2::new(
                    self.centre.x - half.x + i as f32 * step,
                    self.centre.z - half.y + j as f32 * step,
                ));
            }
        }
        out
    }

    /// One spot if the floor, the path, the rails and the wall band all accept it.
    fn spot_at(&self, x: f32, z: f32, model: &str, wall: bool, face_rail: bool) -> Option<Spot> {
        let hc = &self.cfg.dress.hall;
        let r = self.radius(model);
        let xz = Vec2::new(x, z);
        let centre = Vec2::new(self.centre.x, self.centre.z);
        let k = self.k_at(xz);
        if wall && k < hc.wall_frac {
            return None;
        }
        let y = self.floor.floor_y_step(x, z, self.centre.y, self.half.y * 2.0 + 2.0, 0.5)?;
        if !self.floor.is_air(Vec3::new(x, y + hc.footprint_lift_m, z)) {
            return None;
        }
        if !path_clear(self.cfg, self.node, xz, r) {
            return None;
        }
        let (rail, rail_at) = self.rail_at(xz);
        if rail < hc.rail_gap_m + r {
            return None;
        }
        let front = if face_rail {
            (rail_at - xz).normalize_or(centre - xz)
        } else {
            (centre - xz).normalize_or(Vec2::X)
        };
        let side = Vec2::new(-front.y, front.x);
        let size = self.size(model);
        let mut lo = y;
        let mut hi = y;
        for sx in [-1.0, 1.0] {
            for sf in [-1.0, 1.0] {
                let q = xz + side * (sx * size.x * 0.5) + front * (sf * size.y * 0.5);
                let f = self.floor.floor_y_step(q.x, q.y, y + hc.max_bury_m, self.half.y * 2.0 + 4.0, 0.5)?;
                lo = lo.min(f);
                hi = hi.max(f);
            }
        }
        if hi - y > hc.max_bury_m || y - lo > hc.max_float_m {
            return None;
        }
        Some(Spot { local: Vec3::new(x, y, z), front, rail })
    }

    /// True when every sample of `foot` keeps the walking path and the rail line clear.
    fn foot_clear(&self, foot: &Foot) -> bool {
        let hc = &self.cfg.dress.hall;
        for (p, r) in foot_samples(foot) {
            if !path_clear(self.cfg, self.node, p, r) {
                return false;
            }
            let rail = hc.rail_gap_m + r;
            if self.rails.iter().any(|(a, b)| dist_to_segment(p, *a, *b) < rail) {
                return false;
            }
        }
        true
    }

    /// True when `foot` keeps the piece gap from every placed piece of this node.
    fn clear(&self, foot: &Foot) -> bool {
        let gap = self.cfg.dress.hall.piece_gap_m;
        self.placed.iter().filter(|(part, _)| *part == self.node).all(|(_, other)| foot.gap(other) >= gap)
    }

    fn push(&mut self, model: &str, local: Vec3, front: Vec2, foot: Foot) {
        self.placed.push((self.node, foot));
        self.out.push(MineProp { model: model.into(), local, front, part: self.node });
    }

    fn place_plan(&mut self, plan: &HallPlan) {
        if let Some(run) = &plan.run {
            self.place_run(run);
        }
        for model in &plan.wall {
            self.place(model, Mode::Wall);
        }
        for pair in &plan.near {
            match self.last_of(&pair[1]) {
                Some(at) => {
                    self.place(&pair[0], Mode::Near(at));
                }
                None => {
                    self.place(&pair[0], Mode::Wall);
                }
            }
        }
        for model in &plan.rail {
            self.place(model, Mode::Rail);
        }
    }

    /// The origin of the last placed piece of this model in this node.
    fn last_of(&self, model: &str) -> Option<Vec3> {
        self.out.iter().rev().find(|p| p.part == self.node && p.model == model).map(|p| p.local)
    }

    /// Places one piece; falls back to the plain wall rule when the preferred spots are taken.
    fn place(&mut self, model: &str, mode: Mode) -> bool {
        let mut points = self.grid();
        match mode {
            Mode::Wall => points.sort_by(|a, b| self.k_at(*a).total_cmp(&self.k_at(*b))),
            Mode::Near(p) => {
                let t = Vec2::new(p.x, p.z);
                points.retain(|q| q.distance(t) <= self.cfg.dress.hall.near_max_m);
                points.sort_by(|a, b| a.distance(t).total_cmp(&b.distance(t)));
            }
            Mode::Rail => points.sort_by(|a, b| self.rail_at(*a).0.total_cmp(&self.rail_at(*b).0)),
        }
        let rail = matches!(mode, Mode::Rail);
        for xz in points {
            let Some(s) = self.spot_at(xz.x, xz.y, model, true, rail) else { continue };
            if rail && s.rail > self.cfg.dress.hall.chute_rail_max_m {
                continue;
            }
            let foot = Foot::Circle { c: xz, r: self.radius(model) };
            if self.foot_clear(&foot) && self.clear(&foot) {
                self.push(model, s.local, s.front, foot);
                return true;
            }
        }
        match mode {
            Mode::Wall => false,
            Mode::Near(_) | Mode::Rail => self.place(model, Mode::Wall),
        }
    }

    /// Places the walkway sections along one wall, then the stairs at the far end.
    fn place_run(&mut self, run: &RunPlan) -> bool {
        let mut points = self.grid();
        points.sort_by(|a, b| self.k_at(*a).total_cmp(&self.k_at(*b)));
        for p in points {
            let Some(s) = self.spot_at(p.x, p.y, &run.walkway, true, false) else { continue };
            let along = Vec2::new(-s.front.y, s.front.x);
            for dir in [along, -along] {
                if self.try_run(run, p, dir, s.front) {
                    return true;
                }
            }
        }
        false
    }

    fn try_run(&mut self, run: &RunPlan, p1: Vec2, dir: Vec2, front: Vec2) -> bool {
        let hc = &self.cfg.dress.hall;
        let length = self.size(&run.walkway).x;
        let half_w = self.size(&run.walkway).y * 0.5;
        let half_s = self.size(&run.stairs).x * 0.5;
        let count = run.walkway_count.max(1);
        let mut locals = Vec::new();
        let mut feet = Vec::new();
        for i in 0..count {
            let p = p1 + dir * (i as f32 * (length + hc.walkway_gap_m));
            let Some(s) = self.spot_at(p.x, p.y, &run.walkway, true, false) else { return false };
            let foot = Foot::Segment { a: p - dir * (length * 0.5), b: p + dir * (length * 0.5), r: half_w };
            if !self.foot_clear(&foot) || !self.clear(&foot) {
                return false;
            }
            locals.push(s.local);
            feet.push(foot);
        }
        let last = p1 + dir * ((count - 1) as f32 * (length + hc.walkway_gap_m));
        let top = last + dir * (length * 0.5);
        let at = top + dir * (hc.stairs_gap_m + hc.stairs_back_m);
        let Some(st) = self.spot_at(at.x, at.y, &run.stairs, false, false) else { return false };
        let foot = Foot::Segment { a: at - dir * hc.stairs_back_m, b: at + dir * hc.stairs_front_m, r: half_s };
        if !self.foot_clear(&foot) || !self.clear(&foot) {
            return false;
        }
        for (local, foot) in locals.into_iter().zip(feet) {
            self.push(&run.walkway, local, front, foot);
        }
        self.push(&run.stairs, st.local, dir, foot);
        true
    }
}

/// Every tunnel centre line that touches `node` (for the rail rule).
fn node_segments(cfg: &MineConfig, node: usize) -> Vec<(Vec2, Vec2)> {
    (0..cfg.tunnels.len())
        .filter(|&t| {
            let (a, b) = tunnel_nodes(cfg, t);
            a == node || b == node
        })
        .map(|t| {
            let (a, b) = tunnel_ends(cfg, t);
            (Vec2::new(a.x, a.z), Vec2::new(b.x, b.z))
        })
        .collect()
}

/// The rail lines of `node`: the hall's own straight line, or the tunnels that open into it.
pub(super) fn rail_segments(cfg: &MineConfig, node: usize) -> Vec<(Vec2, Vec2)> {
    if node_index(cfg, &cfg.dress.rail_node) == Some(node) {
        let n = &cfg.nodes[node];
        let c = Vec3::from_array(n.pos);
        let s = Vec3::from_array(n.size);
        let along_x = s.x >= s.z;
        let half = if along_x { s.x } else { s.z } - cfg.dress.inset_m;
        let u = if along_x { Vec2::X } else { Vec2::Y };
        let at = Vec2::new(c.x, c.z);
        return vec![(at - u * half, at + u * half)];
    }
    node_segments(cfg, node)
}

/// The point of the segment `a`-`b` nearest to `p`.
fn closest_on_segment(p: Vec2, a: Vec2, b: Vec2) -> Vec2 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    a + ab * t
}

/// True when a footprint of `radius` at plan `p` keeps the walking path clear: the 2D distance to
/// every tunnel centre line whose floor is at this node's level (a ramp far above or below is no
/// obstacle for the hall floor).
pub(super) fn path_clear(cfg: &MineConfig, node: usize, p: Vec2, r: f32) -> bool {
    let n = &cfg.nodes[node];
    let c = Vec3::from_array(n.pos);
    let half_y = n.size[1];
    let need = cfg.dress.clear_path_m * 0.5 + r;
    (0..cfg.tunnels.len()).all(|t| {
        let (a, b) = tunnel_ends(cfg, t);
        if c.y < a.y.min(b.y) - half_y || c.y > a.y.max(b.y) + half_y {
            return true;
        }
        dist_to_segment(p, Vec2::new(a.x, a.z), Vec2::new(b.x, b.z)) >= need
    })
}

/// Distance between two segments.
fn segment_distance(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> f32 {
    if segments_cross(a, b, c, d) {
        return 0.0;
    }
    dist_to_segment(a, c, d)
        .min(dist_to_segment(b, c, d))
        .min(dist_to_segment(c, a, b))
        .min(dist_to_segment(d, a, b))
}

/// True when the two segments cross or touch.
fn segments_cross(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> bool {
    let ab = b - a;
    let cd = d - c;
    let den = ab.perp_dot(cd);
    if den.abs() < 1e-6 {
        return false;
    }
    let t = (c - a).perp_dot(cd) / den;
    let u = (c - a).perp_dot(ab) / den;
    (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)
}
