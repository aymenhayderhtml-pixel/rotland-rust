use glam::Vec2;
use crate::city::config::{BuildingWeight, CityConfigData, District};
use crate::random::DotnetRandom;

mod sides;

// new: DECISIONS 2026-11-21
const MAX_ATTEMPTS: usize = 20;

/// A placed building lot.
#[derive(Debug, Clone, PartialEq)]
pub struct CityLot {
    pub building_id: String,
    pub center: Vec2,
    pub size: Vec2,
    pub yaw: f32,
    pub district: District,
}

impl CityLot {
    /// Axis-aligned bounding box (min, max).
    /// When facing South (yaw ~ 0) or North (yaw ~ PI), size.x is width along X, size.y is depth along Y.
    /// When facing West or East, size.x is width along Y, size.y is depth along X.
    pub fn aabb(&self) -> (Vec2, Vec2) {
        let (half_x, half_y) = if self.yaw.cos().abs() > 0.5 {
            (self.size.x * 0.5, self.size.y * 0.5)
        } else {
            (self.size.y * 0.5, self.size.x * 0.5)
        };
        (
            self.center - Vec2::new(half_x, half_y),
            self.center + Vec2::new(half_x, half_y),
        )
    }
}

/// Generates lots along the edges of all non-park present blocks.
pub(crate) fn generate_lots(
    origin: Vec2,
    blocks: &[crate::city::layout::CityBlock],
    cfg: &CityConfigData,
    rng: &mut DotnetRandom,
) -> Vec<CityLot> {
    let mut lots = Vec::new();
    let n = cfg.blocks;

    for (idx, block) in blocks.iter().enumerate() {
        if !block.present || block.district == District::Park {
            continue;
        }
        let bx = (idx as i32) % n;
        let by = (idx as i32) / n;

        let Some((usable_min, usable_max)) = block_usable_bounds(origin, bx, by, cfg) else {
            continue;
        };

        let weights = cfg.districts.weights_for(block.district);
        if weights.is_empty() {
            continue;
        }
        let total_weight: u32 = weights.iter().map(|w| w.weight).sum();
        if total_weight == 0 {
            continue;
        }

        lots.extend(place_block_lots(
            block,
            usable_min,
            usable_max,
            cfg,
            weights,
            total_weight,
            rng,
        ));
    }

    lots
}

/// The buildable rectangle inside one block, after roads and gaps are taken out.
fn block_usable_bounds(
    origin: Vec2,
    bx: i32,
    by: i32,
    cfg: &CityConfigData,
) -> Option<(Vec2, Vec2)> {
    let block_min = origin + Vec2::new(bx as f32 * cfg.block_size, by as f32 * cfg.block_size);
    let block_max = block_min + Vec2::splat(cfg.block_size);

    let w_south = if by % cfg.avenue_every == 0 {
        cfg.avenue_width
    } else {
        cfg.street_width
    };
    let w_north = if (by + 1) % cfg.avenue_every == 0 {
        cfg.avenue_width
    } else {
        cfg.street_width
    };
    let w_west = if bx % cfg.avenue_every == 0 {
        cfg.avenue_width
    } else {
        cfg.street_width
    };
    let w_east = if (bx + 1) % cfg.avenue_every == 0 {
        cfg.avenue_width
    } else {
        cfg.street_width
    };

    let usable_min = Vec2::new(
        block_min.x + w_west * 0.5 + cfg.lot_gap,
        block_min.y + w_south * 0.5 + cfg.lot_gap,
    );
    let usable_max = Vec2::new(
        block_max.x - w_east * 0.5 - cfg.lot_gap,
        block_max.y - w_north * 0.5 - cfg.lot_gap,
    );

    if usable_max.x <= usable_min.x || usable_max.y <= usable_min.y {
        return None;
    }
    Some((usable_min, usable_max))
}

/// Draws one building id from the district weights (one random draw).
fn choose_building<'a>(
    weights: &'a [BuildingWeight],
    rng: &mut DotnetRandom,
    total_weight: u32,
) -> &'a str {
    let mut pick = rng.next(total_weight as i32) as u32;
    let mut building_id = &weights[0].id;
    for bw in weights {
        if pick < bw.weight {
            building_id = &bw.id;
            break;
        }
        pick -= bw.weight;
    }
    building_id
}

/// Fills one block with lots, trying sides in a random order until one fits.
fn place_block_lots(
    block: &crate::city::layout::CityBlock,
    usable_min: Vec2,
    usable_max: Vec2,
    cfg: &CityConfigData,
    weights: &[BuildingWeight],
    total_weight: u32,
    rng: &mut DotnetRandom,
) -> Vec<CityLot> {
    let mut block_lots: Vec<CityLot> = Vec::new();
    let mut failures = 0;

    while failures < MAX_ATTEMPTS && block_lots.len() < cfg.max_lots_per_block {
        let building_id = choose_building(weights, rng, total_weight);

        let size_pair = match cfg.buildings.get(building_id) {
            Some(s) => *s,
            None => {
                failures += 1;
                continue;
            }
        };
        let width = size_pair[0];
        let depth = size_pair[1];

        let start_side = rng.next(4);
        let mut placed = false;

        for side_offset in 0..4 {
            let side = (start_side + side_offset) % 4;
            if let Some(lot) = sides::try_side(
                side,
                usable_min,
                usable_max,
                width,
                depth,
                building_id,
                block.district,
                cfg.lot_gap,
                &block_lots,
            ) {
                block_lots.push(lot);
                placed = true;
                break;
            }
        }

        if placed {
            failures = 0;
        } else {
            failures += 1;
        }
    }

    block_lots
}

fn lot_collides(cand_min: Vec2, cand_max: Vec2, existing: &[CityLot], lot_gap: f32) -> bool {
    for ex in existing {
        let (ex_min, ex_max) = ex.aabb();
        let overlap_x = cand_min.x - ex_max.x < lot_gap && ex_min.x - cand_max.x < lot_gap;
        let overlap_y = cand_min.y - ex_max.y < lot_gap && ex_min.y - cand_max.y < lot_gap;
        if overlap_x && overlap_y {
            return true;
        }
    }
    false
}
