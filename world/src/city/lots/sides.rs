//! One side of a block: where a building lot fits along that edge, if anywhere.

use glam::Vec2;

use super::{CityLot, lot_collides};
use crate::city::config::District;

/// Tries to place a lot on one side of a block. Sides are numbered like the original loop:
/// 0 = south, 1 = north, 2 = west, 3 = east.
#[allow(clippy::too_many_arguments)]
pub(super) fn try_side(
    side: i32,
    usable_min: Vec2,
    usable_max: Vec2,
    width: f32,
    depth: f32,
    building_id: &str,
    district: District,
    lot_gap: f32,
    existing: &[CityLot],
) -> Option<CityLot> {
    match side {
        0 => try_south(
            usable_min, usable_max, width, depth, building_id, district, lot_gap, existing,
        ),
        1 => try_north(
            usable_min, usable_max, width, depth, building_id, district, lot_gap, existing,
        ),
        2 => try_west(
            usable_min, usable_max, width, depth, building_id, district, lot_gap, existing,
        ),
        _ => try_east(
            usable_min, usable_max, width, depth, building_id, district, lot_gap, existing,
        ),
    }
}

fn lot(
    building_id: &str,
    center: Vec2,
    width: f32,
    depth: f32,
    yaw: f32,
    district: District,
) -> CityLot {
    CityLot {
        building_id: building_id.to_string(),
        center,
        size: Vec2::new(width, depth),
        yaw,
        district,
    }
}

#[allow(clippy::too_many_arguments)]
fn try_south(
    usable_min: Vec2,
    usable_max: Vec2,
    width: f32,
    depth: f32,
    building_id: &str,
    district: District,
    lot_gap: f32,
    existing: &[CityLot],
) -> Option<CityLot> {
    // South side (faces -Y, yaw = 0)
    let yaw = 0.0;
    let half_x = width * 0.5;
    let half_y = depth * 0.5;
    let lot_y = usable_min.y + half_y;
    if lot_y + half_y > usable_max.y {
        return None;
    }
    let min_x = usable_min.x + half_x;
    let max_x = usable_max.x - half_x;
    if min_x > max_x {
        return None;
    }

    let mut candidates = vec![min_x];
    for ex in existing {
        let (_, ex_max) = ex.aabb();
        let c_x = ex_max.x + lot_gap + half_x;
        if c_x >= min_x && c_x <= max_x {
            candidates.push(c_x);
        }
    }

    for cx in candidates {
        let cand_min = Vec2::new(cx - half_x, usable_min.y);
        let cand_max = Vec2::new(cx + half_x, usable_min.y + depth);
        if !lot_collides(cand_min, cand_max, existing, lot_gap) {
            return Some(lot(
                building_id,
                Vec2::new(cx, lot_y),
                width,
                depth,
                yaw,
                district,
            ));
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn try_north(
    usable_min: Vec2,
    usable_max: Vec2,
    width: f32,
    depth: f32,
    building_id: &str,
    district: District,
    lot_gap: f32,
    existing: &[CityLot],
) -> Option<CityLot> {
    // North side (faces +Y, yaw = PI)
    let yaw = std::f32::consts::PI;
    let half_x = width * 0.5;
    let half_y = depth * 0.5;
    let lot_y = usable_max.y - half_y;
    if lot_y - half_y < usable_min.y {
        return None;
    }
    let min_x = usable_min.x + half_x;
    let max_x = usable_max.x - half_x;
    if min_x > max_x {
        return None;
    }

    let mut candidates = vec![min_x];
    for ex in existing {
        let (_, ex_max) = ex.aabb();
        let c_x = ex_max.x + lot_gap + half_x;
        if c_x >= min_x && c_x <= max_x {
            candidates.push(c_x);
        }
    }

    for cx in candidates {
        let cand_min = Vec2::new(cx - half_x, usable_max.y - depth);
        let cand_max = Vec2::new(cx + half_x, usable_max.y);
        if !lot_collides(cand_min, cand_max, existing, lot_gap) {
            return Some(lot(
                building_id,
                Vec2::new(cx, lot_y),
                width,
                depth,
                yaw,
                district,
            ));
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn try_west(
    usable_min: Vec2,
    usable_max: Vec2,
    width: f32,
    depth: f32,
    building_id: &str,
    district: District,
    lot_gap: f32,
    existing: &[CityLot],
) -> Option<CityLot> {
    // West side (faces -X, yaw = PI/2)
    let yaw = std::f32::consts::FRAC_PI_2;
    let half_x = depth * 0.5;
    let half_y = width * 0.5;
    let lot_x = usable_min.x + half_x;
    if lot_x + half_x > usable_max.x {
        return None;
    }
    let min_y = usable_min.y + half_y;
    let max_y = usable_max.y - half_y;
    if min_y > max_y {
        return None;
    }

    let mut candidates = vec![min_y];
    for ex in existing {
        let (_, ex_max) = ex.aabb();
        let c_y = ex_max.y + lot_gap + half_y;
        if c_y >= min_y && c_y <= max_y {
            candidates.push(c_y);
        }
    }

    for cy in candidates {
        let cand_min = Vec2::new(usable_min.x, cy - half_y);
        let cand_max = Vec2::new(usable_min.x + depth, cy + half_y);
        if !lot_collides(cand_min, cand_max, existing, lot_gap) {
            return Some(lot(
                building_id,
                Vec2::new(lot_x, cy),
                width,
                depth,
                yaw,
                district,
            ));
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn try_east(
    usable_min: Vec2,
    usable_max: Vec2,
    width: f32,
    depth: f32,
    building_id: &str,
    district: District,
    lot_gap: f32,
    existing: &[CityLot],
) -> Option<CityLot> {
    // East side (faces +X, yaw = -PI/2)
    let yaw = -std::f32::consts::FRAC_PI_2;
    let half_x = depth * 0.5;
    let half_y = width * 0.5;
    let lot_x = usable_max.x - half_x;
    if lot_x - half_x < usable_min.x {
        return None;
    }
    let min_y = usable_min.y + half_y;
    let max_y = usable_max.y - half_y;
    if min_y > max_y {
        return None;
    }

    let mut candidates = vec![min_y];
    for ex in existing {
        let (_, ex_max) = ex.aabb();
        let c_y = ex_max.y + lot_gap + half_y;
        if c_y >= min_y && c_y <= max_y {
            candidates.push(c_y);
        }
    }

    for cy in candidates {
        let cand_min = Vec2::new(usable_max.x - depth, cy - half_y);
        let cand_max = Vec2::new(usable_max.x, cy + half_y);
        if !lot_collides(cand_min, cand_max, existing, lot_gap) {
            return Some(lot(
                building_id,
                Vec2::new(lot_x, cy),
                width,
                depth,
                yaw,
                district,
            ));
        }
    }
    None
}
