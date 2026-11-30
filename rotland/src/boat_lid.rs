//! The depth "lid" over the inside of each floating boat (R50-11).
//!
//! The lake's water sheet is drawn after the solid objects. Inside a boat the floor sits below the water
//! line, so the water covered it (pale tint) and its shore foam showed as white patches. The lid is a flat
//! fan of triangles at the water line, inside the inner wall, drawn depth-only just before the water.
//! The water behind it fails the depth test there. Outside the hull nothing changes.

use std::sync::OnceLock;

use game::boats::{BoatKind, HullShape};
use glam::{Vec2, Vec3};
use world::LakeLayout;

use crate::boat_world::BoatWorld;

/// The hull shape from `data/boat_hull.json`, read once (the defaults if the file cannot be read).
fn hull_shape() -> &'static HullShape {
    static SHAPE: OnceLock<HullShape> = OnceLock::new();
    SHAPE.get_or_init(|| HullShape::from_repo().unwrap_or_default())
}

/// Lid triangles for this frame (empty when there is no lake or no boats).
pub fn lid_triangles_for_scene(boats: Option<&BoatWorld>, lake: Option<&LakeLayout>) -> Vec<Vec3> {
    match (boats, lake) {
        (Some(bw), Some(lake)) => lid_triangles_for_frame(bw, lake, hull_shape()),
        _ => Vec::new(),
    }
}

/// Lid triangles (a flat list of positions, three per triangle) for every boat that floats.
pub fn lid_triangles_for_frame(bw: &BoatWorld, lake: &LakeLayout, shape: &HullShape) -> Vec<Vec3> {
    // Each boat's lid sits at its own float height (the river boat floats on its river, R50-08)
    let mut tris = Vec::new();
    for b in bw
        .boats
        .iter()
        .filter(|b| floats_as_lid(BoatKind::of(&b.id) == BoatKind::Motor, bw.motor.repaired))
    {
        let lid_y = bw.float_for(b, lake) + shape.lid_above_water_m;
        tris.extend(lid_triangles(&[(b.pos, b.yaw)], lid_y, shape));
    }
    tris
}

/// A rowing boat always floats. The motor boat floats only once it is repaired (a wreck sits on the beach).
pub fn floats_as_lid(is_motor: bool, motor_repaired: bool) -> bool {
    !is_motor || motor_repaired
}

/// Fan triangles for boats given as (centre on the ground plane, yaw), at height `lid_y`.
pub fn lid_triangles(boats: &[(Vec2, f32)], lid_y: f32, shape: &HullShape) -> Vec<Vec3> {
    let outline = shape.lid_outline();
    let mut tris = Vec::with_capacity(boats.len() * outline.len() * 3);
    for &(pos, yaw) in boats {
        let (fwd, right) = boat_axes(yaw);
        let centre = Vec3::new(pos.x, lid_y, pos.y);
        let rim: Vec<Vec3> = outline
            .iter()
            .map(|p| {
                let w = pos + fwd * p.x + right * p.y;
                Vec3::new(w.x, lid_y, w.y)
            })
            .collect();
        for i in 0..rim.len() {
            tris.push(centre);
            tris.push(rim[i]);
            tris.push(rim[(i + 1) % rim.len()]);
        }
    }
    tris
}

/// Boat forward (bow) and starboard directions on the ground plane, same convention as the boat code:
/// yaw 0 faces -Z, forward = (-sin yaw, -cos yaw).
pub fn boat_axes(yaw: f32) -> (Vec2, Vec2) {
    (Vec2::new(-yaw.sin(), -yaw.cos()), Vec2::new(yaw.cos(), -yaw.sin()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    fn local(p: Vec3, pos: Vec2, yaw: f32) -> Vec2 {
        let (fwd, right) = boat_axes(yaw);
        let d = Vec2::new(p.x, p.z) - pos;
        Vec2::new(d.dot(fwd), d.dot(right))
    }

    #[test]
    fn r50_11_lid_vertices_stay_inside_the_hull_outline() {
        let shape = HullShape::default();
        for yaw in [0.0, 0.7, -2.1, FRAC_PI_2] {
            let pos = Vec2::new(529.0, -1498.0);
            let tris = lid_triangles(&[(pos, yaw)], 5.6, &shape);
            assert_eq!(tris.len(), shape.lid_outline().len() * 3);
            for p in &tris {
                let l = local(*p, pos, yaw);
                if l.length() < 1e-4 {
                    continue; // the fan centre
                }
                assert!(l.x.abs() <= 1.8 + 1e-4, "along {l}");
                assert!(l.y.abs() <= shape.half_beam_at(l.x) + 1e-4, "lid vertex {l} is outside the table (yaw {yaw})");
            }
        }
    }

    #[test]
    fn r50_11_lid_sits_at_the_given_height_and_follows_yaw() {
        let shape = HullShape::default();
        let pos = Vec2::new(10.0, 20.0);
        let yaw = FRAC_PI_2;
        let tris = lid_triangles(&[(pos, yaw)], 3.25, &shape);
        assert!(tris.iter().all(|p| (p.y - 3.25).abs() < 1e-6));
        // The bow point of the outline (at the bow end, middle) sits ahead of the centre along the boat's forward.
        let (fwd, right) = boat_axes(yaw);
        let last = shape.waterline_half_beam_m.len() - 1;
        let bow = pos + fwd * shape.station_along(last) + right * shape.waterline_half_beam_m[last];
        let found = tris.iter().any(|p| (Vec2::new(p.x, p.z) - bow).length() < 1e-4);
        assert!(found, "no lid vertex at the bow corner {bow}");
    }

    #[test]
    fn r50_11_motor_boat_gets_a_lid_only_when_repaired() {
        assert!(floats_as_lid(false, false), "rowing boats always float");
        assert!(floats_as_lid(false, true));
        assert!(!floats_as_lid(true, false), "the wrecked motor boat sits on the beach");
        assert!(floats_as_lid(true, true), "the repaired motor boat floats");
    }

    #[test]
    fn r50_11_lid_height_is_water_plus_margin_for_both_boat_kinds() {
        // Both kinds share the water line (the motor model origin is lower, but the float height is the water).
        let shape = HullShape::default();
        let water = 5.55;
        let tris = lid_triangles(&[(Vec2::ZERO, 0.0)], water + shape.lid_above_water_m, &shape);
        assert!(tris.iter().all(|p| p.y > water + 0.05), "the lid must clear the 0.05 m wave crests");
    }
}
