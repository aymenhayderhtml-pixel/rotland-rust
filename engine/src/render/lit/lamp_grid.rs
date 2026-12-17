//! Which small lights can reach which patch of ground (v3.2): a square grid over all lamps, one bit per
//! lamp in each cell. A pixel then only computes the few lamps of its cell instead of all 32.
//! The picture is the same as checking every lamp: a lamp is left out only where it is out of range.

use bytemuck::{Pod, Zeroable};

use super::{SpotLightUniform, MAX_LAMPS};

/// Cells per side; `lit.wgsl` has the same number.
pub(super) const GRID_SIDE: usize = 64; // new: DECISIONS 2026-12-17 (about 3 m cells for a camp full of lamps)
/// Metres added to each lamp's reach, so rounding in the shader can never drop a lit pixel.
const MARGIN: f32 = 0.1; // new: DECISIONS 2026-12-17

const _: () = assert!(MAX_LAMPS <= 32, "one u32 bit per lamp");

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct LampGrid {
    /// xy: world x and z of the grid corner, zw: cells per metre along x and z.
    info: [f32; 4],
    cells: [u32; GRID_SIDE * GRID_SIDE],
}

impl LampGrid {
    /// Builds the grid around the lamps that are on (range above 0).
    pub(super) fn new(lamps: &[SpotLightUniform]) -> Self {
        let mut grid = Self::zeroed();
        let (mut min, mut max) = ([f32::MAX; 2], [f32::MIN; 2]);
        let reach = |l: &SpotLightUniform| l.pos[3] + MARGIN;
        let on = || lamps.iter().take(MAX_LAMPS).enumerate().filter(|(_, l)| l.pos[3] > 0.0);
        for (_, l) in on() {
            for (axis, at) in [l.pos[0], l.pos[2]].into_iter().enumerate() {
                min[axis] = min[axis].min(at - reach(l));
                max[axis] = max[axis].max(at + reach(l));
            }
        }
        if on().next().is_none() {
            return grid;
        }
        let cell = [0, 1].map(|a| (max[a] - min[a]) / GRID_SIDE as f32);
        grid.info = [min[0], min[1], 1.0 / cell[0], 1.0 / cell[1]];
        for (bit, l) in on() {
            let at = [l.pos[0], l.pos[2]];
            let range = [0, 1].map(|a| {
                let index = |v: f32| (((v - min[a]) / cell[a]).floor() as i32).clamp(0, GRID_SIDE as i32 - 1) as usize;
                index(at[a] - reach(l))..=index(at[a] + reach(l))
            });
            for z in range[1].clone() {
                for x in range[0].clone() {
                    // Distance from the lamp to the nearest point of the cell
                    let d2: f32 = [x, z]
                        .into_iter()
                        .enumerate()
                        .map(|(a, i)| {
                            let low = min[a] + i as f32 * cell[a];
                            let d = at[a] - at[a].clamp(low, low + cell[a]);
                            d * d
                        })
                        .sum();
                    if d2 <= reach(l) * reach(l) {
                        grid.cells[z * GRID_SIDE + x] |= 1 << bit;
                    }
                }
            }
        }
        grid
    }

    /// The lamps of the cell at world (x, z): the same lookup as `small_lights` in `lit.wgsl`.
    #[cfg(test)]
    fn mask_at(&self, x: f32, z: f32) -> u32 {
        let cx = (x - self.info[0]) * self.info[2];
        let cz = (z - self.info[1]) * self.info[3];
        let side = GRID_SIDE as f32;
        if cx < 0.0 || cz < 0.0 || cx >= side || cz >= side {
            return 0;
        }
        self.cells[cz as usize * GRID_SIDE + cx as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lamp(x: f32, z: f32, range: f32) -> SpotLightUniform {
        SpotLightUniform { pos: [x, 2.0, z, range], ..SpotLightUniform::ZERO }
    }

    #[test]
    fn every_point_in_reach_of_a_lamp_has_its_bit() {
        let lamps: Vec<_> = (0..MAX_LAMPS)
            .map(|i| lamp(4000.0 + (i * 37 % 101) as f32, -3000.0 + (i * 53 % 89) as f32, 3.0 + (i % 12) as f32))
            .collect();
        let grid = LampGrid::new(&lamps);
        let mut skipped = 0;
        for i in 0..400 {
            for j in 0..400 {
                let (x, z) = (3975.0 + i as f32 * 0.4, -3025.0 + j as f32 * 0.4);
                let mask = grid.mask_at(x, z);
                for (bit, l) in lamps.iter().enumerate() {
                    let in_reach = (x - l.pos[0]).hypot(z - l.pos[2]) < l.pos[3];
                    let has_bit = mask & (1 << bit) != 0;
                    assert!(has_bit || !in_reach, "lamp {bit} is missing at {x}, {z}");
                    skipped += u32::from(!has_bit);
                }
            }
        }
        assert!(skipped > 400 * 400 * 24, "most lamps are left out of most cells: {skipped}");
    }

    #[test]
    fn no_lamps_gives_empty_cells_and_the_shader_has_the_same_size() {
        let grid = LampGrid::new(&[SpotLightUniform::ZERO; MAX_LAMPS]);
        assert!(grid.cells.iter().all(|c| *c == 0));
        assert!(include_str!("../lit.wgsl").contains(&format!("const LAMP_GRID_SIDE = {GRID_SIDE}u;")));
    }
}
