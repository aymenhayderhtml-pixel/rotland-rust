//! The convex shapes of one radio tower collider: four thin legs and the top platform.

use game::towers::TowerConfigData;
use glam::Vec3;

/// The convex shapes of one tower collider: four thin legs and the top platform.
// new: DECISIONS 2026-12-10 (legs 0.56 m thick, platform 0.3 m thick: matches the 25 m lattice model)
pub(super) fn tower_shapes(cfg: &TowerConfigData) -> Vec<Vec<[f32; 3]>> {
    let mut shapes = Vec::new();
    let leg_half = cfg.leg_half_m.max(0.1);
    let leg_height = cfg.leg_height_m.max(1.0);
    for sx in [-1.0, 1.0] {
        for sz in [-1.0, 1.0] {
            shapes.push(box_convex(
                Vec3::new(0.28, leg_height * 0.5, 0.28),
                Vec3::new(sx * leg_half, leg_height * 0.5, sz * leg_half),
            ));
        }
    }
    shapes.push(box_convex(
        Vec3::new(
            cfg.platform_half_m.max(0.2),
            0.15,
            cfg.platform_half_m.max(0.2),
        ),
        Vec3::new(0.0, cfg.top_height_m.max(0.5) - 0.15, 0.0),
    ));
    shapes
}

/// Eight corner points of a box (a convex hull the physics can take).
fn box_convex(half: Vec3, centre: Vec3) -> Vec<[f32; 3]> {
    let mut out = Vec::with_capacity(8);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            for sz in [-1.0, 1.0] {
                out.push([
                    centre.x + sx * half.x,
                    centre.y + sy * half.y,
                    centre.z + sz * half.z,
                ]);
            }
        }
    }
    out
}
