//! A square window of strengths on the ground plane (x, z). Cells use global coordinates (cell index =
//! floor(metres / cell size)), so the window can follow the player and keep its values (`follow`).
//! Points outside the window read 0. Pure: no time, no game state.

use glam::Vec2;

#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    cell: f32,
    /// Number of cells per side.
    n: usize,
    /// Global index of the window's first cell (x, z).
    origin: (i64, i64),
    values: Vec<f32>,
}

impl Grid {
    /// A window covering `half_size` metres each way from `centre`, with cells of `cell` metres.
    pub fn new(centre: Vec2, half_size: f32, cell: f32) -> Self {
        let n = ((2.0 * half_size / cell).round() as usize).max(1);
        let mut g = Self {
            cell,
            n,
            origin: (0, 0),
            values: vec![0.0; n * n],
        };
        g.origin = g.origin_for(centre);
        g
    }

    fn origin_for(&self, centre: Vec2) -> (i64, i64) {
        let c = self.global_cell(centre);
        (c.0 - (self.n / 2) as i64, c.1 - (self.n / 2) as i64)
    }

    fn global_cell(&self, p: Vec2) -> (i64, i64) {
        ((p.x / self.cell).floor() as i64, (p.y / self.cell).floor() as i64)
    }

    /// Moves the window so it is centred on `centre`. Cells that stay in the window keep their values.
    pub fn follow(&mut self, centre: Vec2) {
        let new_origin = self.origin_for(centre);
        if new_origin == self.origin {
            return;
        }
        let mut next = vec![0.0; self.n * self.n];
        for iz in 0..self.n {
            for ix in 0..self.n {
                let gx = new_origin.0 + ix as i64 - self.origin.0;
                let gz = new_origin.1 + iz as i64 - self.origin.1;
                if gx >= 0 && gz >= 0 && (gx as usize) < self.n && (gz as usize) < self.n {
                    next[iz * self.n + ix] = self.values[gz as usize * self.n + gx as usize];
                }
            }
        }
        self.values = next;
        self.origin = new_origin;
    }

    pub fn cells_per_side(&self) -> usize {
        self.n
    }

    pub fn cell_size(&self) -> f32 {
        self.cell
    }

    /// The world position of the centre of window cell (ix, iz).
    pub fn cell_centre(&self, ix: usize, iz: usize) -> Vec2 {
        let gx = (self.origin.0 + ix as i64) as f32;
        let gz = (self.origin.1 + iz as i64) as f32;
        Vec2::new((gx + 0.5) * self.cell, (gz + 0.5) * self.cell)
    }

    /// The value in window cell (ix, iz), or 0 outside the window.
    pub fn value(&self, ix: usize, iz: usize) -> f32 {
        if ix < self.n && iz < self.n {
            self.values[iz * self.n + ix]
        } else {
            0.0
        }
    }

    /// The window cell holding world point `p`, or None when `p` is outside the window.
    fn cell_of(&self, p: Vec2) -> Option<(usize, usize)> {
        let g = self.global_cell(p);
        let (x, z) = (g.0 - self.origin.0, g.1 - self.origin.1);
        if x < 0 || z < 0 || x >= self.n as i64 || z >= self.n as i64 {
            return None;
        }
        Some((x as usize, z as usize))
    }

    /// The value at world point `p` (its cell), 0 outside the window.
    pub fn sample(&self, p: Vec2) -> f32 {
        self.cell_of(p).map_or(0.0, |(ix, iz)| self.value(ix, iz))
    }

    /// Which way the value grows at `p`, in value per metre (central difference over the neighbours).
    /// Zero where the window is flat or outside.
    pub fn gradient(&self, p: Vec2) -> Vec2 {
        let Some((ix, iz)) = self.cell_of(p) else {
            return Vec2::ZERO;
        };
        let at = |dx: isize, dz: isize| -> f32 {
            let (x, z) = (ix as isize + dx, iz as isize + dz);
            if x < 0 || z < 0 {
                return 0.0;
            }
            self.value(x as usize, z as usize)
        };
        let gx = at(1, 0) - at(-1, 0);
        let gz = at(0, 1) - at(0, -1);
        Vec2::new(gx, gz) / (2.0 * self.cell)
    }

    /// Adds a cone centred on `centre`: `amount` at the centre, falling to 0 at `radius` metres.
    pub fn add_cone(&mut self, centre: Vec2, radius: f32, amount: f32) {
        if radius <= 0.0 || amount == 0.0 {
            return;
        }
        for iz in 0..self.n {
            for ix in 0..self.n {
                let d = self.cell_centre(ix, iz).distance(centre);
                if d < radius {
                    self.values[iz * self.n + ix] += amount * (1.0 - d / radius);
                }
            }
        }
    }

    /// Multiplies every value by `factor` (0..1 for decay).
    pub fn scale(&mut self, factor: f32) {
        let f = factor.clamp(0.0, 1.0);
        self.values.iter_mut().for_each(|v| *v *= f);
    }

    /// The largest value in the window (0 when empty).
    pub fn max_value(&self) -> f32 {
        self.values.iter().copied().fold(0.0, f32::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Grid {
        Grid::new(Vec2::ZERO, 40.0, 4.0)
    }

    #[test]
    fn size_follows_half_size_and_cell() {
        let g = grid();
        assert_eq!(g.cells_per_side(), 20);
        assert_eq!(g.cell_size(), 4.0);
    }

    #[test]
    fn a_cone_is_strongest_at_its_centre_and_zero_at_its_radius() {
        let mut g = grid();
        g.add_cone(Vec2::new(10.0, 10.0), 12.0, 1.0);
        let near = g.sample(Vec2::new(10.0, 10.0));
        let mid = g.sample(Vec2::new(16.0, 10.0));
        let far = g.sample(Vec2::new(30.0, 10.0));
        assert!(near > mid && mid > 0.0, "near {near} mid {mid}");
        assert_eq!(far, 0.0);
    }

    #[test]
    fn gradient_points_toward_the_source() {
        let mut g = grid();
        // source and sample on cell centres (cells are 4 m, centred on 2, 6, 10 ...), so z is symmetric
        g.add_cone(Vec2::new(14.0, 2.0), 20.0, 1.0);
        let grad = g.gradient(Vec2::new(2.0, 2.0));
        assert!(grad.x > 0.0, "should point toward +x: {grad:?}");
        assert!(grad.y.abs() < 1e-4, "{grad:?}");
    }

    #[test]
    fn scale_decays_and_clamps() {
        let mut g = grid();
        g.add_cone(Vec2::ZERO, 8.0, 2.0);
        let before = g.max_value();
        g.scale(0.5);
        assert!((g.max_value() - before * 0.5).abs() < 1e-5);
        g.scale(-3.0);
        assert_eq!(g.max_value(), 0.0);
    }

    #[test]
    fn points_outside_read_zero_and_have_no_gradient() {
        let mut g = grid();
        g.add_cone(Vec2::ZERO, 8.0, 1.0);
        assert_eq!(g.sample(Vec2::new(500.0, 0.0)), 0.0);
        assert_eq!(g.gradient(Vec2::new(500.0, 0.0)), Vec2::ZERO);
    }

    #[test]
    fn follow_keeps_values_that_stay_in_the_window() {
        let mut g = grid();
        g.add_cone(Vec2::new(4.0, 4.0), 4.0, 1.0);
        let kept = g.sample(Vec2::new(4.0, 4.0));
        g.follow(Vec2::new(8.0, 0.0));
        assert!((g.sample(Vec2::new(4.0, 4.0)) - kept).abs() < 1e-6);
    }

    #[test]
    fn follow_drops_values_that_leave_the_window() {
        let mut g = grid();
        g.add_cone(Vec2::new(-30.0, 0.0), 4.0, 1.0);
        g.follow(Vec2::new(200.0, 0.0));
        assert_eq!(g.max_value(), 0.0);
    }
}
