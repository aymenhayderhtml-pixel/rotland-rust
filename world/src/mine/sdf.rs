//! Signed distance of the CARVED space of the mine: negative inside the mine (air), positive in rock.
//! Parts are tunnels (swept box for drift/ramp, capsule for cave) and nodes (ellipsoid for hall and
//! cavern, rounded box for room and junction), joined with a smooth union, plus 3D rock noise.

use fastnoise_lite::{FastNoiseLite, FractalType, NoiseType};
use glam::Vec3;

use super::config::{MineConfig, NodeKind, TunnelStyle};
use super::layout;

/// Distance and walking-floor height of one sample point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    /// Signed distance in metres (negative = air of the mine).
    pub d: f32,
    /// Height above the floor of the nearest part, in metres.
    pub floor_h: f32,
}

#[derive(Debug, Clone, Copy)]
enum Shape {
    /// Box (`cave == false`) or capsule (`cave == true`) swept from `a` along `along` for `len`.
    /// `side` and `up` are the cross-section axes; `hw`/`hh` the half width and half height.
    Tube { a: Vec3, along: Vec3, len: f32, side: Vec3, up: Vec3, hw: f32, hh: f32, cave: bool },
    Ellipsoid { c: Vec3, r: Vec3 },
    RoundBox { c: Vec3, half: Vec3, round: f32 },
}

impl Shape {
    /// (distance, height above floor) of this shape at `p`.
    fn eval(&self, p: Vec3) -> (f32, f32) {
        match *self {
            Shape::Tube { a, along, len, side, up, hw, hh, cave } => {
                let rel = p - a;
                let t = rel.dot(along);
                let tc = t.clamp(0.0, len);
                let q = rel - along * tc;
                let qs = q.dot(side);
                let qv = q.dot(up);
                let floor_h = qv + hh;
                if cave {
                    // Capsule: distance to the axis, vertical scaled to the height.
                    let k = hw / hh;
                    ((Vec3::new(qs, qv * k, t - tc)).length() - hw, floor_h)
                } else {
                    // Box along the axis: `e` is the signed distance past the two ends.
                    let e = (t - len * 0.5).abs() - len * 0.5;
                    let dx = qs.abs() - hw;
                    let dy = qv.abs() - hh;
                    let outside = Vec3::new(dx.max(0.0), dy.max(0.0), e.max(0.0)).length();
                    let inside = dx.max(dy).max(e).min(0.0);
                    (outside + inside, floor_h)
                }
            }
            Shape::Ellipsoid { c, r } => {
                let q = p - c;
                let k0 = (q / r).length();
                let k1 = (q / (r * r)).length();
                let d = if k1 > 1e-6 { k0 * (k0 - 1.0) / k1 } else { -r.min_element() };
                (d, q.y + r.y)
            }
            Shape::RoundBox { c, half, round } => {
                let q = p - c;
                let qd = q.abs() - (half - Vec3::splat(round));
                let d = qd.max(Vec3::ZERO).length() + qd.max_element().min(0.0) - round;
                (d, q.y + half.y)
            }
        }
    }
}

/// Smooth minimum (smooth union of two air regions) with blend radius `k`.
fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b + (a - b) * h - k * h * (1.0 - h)
}

/// The carved space of the mine, for all parts or only those near a box.
pub struct CarvedShape {
    shapes: Vec<Shape>,
    ids: Vec<usize>,
    noise: FastNoiseLite,
    blend: f32,
    noise_amp: f32,
    floor_scale: f32,
    floor_band: f32,
}

impl CarvedShape {
    /// The whole mine.
    pub fn new(cfg: &MineConfig, seed: i32) -> Self {
        Self::from_ids(cfg, seed, (0..layout::part_count(cfg)).collect())
    }

    /// One part alone (its own shape and rock noise), for "which part is this point in".
    pub fn single(cfg: &MineConfig, seed: i32, part: usize) -> Self {
        Self::from_ids(cfg, seed, vec![part])
    }

    /// Only the parts whose bounds overlap (min, max) grown by `margin`.
    pub fn near(cfg: &MineConfig, seed: i32, min: Vec3, max: Vec3, margin: f32) -> Self {
        Self::from_ids(cfg, seed, layout::parts_touching(cfg, min, max, margin))
    }

    fn from_ids(cfg: &MineConfig, seed: i32, ids: Vec<usize>) -> Self {
        let shapes = ids.iter().map(|&id| build_shape(cfg, id)).collect();
        let mut noise = FastNoiseLite::new();
        noise.set_seed(Some(seed));
        noise.set_noise_type(Some(NoiseType::OpenSimplex2));
        noise.set_fractal_type(Some(FractalType::FBm));
        noise.set_fractal_octaves(Some(cfg.rock_noise.octaves));
        noise.set_frequency(Some(cfg.rock_noise.frequency));
        Self {
            shapes,
            ids,
            noise,
            blend: cfg.blend,
            noise_amp: cfg.rock_noise.amplitude_m,
            floor_scale: cfg.rock_noise.floor_amplitude_scale,
            floor_band: cfg.rock_noise.floor_band_m,
        }
    }

    /// Original part numbers used by this shape.
    pub fn part_ids(&self) -> &[usize] {
        &self.ids
    }

    /// Signed distance and floor height at `p`.
    pub fn sample(&self, p: Vec3) -> Sample {
        let mut d = f32::MAX;
        let mut nearest = f32::MAX;
        let mut floor_h = 0.0;
        for shape in &self.shapes {
            let (pd, pf) = shape.eval(p);
            if pd < nearest {
                nearest = pd;
                floor_h = pf;
            }
            d = if d == f32::MAX { pd } else { smin(d, pd, self.blend) };
        }
        if d.abs() < 2.0 * self.noise_amp {
            let scale = if floor_h < self.floor_band { self.floor_scale } else { 1.0 };
            d += self.noise_at(p) * self.noise_amp * scale;
        }
        Sample { d, floor_h }
    }

    /// Signed distance at `p` (see `sample`).
    pub fn distance(&self, p: Vec3) -> f32 {
        self.sample(p).d
    }

    /// Carved distance at `p` without the rock noise (cheap; the light bake marches through it).
    pub fn carved_distance(&self, p: Vec3) -> f32 {
        let mut d = f32::MAX;
        for shape in &self.shapes {
            let (pd, _) = shape.eval(p);
            d = if d == f32::MAX { pd } else { smin(d, pd, self.blend) };
        }
        d
    }

    /// Raw rock noise at `p`, in about -1..1 (used for colour variation).
    pub fn noise_at(&self, p: Vec3) -> f32 {
        self.noise.get_noise_3d(p.x, p.y, p.z)
    }
}

fn build_shape(cfg: &MineConfig, id: usize) -> Shape {
    let n = cfg.nodes.len();
    if id < n {
        let node = &cfg.nodes[id];
        let c = Vec3::from_array(node.pos);
        let half = Vec3::from_array(node.size);
        return match node.kind {
            NodeKind::Hall | NodeKind::Cavern => Shape::Ellipsoid { c, r: half },
            NodeKind::Room | NodeKind::Junction => Shape::RoundBox {
                c,
                half,
                round: half.min_element() * cfg.round_fraction,
            },
        };
    }
    let t = &cfg.tunnels[id - n];
    let (a, b) = layout::tunnel_ends(cfg, id - n);
    let d = b - a;
    let len = d.length().max(1e-3);
    let along = d / len;
    let up = (Vec3::Y - along * along.y).normalize_or(Vec3::Y);
    let side = along.cross(up).normalize_or(Vec3::X);
    Shape::Tube {
        a,
        along,
        len,
        side,
        up,
        hw: t.width * 0.5,
        hh: t.height * 0.5,
        cave: t.style == TunnelStyle::Cave,
    }
}
