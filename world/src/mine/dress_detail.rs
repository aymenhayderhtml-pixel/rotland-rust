//! The mine's detail props (MINE-8B): the second dressing pass that adds the small stuff on top of
//! the kit: stalactites on ceilings, wall lagging, vent pipes along the drifts, chains in the halls,
//! buckets, floor lanterns, small rock scatter, puddles and corner braces. Pure and deterministic
//! (one seeded generator), placed on the carved shape (floor found by marching down, ceiling by
//! marching up). Densities are the `detail` block of data/mine.json `dress`.

use glam::{Vec2, Vec3};
use serde::Deserialize;

use super::config::{MineConfig, NodeKind, Ore, TunnelStyle};
use super::dress::{tunnel_front, MineProp, SUPPORT, SUPPORT_OLD};
use super::dress_clutter::{dist_to_segment, first_rock, shuffle, tunnel_segments, Floor};
use super::layout::{node_index, tunnel_ends};
use crate::random::DotnetRandom;

pub const STALACTITES: &str = "mine_stalactites";
pub const LAGGING: &str = "mine_lagging";
pub const VENT_PIPE: &str = "mine_vent_pipe";
pub const CHAIN: &str = "mine_chain";
pub const BUCKET: &str = "mine_bucket";
pub const LANTERN: &str = "mine_lantern_floor";
pub const ROCKS: &str = "mine_rocks_small";
pub const PUDDLE: &str = "mine_puddle";
pub const BRACE: &str = "mine_brace";

/// The `detail` block of data/mine.json `dress`: how dense each detail kind is and the footprint
/// radius each one keeps clear of the walking path.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetailConfig {
    pub stalactite_spacing_m: f32,
    pub stalactite_chance: f32,
    pub lagging_spacing_m: f32,
    pub lagging_chance: f32,
    pub lagging_radius_m: f32,
    pub vent_piece_m: f32,
    pub vent_drop_m: f32,
    pub chain_spacing_m: f32,
    pub chain_chance: f32,
    pub bucket_every: usize,
    pub bucket_side_m: f32,
    pub bucket_radius_m: f32,
    pub lantern_count: usize,
    pub lantern_radius_m: f32,
    pub rocks_spacing_m: f32,
    pub rocks_chance: f32,
    pub rocks_radius_m: f32,
    pub rocks_per_ore: usize,
    pub puddle_count: usize,
    pub puddle_radius_m: f32,
    pub puddle_step_m: f32,
    pub brace_every: usize,
    pub brace_offset_m: f32,
    pub brace_radius_m: f32,
}

/// The shared state of the detail pass: the config, the carved shape, and every tunnel centre line
/// (for the clear path rule).
struct Detail<'a> {
    cfg: &'a MineConfig,
    floor: &'a Floor,
    segs: Vec<(Vec2, Vec2)>,
}

/// Places every detail prop of the mine on top of the kit already in `out`.
pub fn detail(cfg: &MineConfig, floor: &Floor, seed: i32, rng: &mut DotnetRandom, out: &mut Vec<MineProp>) {
    let supports: Vec<MineProp> =
        out.iter().filter(|p| p.model == SUPPORT || p.model == SUPPORT_OLD).cloned().collect();
    let ctx = Detail { cfg, floor, segs: tunnel_segments(cfg) };
    ctx.stalactites(rng, out);
    ctx.chains(rng, out);
    ctx.lagging(rng, out);
    ctx.vent_pipes(out);
    ctx.floor_bits(seed, rng, &supports, out);
    ctx.braces(rng, &supports, out);
}

impl Detail<'_> {
    /// True when `xz` keeps the walking path clear of a footprint of `radius`.
    fn clear_of_path(&self, xz: Vec2, radius: f32) -> bool {
        let need = self.cfg.dress.clear_path_m * 0.5 + radius;
        self.segs.iter().all(|(a, b)| dist_to_segment(xz, *a, *b) >= need)
    }

    /// The floor under (x, z), searched from `start_y` (air).
    fn floor_at(&self, x: f32, z: f32, start_y: f32, depth: f32) -> Option<f32> {
        self.floor.floor_y_step(x, z, start_y, depth, 0.5)
    }

    /// A ceiling spot over (x, z) with a chance roll and an air check below it.
    fn ceiling(&self, rng: &mut DotnetRandom, x: f32, z: f32, start_y: f32, height: f32, chance: f32) -> Option<Vec3> {
        if rng.next_double() >= f64::from(chance) {
            return None;
        }
        let ceil = self.floor.ceiling_y(x, z, start_y, height, 0.5)?;
        if !self.floor.is_air(Vec3::new(x, ceil - 0.25, z)) {
            return None;
        }
        Some(Vec3::new(x, ceil, z))
    }

    /// Stalactites hung from the ceilings of halls, caverns and natural cave tunnels.
    fn stalactites(&self, rng: &mut DotnetRandom, out: &mut Vec<MineProp>) {
        let d = &self.cfg.dress.detail;
        let spacing = d.stalactite_spacing_m.max(0.5); // new: DECISIONS 2026-12-09 (mine detail) (guard)
        for (ni, node) in self.cfg.nodes.iter().enumerate() {
            if !matches!(node.kind, NodeKind::Hall | NodeKind::Cavern) {
                continue;
            }
            let c = Vec3::from_array(node.pos);
            let s = Vec3::from_array(node.size);
            let hx = (s.x - 2.0).max(0.0); // new: DECISIONS 2026-12-09 (mine detail) (2 m off the walls)
            let hz = (s.z - 2.0).max(0.0); // new: DECISIONS 2026-12-09 (mine detail)
            let nx = (2.0 * hx / spacing).floor() as i32;
            let nz = (2.0 * hz / spacing).floor() as i32;
            for i in 0..=nx {
                for j in 0..=nz {
                    let x = c.x - hx + i as f32 * spacing;
                    let z = c.z - hz + j as f32 * spacing;
                    let Some(fy) = self.floor_at(x, z, c.y, s.y * 2.0 + 2.0) else { continue };
                    let Some(p) = self.ceiling(rng, x, z, fy + 0.5, s.y * 2.0, d.stalactite_chance) else { continue };
                    out.push(MineProp { model: STALACTITES.into(), local: p, front: Vec2::X, part: ni });
                }
            }
        }
        for t in 0..self.cfg.tunnels.len() {
            if self.cfg.tunnels[t].style != TunnelStyle::Cave || self.cfg.tunnels[t].height < 3.0 {
                continue; // a 1.2 m stalactite in a low crawling tunnel would block the way
            }
            let (a, b) = tunnel_ends(self.cfg, t);
            let len = (b - a).length();
            let front = tunnel_front(a, b);
            let part = self.cfg.nodes.len() + t;
            let mut at = spacing * 0.5;
            while at < len {
                let p = a + (b - a) * (at / len);
                if let Some(q) = self.ceiling(rng, p.x, p.z, p.y, self.cfg.tunnels[t].height, d.stalactite_chance) {
                    out.push(MineProp { model: STALACTITES.into(), local: q, front, part });
                }
                at += spacing;
            }
        }
    }

    /// Chains hanging from the ceilings of the halls.
    fn chains(&self, rng: &mut DotnetRandom, out: &mut Vec<MineProp>) {
        let d = &self.cfg.dress.detail;
        let spacing = d.chain_spacing_m.max(0.5); // new: DECISIONS 2026-12-09 (mine detail) (guard)
        for (ni, node) in self.cfg.nodes.iter().enumerate() {
            if node.kind != NodeKind::Hall {
                continue;
            }
            let c = Vec3::from_array(node.pos);
            let s = Vec3::from_array(node.size);
            let hx = (s.x - 2.0).max(0.0); // new: DECISIONS 2026-12-09 (mine detail)
            let hz = (s.z - 2.0).max(0.0); // new: DECISIONS 2026-12-09 (mine detail)
            let nx = (2.0 * hx / spacing).floor() as i32;
            let nz = (2.0 * hz / spacing).floor() as i32;
            for i in 0..=nx {
                for j in 0..=nz {
                    let x = c.x - hx + i as f32 * spacing;
                    let z = c.z - hz + j as f32 * spacing;
                    let Some(fy) = self.floor_at(x, z, c.y, s.y * 2.0 + 2.0) else { continue };
                    let Some(p) = self.ceiling(rng, x, z, fy + 0.5, s.y * 2.0, d.chain_chance) else { continue };
                    out.push(MineProp { model: CHAIN.into(), local: p, front: Vec2::X, part: ni });
                }
            }
        }
    }

    /// Lagging panels against drift walls, between the supports.
    fn lagging(&self, rng: &mut DotnetRandom, out: &mut Vec<MineProp>) {
        let d = &self.cfg.dress.detail;
        let spacing = d.lagging_spacing_m.max(0.5); // new: DECISIONS 2026-12-09 (mine detail) (guard)
        for t in 0..self.cfg.tunnels.len() {
            if self.cfg.tunnels[t].style != TunnelStyle::Drift {
                continue;
            }
            let (a, b) = tunnel_ends(self.cfg, t);
            let len = (b - a).length();
            let dir = tunnel_front(a, b);
            let side = Vec2::new(-dir.y, dir.x);
            let part = self.cfg.nodes.len() + t;
            let mut at = spacing * 0.5;
            while at < len {
                let p = a + (b - a) * (at / len);
                at += spacing;
                if rng.next_double() >= f64::from(d.lagging_chance) {
                    continue;
                }
                let flip = if rng.next_double() < 0.5 { 1.0 } else { -1.0 };
                let u = side * flip;
                let Some(fy) = self.floor_at(p.x, p.z, p.y, 10.0) else { continue };
                let from = Vec3::new(p.x, fy + 1.0, p.z);
                let Some(hit) = first_rock(self.floor, from, u, 10.0) else { continue };
                let wall = from + Vec3::new(u.x, 0.0, u.y) * (hit - 0.25);
                if !self.clear_of_path(Vec2::new(wall.x, wall.z), d.lagging_radius_m) {
                    continue;
                }
                out.push(MineProp { model: LAGGING.into(), local: Vec3::new(wall.x, fy, wall.z), front: -u, part });
            }
        }
    }

    /// Vent pipes along the ceilings of the drifts, 4 m pieces end to end.
    fn vent_pipes(&self, out: &mut Vec<MineProp>) {
        let d = &self.cfg.dress.detail;
        let piece = d.vent_piece_m.max(0.5); // new: DECISIONS 2026-12-09 (mine detail) (guard)
        for t in 0..self.cfg.tunnels.len() {
            if self.cfg.tunnels[t].style != TunnelStyle::Drift {
                continue;
            }
            let (a, b) = tunnel_ends(self.cfg, t);
            let len = (b - a).length();
            let dir = tunnel_front(a, b);
            // The pipe spans its model's X axis: X = (-front.y, front.x) must equal the tunnel direction.
            let front = Vec2::new(dir.y, -dir.x);
            let part = self.cfg.nodes.len() + t;
            let pieces = (len / piece).floor() as usize;
            for k in 0..pieces {
                let p = a + (b - a) * ((k as f32 + 0.5) * piece / len);
                let Some(ceil) = self.floor.ceiling_y(p.x, p.z, p.y, self.cfg.tunnels[t].height, 0.5) else { continue };
                let local = Vec3::new(p.x, ceil - d.vent_drop_m, p.z);
                out.push(MineProp { model: VENT_PIPE.into(), local, front, part });
            }
        }
    }

    /// Floor detail: buckets by the supports, lanterns in the big rooms, small rocks in natural
    /// tunnels and near ore spots, and puddles on the lowest floor of the halls and caverns.
    fn floor_bits(&self, seed: i32, rng: &mut DotnetRandom, supports: &[MineProp], out: &mut Vec<MineProp>) {
        let d = &self.cfg.dress.detail;
        // Buckets beside every Nth support, on the first side with room.
        for (k, s) in supports.iter().enumerate() {
            if !k.is_multiple_of(d.bucket_every.max(1)) {
                continue;
            }
            let side = Vec2::new(-s.front.y, s.front.x);
            for flip in [1.0, -1.0] {
                let u = side * flip;
                let xz = Vec2::new(s.local.x, s.local.z) + u * d.bucket_side_m;
                let Some(y) = self.floor_at(xz.x, xz.y, s.local.y + 0.5, 10.0) else { continue };
                if !self.floor.is_air(Vec3::new(xz.x, y + 0.25, xz.y)) || !self.clear_of_path(xz, d.bucket_radius_m) {
                    continue;
                }
                out.push(MineProp { model: BUCKET.into(), local: Vec3::new(xz.x, y, xz.y), front: -u, part: s.part });
                break;
            }
        }
        // Lanterns and puddles in the halls and caverns.
        for (ni, node) in self.cfg.nodes.iter().enumerate() {
            if !matches!(node.kind, NodeKind::Hall | NodeKind::Cavern) {
                continue;
            }
            let c = Vec3::from_array(node.pos);
            let s = Vec3::from_array(node.size);
            let step = d.puddle_step_m.max(0.5); // new: DECISIONS 2026-12-09 (mine detail) (guard)
            let hx = (s.x - 2.0).max(0.0); // new: DECISIONS 2026-12-09 (mine detail)
            let hz = (s.z - 2.0).max(0.0); // new: DECISIONS 2026-12-09 (mine detail)
            let mut floor_spots: Vec<Vec3> = Vec::new();
            let mut lantern_spots: Vec<Vec3> = Vec::new();
            let nx = (2.0 * hx / step).floor() as i32;
            let nz = (2.0 * hz / step).floor() as i32;
            for i in 0..=nx {
                for j in 0..=nz {
                    let x = c.x - hx + i as f32 * step;
                    let z = c.z - hz + j as f32 * step;
                    let Some(y) = self.floor_at(x, z, c.y, s.y * 2.0 + 2.0) else { continue };
                    if !self.floor.is_air(Vec3::new(x, y + 0.5, z)) {
                        continue;
                    }
                    let p = Vec3::new(x, y, z);
                    if self.clear_of_path(Vec2::new(x, z), d.puddle_radius_m) {
                        floor_spots.push(p);
                    }
                    if self.clear_of_path(Vec2::new(x, z), d.lantern_radius_m) {
                        lantern_spots.push(p);
                    }
                }
            }
            // Puddles sit on the lowest floor spots of the room.
            floor_spots.sort_by(|a, b| a.y.total_cmp(&b.y));
            for p in floor_spots.into_iter().take(d.puddle_count) {
                out.push(MineProp { model: PUDDLE.into(), local: p, front: Vec2::X, part: ni });
            }
            shuffle(&mut lantern_spots, rng);
            for p in lantern_spots.into_iter().take(d.lantern_count) {
                out.push(MineProp { model: LANTERN.into(), local: p, front: Vec2::X, part: ni });
            }
        }
        // Small rocks in natural cave tunnels.
        let spacing = d.rocks_spacing_m.max(0.5); // new: DECISIONS 2026-12-09 (mine detail) (guard)
        for t in 0..self.cfg.tunnels.len() {
            if self.cfg.tunnels[t].style != TunnelStyle::Cave {
                continue;
            }
            let (a, b) = tunnel_ends(self.cfg, t);
            let len = (b - a).length();
            let part = self.cfg.nodes.len() + t;
            let mut at = spacing * 0.5;
            while at < len {
                let p = a + (b - a) * (at / len);
                at += spacing;
                if rng.next_double() >= f64::from(d.rocks_chance) {
                    continue;
                }
                let xz = Vec2::new(p.x, p.z);
                if !self.clear_of_path(xz, d.rocks_radius_m) {
                    continue;
                }
                let Some(y) = self.floor_at(p.x, p.z, p.y, 10.0) else { continue };
                if !self.floor.is_air(Vec3::new(p.x, y + 0.25, p.z)) {
                    continue;
                }
                out.push(MineProp { model: ROCKS.into(), local: Vec3::new(p.x, y, p.z), front: Vec2::X, part });
            }
        }
        // Small rocks at the floor below some ore spots.
        let ores = super::ore_spot_positions(self.cfg, seed);
        let every = d.rocks_per_ore.max(1);
        for (k, (ore, p)) in ores.iter().enumerate() {
            if !k.is_multiple_of(every) {
                continue;
            }
            let Some(ni) = ore_node(self.cfg, *ore, *p) else { continue };
            let c = Vec3::from_array(self.cfg.nodes[ni].pos);
            // The ore sits on the rock surface: step a little toward the room centre so the floor
            // search starts in open air instead of in the wall.
            let xz = Vec2::new(p.x, p.z);
            let probe = xz + (Vec2::new(c.x, c.z) - xz).normalize_or_zero();
            if !self.clear_of_path(probe, d.rocks_radius_m) {
                continue;
            }
            let Some(y) = self.floor_at(probe.x, probe.y, c.y, 10.0) else { continue };
            if !self.floor.is_air(Vec3::new(probe.x, y + 0.25, probe.y)) {
                continue;
            }
            out.push(MineProp { model: ROCKS.into(), local: Vec3::new(probe.x, y, probe.y), front: Vec2::X, part: ni });
        }
    }

    /// Corner braces at some supports, set against the wall beside them.
    fn braces(&self, rng: &mut DotnetRandom, supports: &[MineProp], out: &mut Vec<MineProp>) {
        let d = &self.cfg.dress.detail;
        for (k, s) in supports.iter().enumerate() {
            if !k.is_multiple_of(d.brace_every.max(1)) {
                continue;
            }
            let side = Vec2::new(-s.front.y, s.front.x);
            let flip = if rng.next_double() < 0.5 { 1.0 } else { -1.0 };
            let u = side * flip;
            let xz = Vec2::new(s.local.x, s.local.z) + u * d.brace_offset_m;
            let Some(y) = self.floor_at(xz.x, xz.y, s.local.y + 0.5, 10.0) else { continue };
            if !self.floor.is_air(Vec3::new(xz.x, y + 0.5, xz.y)) || !self.clear_of_path(xz, d.brace_radius_m) {
                continue;
            }
            out.push(MineProp { model: BRACE.into(), local: Vec3::new(xz.x, y, xz.y), front: -u, part: s.part });
        }
    }
}

/// The node with an ore spot of `ore` whose centre is nearest to `p` (to find the floor under an
/// ore spot).
fn ore_node(cfg: &MineConfig, ore: Ore, p: Vec3) -> Option<usize> {
    let xz = Vec2::new(p.x, p.z);
    cfg.ore_spots
        .iter()
        .filter(|s| s.ore == ore)
        .filter_map(|s| node_index(cfg, &s.node))
        .min_by(|&a, &b| {
            let ca = Vec3::from_array(cfg.nodes[a].pos);
            let cb = Vec3::from_array(cfg.nodes[b].pos);
            Vec2::new(ca.x, ca.z).distance_squared(xz).total_cmp(&Vec2::new(cb.x, cb.z).distance_squared(xz))
        })
}
