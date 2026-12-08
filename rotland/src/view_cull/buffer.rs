//! The small CPU depth picture of the occluder boxes (V22-S3).
//!
//! Each occluder is projected and its convex silhouette is filled. A pixel is written only when
//! the whole pixel square lies inside that silhouette, and the value stored is the farthest depth
//! of the box (an upper bound for every point of it). So a stored depth `D` at a pixel means:
//! "every ray through this pixel that hits the box does so at depth <= D". An object can be
//! skipped only when its nearest point is farther than `D` at every pixel it covers: it is then
//! really hidden, never merely clipped at the edge.
//!
//! Depth is the clip-space `w` (distance along the camera forward axis), which works with the
//! engine's reverse-Z infinite projection and needs no depth-range conventions.

use glam::{Mat4, Vec2, Vec3};

use super::config::CullConfig;
use super::occluder::Occluder;

/// A conservative depth picture of this frame's occluders.
pub struct OcclusionBuffer {
    width: usize,
    height: usize,
    /// Farthest occluder depth per pixel; infinity where nothing is proven covered.
    depth: Vec<f32>,
    view_proj: Mat4,
    near: f32,
}

impl OcclusionBuffer {
    /// Rasterizes `occluders` into a `cfg.buffer_width` x `cfg.buffer_height` depth picture.
    pub fn build(occluders: &[Occluder], view_proj: Mat4, near: f32, cfg: &CullConfig) -> Self {
        let mut out = Self {
            width: cfg.buffer_width,
            height: cfg.buffer_height,
            depth: vec![f32::INFINITY; cfg.buffer_width * cfg.buffer_height],
            view_proj,
            near,
        };
        for o in occluders {
            out.rasterize(o);
        }
        out
    }

    /// True only when every pixel of the box's screen rectangle is covered by an occluder that
    /// is strictly nearer than the box's nearest point. Conservative: false whenever unsure.
    pub fn hides_aabb(&self, min: Vec3, max: Vec3) -> bool {
        let mut nearest = f32::INFINITY;
        let mut lo = Vec2::splat(f32::INFINITY);
        let mut hi = Vec2::splat(f32::NEG_INFINITY);
        for c in (Occluder { min, max }).corners() {
            let clip = self.view_proj * c.extend(1.0);
            if clip.w <= self.near {
                return false;
            }
            nearest = nearest.min(clip.w);
            let inv = 1.0 / clip.w;
            let p = Vec2::new(
                (clip.x * inv * 0.5 + 0.5) * self.width as f32,
                (0.5 - clip.y * inv * 0.5) * self.height as f32,
            );
            if !p.is_finite() {
                return false;
            }
            lo = lo.min(p);
            hi = hi.max(p);
        }
        let x0 = lo.x.floor() as i32;
        let y0 = lo.y.floor() as i32;
        let x1 = hi.x.ceil() as i32;
        let y1 = hi.y.ceil() as i32;
        if x0 < 0 || y0 < 0 || x1 > self.width as i32 || y1 > self.height as i32 {
            return false;
        }
        if x0 >= x1 || y0 >= y1 {
            return false;
        }
        for y in y0..y1 {
            for x in x0..x1 {
                let d = self.depth[y as usize * self.width + x as usize];
                if !d.is_finite() || d >= nearest {
                    return false;
                }
            }
        }
        true
    }

    /// Projects one occluder and fills the fully covered pixels with its farthest depth.
    fn rasterize(&mut self, o: &Occluder) {
        let mut points = [Vec2::ZERO; 8];
        let mut farthest = f32::NEG_INFINITY;
        for (i, c) in o.corners().into_iter().enumerate() {
            let clip = self.view_proj * c.extend(1.0);
            if clip.w <= self.near {
                return; // partly behind the camera: cannot prove anything
            }
            let inv = 1.0 / clip.w;
            points[i] = Vec2::new(
                (clip.x * inv * 0.5 + 0.5) * self.width as f32,
                (0.5 - clip.y * inv * 0.5) * self.height as f32,
            );
            farthest = farthest.max(clip.w);
        }
        let hull = convex_hull(&points);
        if hull.len() < 3 {
            return;
        }
        let (mut top, mut bottom) = (f32::INFINITY, f32::NEG_INFINITY);
        for p in &hull {
            top = top.min(p.y);
            bottom = bottom.max(p.y);
        }
        let y0 = top.floor().max(0.0) as i32;
        let y1 = bottom.ceil().min(self.height as f32) as i32;
        for y in y0..y1 {
            // A convex polygon's cross-section is an interval; its left edge is convex and its
            // right edge concave, so checking both row boundaries covers the whole row strip.
            let (l0, r0) = span(&hull, y as f32);
            let (l1, r1) = span(&hull, y as f32 + 1.0);
            let left = l0.max(l1);
            let right = r0.min(r1);
            if !left.is_finite() || !right.is_finite() {
                continue;
            }
            let x0 = (left.ceil() as i32).max(0);
            let x1 = ((right - 1.0).floor() as i32).min(self.width as i32 - 1);
            if x0 > x1 {
                continue;
            }
            let row = y as usize * self.width;
            for x in x0..=x1 {
                let d = &mut self.depth[row + x as usize];
                *d = (*d).min(farthest);
            }
        }
    }

    /// Stored depth at a pixel (tests read it to check the picture independently).
    #[cfg(test)]
    pub fn depth_at(&self, x: usize, y: usize) -> f32 {
        self.depth[y * self.width + x]
    }

    #[cfg(test)]
    pub fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    #[cfg(test)]
    pub fn view_proj(&self) -> Mat4 {
        self.view_proj
    }
}

/// Horizontal inside interval of a convex polygon at height `y` (empty when outside).
fn span(hull: &[Vec2], y: f32) -> (f32, f32) {
    let mut lo = f32::INFINITY;
    let mut hi = f32::NEG_INFINITY;
    for i in 0..hull.len() {
        let (a, b) = (hull[i], hull[(i + 1) % hull.len()]);
        // Half-open in y, so a shared vertex is counted once and horizontal edges are skipped.
        if (a.y <= y && b.y > y) || (b.y <= y && a.y > y) {
            let t = (y - a.y) / (b.y - a.y);
            let x = a.x + t * (b.x - a.x);
            lo = lo.min(x);
            hi = hi.max(x);
        }
    }
    (lo, hi)
}

/// Convex hull (monotone chain) of the projected corners, counter-clockwise.
fn convex_hull(points: &[Vec2]) -> Vec<Vec2> {
    let mut p: Vec<Vec2> = points.to_vec();
    p.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    p.dedup_by(|a, b| a == b);
    if p.len() < 3 {
        return p;
    }
    let cross = |o: Vec2, a: Vec2, b: Vec2| (a - o).perp_dot(b - o);
    let mut lower: Vec<Vec2> = Vec::with_capacity(p.len());
    for &pt in &p {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], pt) <= 0.0 {
            lower.pop();
        }
        lower.push(pt);
    }
    let mut upper: Vec<Vec2> = Vec::with_capacity(p.len());
    for &pt in p.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], pt) <= 0.0 {
            upper.pop();
        }
        upper.push(pt);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}
