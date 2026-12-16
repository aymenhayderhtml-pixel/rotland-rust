//! Terrain cut for subway shafts (pure). One mask per 64 m chunk, 32 x 32 cells of 2 m.
//!
//! A cell is cut when its centre lies inside a shaft's cut rectangle. The mask is row-major
//! (`j * 32 + i`), the same order the physics ground trimesh uses for its cells.

use glam::{IVec2, Vec2};

use crate::metro::subway::{SubwayStation, TERRAIN_CELL_M};

/// Chunk edge in metres (same as `WorldGenerator::CHUNK_SIZE`). // new: DECISIONS 2026-11-28 (chunk grid)
const CHUNK_SIZE_M: f32 = 64.0;
/// Cells per chunk side (same as `physics::CHUNK_CELLS`). // new: DECISIONS 2026-11-28 (chunk grid)
pub const CUT_CELLS: usize = 32;

/// The cut mask for chunk `coord` (`None` when no shaft touches it, which is most chunks).
pub fn cut_cells(stations: &[SubwayStation], coord: IVec2) -> Option<Vec<bool>> {
    let origin = Vec2::new(coord.x as f32, coord.y as f32) * CHUNK_SIZE_M;
    let far = origin + Vec2::splat(CHUNK_SIZE_M);
    let mut mask: Option<Vec<bool>> = None;
    // Shaft rectangles, then the underground rooms (hall, platform, strip) of each station.
    let rects = stations.iter().flat_map(|st| {
        st.shafts.iter().map(|s| (s.cut_min, s.cut_max)).chain(st.room_cuts.iter().copied())
    });
    for (cut_min, cut_max) in rects {
        let touches = cut_max.x > origin.x && cut_min.x < far.x && cut_max.y > origin.y && cut_min.y < far.y;
        if !touches {
            continue;
        }
        let cells = mask.get_or_insert_with(|| vec![false; CUT_CELLS * CUT_CELLS]);
        for j in 0..CUT_CELLS {
            for i in 0..CUT_CELLS {
                let c = origin
                    + Vec2::new((i as f32 + 0.5) * TERRAIN_CELL_M, (j as f32 + 0.5) * TERRAIN_CELL_M);
                let inside = c.x >= cut_min.x && c.x <= cut_max.x && c.y >= cut_min.y && c.y <= cut_max.y;
                if inside {
                    cells[j * CUT_CELLS + i] = true;
                }
            }
        }
    }
    mask
}
