//! Night glow for the camp floodlights: a small self-lit lens in front of each lamp glass.
//!
//! The lens is a flat fan built in lamp space and drawn with vertex alpha 0 (self-lit, see
//! `car_visuals.rs`). It casts no shadow and adds no light source. One instance per lamp glass.

use std::f32::consts::TAU;

use engine::render::GpuMesh;
use glam::{Mat4, Vec3};
use pack::PackVertex;
use world::{CampLayoutConfigData, PropInstance};

/// The floodlight mast model name (`world/src/camp_layout/buildings.rs`).
pub const FLOODLIGHT_MODEL: &str = "camp_floodlight";
// new: DECISIONS 2026-12-04 (lens glow size, a little inside the 0.27 m lamp glass)
const LENS_RADIUS: f32 = 0.22;
// new: DECISIONS 2026-12-04 (lens 0.15 m in front of the glass centre: at 0.03 m the lamp housing hid it; seen in the night picture)
const LENS_FRONT: f32 = 0.15;
// new: DECISIONS 2026-12-04 (the lamp glass tilts 15 degrees down, as in camp_floodlight.py)
const LENS_TILT_DEG: f32 = 15.0;
// new: DECISIONS 2026-12-04 (lens fan segments: a cheap round shape)
const LENS_SEGMENTS: usize = 8;
/// Warm white, alpha 0 = fully self-lit.
const GLOW_COLOR: [u8; 4] = [255, 248, 214, 0];

/// The lens fan in lamp space (centre at the origin, facing +Z and tilted down).
pub fn lens_mesh(device: &wgpu::Device) -> GpuMesh {
    let tilt = Mat4::from_rotation_x(LENS_TILT_DEG.to_radians());
    let at = |p: Vec3| tilt.transform_point3(p + Vec3::Z * LENS_FRONT);
    let ring: Vec<Vec3> = (0..LENS_SEGMENTS)
        .map(|i| {
            let a = i as f32 / LENS_SEGMENTS as f32 * TAU;
            Vec3::new(LENS_RADIUS * a.cos(), LENS_RADIUS * a.sin(), 0.0)
        })
        .collect();
    let mut verts = Vec::with_capacity(LENS_SEGMENTS * 3);
    for i in 0..LENS_SEGMENTS {
        let p0 = at(Vec3::ZERO);
        let p1 = at(ring[i]);
        let p2 = at(ring[(i + 1) % LENS_SEGMENTS]);
        // Both windings: the lens must show whichever way the mast faces (the pipeline culls back faces).
        push_tri(&mut verts, p0, p1, p2);
        push_tri(&mut verts, p0, p2, p1);
    }
    GpuMesh::new(device, "camp floodlight lens", &verts)
}

fn push_tri(out: &mut Vec<PackVertex>, p0: Vec3, p1: Vec3, p2: Vec3) {
    let n = (p1 - p0).cross(p2 - p0).normalize_or_zero();
    for p in [p0, p1, p2] {
        out.push(PackVertex { position: p.to_array(), normal: n.to_array(), color: GLOW_COLOR, bone: 0, _pad: [0; 3] });
    }
}

/// Camp night for the lamp glow: 20:00 to 05:00, the same night as the camp director.
// godot: CampLifeDirector.cs Tick (night ends at 05:00)
pub fn glow_is_night(hour: f32) -> bool {
    hour >= 20.0 || hour < 5.0
}

/// One matrix per lamp glass: every floodlight mast in `props`, two lamps each.
/// Empty when it is day. Masts exist only at guards level 3, so lower levels give none.
pub fn lens_matrices(props: &[PropInstance], layout: &CampLayoutConfigData, is_night: bool) -> Vec<Mat4> {
    if !is_night {
        return Vec::new();
    }
    let lens = Vec3::from_array(layout.floodlight_lens);
    let spacing = layout.floodlight_lens_spacing;
    let mut out = Vec::new();
    for p in props.iter().filter(|p| p.model == FLOODLIGHT_MODEL) {
        let mast = Mat4::from_translation(p.position) * Mat4::from_rotation_y(p.yaw) * Mat4::from_scale(Vec3::splat(p.scale));
        for sx in [-spacing, spacing] {
            out.push(mast * Mat4::from_translation(lens + Vec3::X * sx));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::{camp_upgrade_props, CampLevels, SettlementSite};

    fn props_at(guards: u8) -> Vec<PropInstance> {
        let site = SettlementSite::new("camp_0", Vec3::new(100.0, 5.0, -100.0), 0.0);
        let levels = CampLevels { walls: 3, guards, workshop: 3, traders: 4, gunsmith: 3 };
        camp_upgrade_props(&site, levels)
    }

    #[test]
    fn guard_wiring_lens_four_lamps_at_night_level_3() {
        let layout = CampLayoutConfigData::load_default();
        let props = props_at(3);
        assert_eq!(lens_matrices(&props, &layout, true).len(), 4);
    }

    #[test]
    fn guard_wiring_lens_none_by_day() {
        let layout = CampLayoutConfigData::load_default();
        assert!(lens_matrices(&props_at(3), &layout, false).is_empty());
    }

    #[test]
    fn camp_fix_glow_night_is_20_to_5() {
        assert!(glow_is_night(20.0));
        assert!(glow_is_night(23.5));
        assert!(glow_is_night(4.9));
        assert!(!glow_is_night(5.0), "glow ends at 05:00, not 06:00");
        assert!(!glow_is_night(5.5));
        assert!(!glow_is_night(19.9));
    }

    #[test]
    fn guard_wiring_lens_none_below_level_3() {
        let layout = CampLayoutConfigData::load_default();
        assert!(lens_matrices(&props_at(2), &layout, true).is_empty());
        assert!(lens_matrices(&props_at(0), &layout, true).is_empty());
    }
}
