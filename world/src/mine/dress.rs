//! Mine furniture (MINE-4C): where every piece of the kit stands, in mine-local metres. Pure and
//! deterministic (the seed fixes the random choices). Every floor piece stands on the carved floor
//! (found by marching the carved shape, see `dress_clutter::Floor`). Numbers: the `dress` block of
//! data/mine.json. The clutter, drills, sign and ladders are in `dress_clutter.rs`.

use glam::{Vec2, Vec3};
use serde::Deserialize;

use super::config::{MineConfig, TunnelStyle};
use super::dress_clutter::{self, Floor};
use super::dress_detail::{self, DetailConfig};
use super::lamps::{hall_lamps_for, tunnel_lamps};
use super::layout::{node_index, tunnel_ends};
use crate::random::DotnetRandom;

pub const PORTAL: &str = "mine_portal";
pub const SUPPORT: &str = "mine_support";
pub const SUPPORT_OLD: &str = "mine_support_old";
pub const RAIL: &str = "mine_rail";
pub const CART: &str = "mine_cart";
pub const CART_ORE: &str = "mine_cart_ore";
pub const LAMP: &str = "mine_lamp";
pub const CABLE: &str = "mine_cable";
pub const LADDER: &str = "mine_ladder";

/// The `dress` block of data/mine.json.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DressConfig {
    pub portal_x_m: f32,
    pub support_spacing_m: f32,
    pub support_end_clear_m: f32,
    pub old_below_m: f32,
    pub old_every: usize,
    pub old_chance: f32,
    pub rail_piece_m: f32,
    pub rail_top_m: f32,
    /// The hall whose long axis gets rails.
    pub rail_node: String,
    /// Rails of the drifts stop this far before the hall's carved edge.
    pub rail_join_gap_m: f32,
    pub carts_per_drift: usize,
    pub cable_piece_m: f32,
    pub cable_hook_m: f32,
    pub lamp_bulb_up_m: f32,
    pub lamp_bulb_front_m: f32,
    pub clear_path_m: f32,
    pub grid_step_m: f32,
    pub inset_m: f32,
    pub air_margin_m: f32,
    pub wall_near_m: f32,
    pub ladder_nodes: Vec<String>,
    /// The ladder's foot stands this far from the wall, so the ladder leans.
    pub ladder_gap_m: f32,
    /// Models with no colliders of their own that get one box collider from their bounds.
    #[serde(default)]
    pub solid_box: Vec<String>,
    pub clutter: Vec<ClutterRule>,
    /// The second dressing pass (MINE-8B).
    pub detail: DetailConfig,
    /// The big hall set pieces (MINE-8E).
    pub hall: super::dress_hall::HallConfig,
}

/// One clutter rule: `count` pieces of `model` (footprint `radius_m`) in the node `node`. `nearest`
/// puts them at the spots nearest the node centre (the drills at the drift ends), else at random
/// spots, preferring those against a wall.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClutterRule {
    pub model: String,
    pub radius_m: f32,
    pub node: String,
    pub count: usize,
    pub nearest: bool,
}

/// One placed piece of kit: its model, its origin on the floor (mine-local), the horizontal
/// direction its front faces (local x, z, unit), and the layout part it is in.
#[derive(Debug, Clone, PartialEq)]
pub struct MineProp {
    pub model: String,
    pub local: Vec3,
    pub front: Vec2,
    pub part: usize,
}

/// The kit of the whole mine, in a fixed order (portal, tunnels, halls, clutter, ladders, detail).
pub fn dress(cfg: &MineConfig, seed: i32) -> Vec<MineProp> {
    let floor = Floor::new(cfg, seed);
    let mut rng = DotnetRandom::new(seed);
    let mut out = Vec::new();
    let entrance = node_index(cfg, "entrance").unwrap_or(0);
    out.push(MineProp { model: PORTAL.into(), local: Vec3::new(cfg.dress.portal_x_m, 0.0, 0.0), front: Vec2::X, part: entrance });
    let n = cfg.nodes.len();
    for t in 0..cfg.tunnels.len() {
        match cfg.tunnels[t].style {
            TunnelStyle::Drift => {
                supports(cfg, &floor, &mut rng, t, &mut out);
                rails_and_carts(cfg, &floor, &mut rng, t, &mut out);
            }
            TunnelStyle::Ramp => supports(cfg, &floor, &mut rng, t, &mut out),
            TunnelStyle::Cave => {}
        }
        cables(cfg, t, n + t, &mut out);
    }
    lamps(cfg, &mut out);
    hall_rails(cfg, &floor, &mut out);
    dress_clutter::clutter(cfg, &floor, &mut rng, &mut out);
    dress_clutter::ladders(cfg, &floor, &mut rng, &mut out);
    dress_detail::detail(cfg, &floor, seed, &mut rng, &mut out);
    super::dress_hall::hall(cfg, &floor, &mut out);
    out
}

/// Horizontal unit direction of a tunnel from its first end to its second (local x, z).
pub fn tunnel_front(a: Vec3, b: Vec3) -> Vec2 {
    let d = Vec2::new(b.x - a.x, b.z - a.z);
    if d.length_squared() < 1e-6 {
        Vec2::X
    } else {
        d.normalize()
    }
}

/// The floor under a tunnel point: from the tunnel axis (always air) marched down.
fn tunnel_floor(floor: &Floor, p: Vec3, height: f32) -> Option<f32> {
    floor.floor_y(p.x, p.z, p.y, height + 2.0)
}

/// Timber supports across a drift or ramp every `supportSpacingM`, never near its ends. Level 3
/// (tunnels below `oldBelowM`) gets every `oldEvery`-th one as an old support; elsewhere a chance.
fn supports(cfg: &MineConfig, floor: &Floor, rng: &mut DotnetRandom, t: usize, out: &mut Vec<MineProp>) {
    let dc = &cfg.dress;
    let (a, b) = tunnel_ends(cfg, t);
    let len = (b - a).length();
    let height = cfg.tunnels[t].height;
    let part = cfg.nodes.len() + t;
    let front = tunnel_front(a, b);
    let deep = (a.y + b.y) * 0.5 < dc.old_below_m;
    let mut k = 1usize;
    let mut d = dc.support_end_clear_m.max(dc.support_spacing_m);
    while d <= len - dc.support_end_clear_m {
        let p = a + (b - a) * (d / len);
        let old = if deep { k.is_multiple_of(dc.old_every.max(1)) } else { rng.next_double() < f64::from(dc.old_chance) };
        if let Some(y) = tunnel_floor(floor, p, height) {
            let model = if old { SUPPORT_OLD } else { SUPPORT };
            out.push(MineProp { model: model.into(), local: Vec3::new(p.x, y, p.z), front, part });
        }
        d += dc.support_spacing_m;
        k += 1;
    }
}

/// Rail pieces end to end along a drift's centre line, then 1 to `cartsPerDrift` carts on them.
/// The stretch inside the rail hall is left to the hall's own straight line (`rail_range`).
fn rails_and_carts(cfg: &MineConfig, floor: &Floor, rng: &mut DotnetRandom, t: usize, out: &mut Vec<MineProp>) {
    let dc = &cfg.dress;
    let (a, b) = tunnel_ends(cfg, t);
    let height = cfg.tunnels[t].height;
    let part = cfg.nodes.len() + t;
    let front = tunnel_front(a, b);
    let len = (b - a).length().max(1e-3);
    let (start, end) = rail_range(cfg, t, len);
    let run = ((end - start) * len).max(0.0);
    let pieces = (run / dc.rail_piece_m).floor() as usize;
    for k in 0..pieces {
        let s = start + (k as f32 + 0.5) * dc.rail_piece_m / len;
        let p = a + (b - a) * s;
        if let Some(y) = tunnel_floor(floor, p, height) {
            out.push(MineProp { model: RAIL.into(), local: Vec3::new(p.x, y, p.z), front, part });
        }
    }
    let max = dc.carts_per_drift.max(1);
    let count = (1 + (rng.next_double() * max as f64) as usize).min(max);
    if run < dc.rail_piece_m {
        return;
    }
    let covered = pieces as f32 * dc.rail_piece_m / len;
    for i in 0..count {
        let f = if count == 1 { 0.5 } else { 0.3 + 0.4 * i as f32 / (count - 1) as f32 }; // new: DECISIONS 2026-12-08 (mine)
        let p = a + (b - a) * (start + covered * f);
        let Some(y) = tunnel_floor(floor, p, height) else { continue };
        let model = if rng.next_double() < 0.5 { CART } else { CART_ORE };
        out.push(MineProp { model: model.into(), local: Vec3::new(p.x, y + dc.rail_top_m, p.z), front, part });
    }
}

/// The stretch of a tunnel (0..1 from a to b) that gets rails: the whole tunnel minus the part
/// inside the rail hall's ellipsoid (the hall has its own straight line) and a small join gap.
pub(super) fn rail_range(cfg: &MineConfig, t: usize, len: f32) -> (f32, f32) {
    let dc = &cfg.dress;
    let (a, b) = tunnel_ends(cfg, t);
    let mut lo = 0.0;
    let mut hi = 1.0;
    let Some(hall) = node_index(cfg, &dc.rail_node) else { return (lo, hi) };
    let c = Vec3::from_array(cfg.nodes[hall].pos);
    let s = Vec3::from_array(cfg.nodes[hall].size);
    let inside = |p: Vec3| ((p - c) / s).length() < 1.0;
    let gap = (dc.rail_join_gap_m / len.max(1e-3)).clamp(0.0, 0.5); // new: DECISIONS 2026-12-09 (mine detail)
    if inside(a) {
        let exit = (1..=100).map(|k| k as f32 / 100.0).find(|&u| !inside(a + (b - a) * u)).unwrap_or(1.0);
        lo = (exit + gap).min(1.0);
    }
    if inside(b) {
        let exit = (1..=100).map(|k| k as f32 / 100.0).find(|&u| !inside(b + (a - b) * u)).unwrap_or(1.0);
        hi = (1.0 - exit - gap).max(0.0);
    }
    (lo, hi)
}

/// ONE straight rail line along the long axis of the level 1 hall (`railNode`), pieces end to end
/// (no overlaps) between its walls.
fn hall_rails(cfg: &MineConfig, floor: &Floor, out: &mut Vec<MineProp>) {
    let dc = &cfg.dress;
    let Some(ni) = node_index(cfg, &dc.rail_node) else { return };
    let node = &cfg.nodes[ni];
    let c = Vec3::from_array(node.pos);
    let s = Vec3::from_array(node.size);
    let along_x = s.x >= s.z;
    let half = if along_x { s.x } else { s.z } - dc.inset_m;
    let total = (2.0 * half).max(0.0);
    let pieces = (total / dc.rail_piece_m).floor().max(1.0) as usize;
    let covered = pieces as f32 * dc.rail_piece_m;
    let start = -covered * 0.5;
    let front = if along_x { Vec2::X } else { Vec2::Y };
    for k in 0..pieces {
        let u = start + (k as f32 + 0.5) * dc.rail_piece_m;
        let p = if along_x { Vec3::new(c.x + u, c.y, c.z) } else { Vec3::new(c.x, c.y, c.z + u) };
        if let Some(y) = floor.floor_y(p.x, p.z, c.y, s.y * 2.0 + 2.0) {
            out.push(MineProp { model: RAIL.into(), local: Vec3::new(p.x, y, p.z), front, part: ni });
        }
    }
}

/// A lamp on every lamp position (hung so its bulb sits at the light point), and a cable between
/// consecutive lamps of a tunnel: pieces that run along the tunnel under the ceiling.
fn lamps(cfg: &MineConfig, out: &mut Vec<MineProp>) {
    let dc = &cfg.dress;
    let n = cfg.nodes.len();
    for t in 0..cfg.tunnels.len() {
        let (a, b) = tunnel_ends(cfg, t);
        let front = tunnel_front(a, b);
        for p in tunnel_lamps(cfg, t) {
            out.push(lamp_prop(dc, p, front, n + t));
        }
    }
    for ni in 0..cfg.nodes.len() {
        for p in hall_lamps_for(cfg, ni) {
            out.push(lamp_prop(dc, p, Vec2::Y, ni));
        }
    }
}

/// One lamp: origin = light point minus the bulb offset (the model's bulb is up and forward).
fn lamp_prop(dc: &DressConfig, light: Vec3, front: Vec2, part: usize) -> MineProp {
    let f3 = Vec3::new(front.x, 0.0, front.y);
    let origin = light - Vec3::Y * dc.lamp_bulb_up_m - f3 * dc.lamp_bulb_front_m;
    MineProp { model: LAMP.into(), local: origin, front, part }
}

/// Cable pieces between each pair of consecutive lamps of tunnel `t` (their hooks under the ceiling).
fn cables(cfg: &MineConfig, t: usize, part: usize, out: &mut Vec<MineProp>) {
    let dc = &cfg.dress;
    let (a, b) = tunnel_ends(cfg, t);
    let dir = tunnel_front(a, b);
    // The cable spans its model's X axis: X = (-front.y, front.x) must equal the tunnel direction.
    let front = Vec2::new(dir.y, -dir.x);
    let ceiling = cfg.lamps.ceiling_m;
    let lamps = tunnel_lamps(cfg, t);
    for pair in lamps.windows(2) {
        let (p, q) = (pair[0], pair[1]);
        let gap = Vec2::new(q.x - p.x, q.z - p.z).length();
        let pieces = (gap / dc.cable_piece_m).ceil().max(1.0) as usize;
        for k in 0..pieces {
            let s = (k as f32 + 0.5) / pieces as f32;
            let c = p + (q - p) * s;
            let local = Vec3::new(c.x, c.y + ceiling - dc.cable_hook_m, c.z);
            out.push(MineProp { model: CABLE.into(), local, front, part });
        }
    }
}
