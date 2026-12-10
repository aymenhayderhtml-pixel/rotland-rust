//! Tests for the New Halden Sewers layout, mesh and site (V10 W5 W4C).

use glam::{Vec2, Vec3};

use super::*;
use crate::city::{CityLayout, StreetSegment};
use crate::inside_world::{InsideLayout, classify};

fn sewers() -> (SewersConfig, SewerLayout) {
    let cfg = SewersConfig::load().expect("data/sewers.json");
    let layout = SewerLayout::new(&cfg);
    (cfg, layout)
}

#[test]
fn the_sewers_data_loads() {
    let (_, layout) = sewers();
    assert!(layout.spaces().len() >= 10, "tunnels, junctions, the pump room and the shaft");
    assert!(!layout.links().is_empty());
    assert_eq!(layout.of_kind(SpaceKind::Manhole).len(), 1, "one manhole");
    assert_eq!(layout.of_kind(SpaceKind::Ladder).len(), 1, "one ladder shaft");
    assert!(layout.of_kind(SpaceKind::Junction).len() >= 3, "several junction rooms");
    assert!(!layout.of_kind(SpaceKind::Pump).is_empty(), "a pump room");
    assert!(!layout.water_spaces().is_empty(), "the water channel");
}

#[test]
fn every_space_is_reachable_from_the_manhole() {
    let (_, layout) = sewers();
    let manhole = layout.space_index("manhole").expect("the manhole");
    let hops = layout.hops_from(manhole);
    for (i, h) in hops.iter().enumerate() {
        assert_ne!(*h, usize::MAX, "space {} cannot be reached from the manhole", layout.spaces()[i].id);
    }
    // Every junction is on the walkable network from the manhole.
    for j in layout.of_kind(SpaceKind::Junction) {
        assert_ne!(hops[j], usize::MAX, "junction {} is not connected", layout.spaces()[j].id);
    }
}

#[test]
fn every_space_holds_its_own_centre() {
    let (_, layout) = sewers();
    for (i, space) in layout.spaces().iter().enumerate() {
        assert_eq!(layout.part_at(space.centre()), Some(i), "centre of {}", space.id);
        assert_eq!(layout.part_index(&space.id), Some(i));
        assert_eq!(layout.part_name(i), space.id);
    }
    assert_eq!(layout.part_at(Vec3::splat(10_000.0)), None, "far away is no part");
}

#[test]
fn every_link_shares_a_face() {
    let (_, layout) = sewers();
    let overlap = |lo0: f32, hi0: f32, lo1: f32, hi1: f32| lo0.max(lo1) < hi0.min(hi1);
    for l in layout.links() {
        let (a, b) = (&layout.spaces()[l.a], &layout.spaces()[l.b]);
        let face_x = (a.min.x - b.max.x).abs() < 1e-3 || (a.max.x - b.min.x).abs() < 1e-3;
        let face_z = (a.min.z - b.max.z).abs() < 1e-3 || (a.max.z - b.min.z).abs() < 1e-3;
        let x_overlap = overlap(a.min.x, a.max.x, b.min.x, b.max.x);
        let z_overlap = overlap(a.min.z, a.max.z, b.min.z, b.max.z);
        let y_overlap = overlap(a.min.y, a.max.y, b.min.y, b.max.y);
        assert!(y_overlap, "link {} - {} shares no height", a.id, b.id);
        assert!((face_x && z_overlap) || (face_z && x_overlap), "link {} - {} does not touch", a.id, b.id);
    }
}

#[test]
fn every_space_has_a_valid_mesh() {
    let (cfg, layout) = sewers();
    for (i, space) in layout.spaces().iter().enumerate() {
        let m = build_space(&cfg, &layout, i);
        assert!(!m.indices.is_empty(), "space {} has triangles", space.id);
        assert_eq!(m.bounds, (space.min, space.max), "space {} bounds", space.id);
        assert_eq!(m.parts, vec![i]);
        assert_eq!(m.positions.len(), m.colors.len(), "one colour per vertex");
        assert_eq!(m.indices.len() % 3, 0);
        for t in m.indices.as_chunks::<3>().0 {
            let p = [m.positions[t[0] as usize], m.positions[t[1] as usize], m.positions[t[2] as usize]];
            let area = (p[1] - p[0]).cross(p[2] - p[0]).length();
            assert!(area > 1e-6, "space {} has a flat triangle", space.id);
        }
        assert!(!m.collider_tris.is_empty(), "space {} has colliders", space.id);
        let all: std::collections::HashSet<[u32; 3]> = m.indices.as_chunks::<3>().0.iter().copied().collect();
        for t in &m.collider_tris {
            assert!(all.contains(t), "space {}: a collider is a real triangle", space.id);
        }
        if space.water {
            assert!(
                m.collider_tris.len() < m.indices.len() / 3,
                "space {}: the water surface is drawn but not solid",
                space.id
            );
        }
    }
}

#[test]
fn inside_mode_starts_outside_at_the_manhole() {
    let (_, layout) = sewers();
    let manhole = layout.space_index("manhole").expect("the manhole");
    let junction = layout.of_kind(SpaceKind::Junction)[0];
    let at_manhole = classify(&layout, &[manhole], layout.spaces()[manhole].centre());
    assert!(!at_manhole.inside, "standing at the manhole still shows the street");
    let in_room = classify(&layout, &[manhole], layout.spaces()[junction].centre());
    assert!(in_room.inside, "past the manhole the sewers are drawn alone");
}

#[test]
fn the_water_channel_slows_only_in_the_channel() {
    let (cfg, layout) = sewers();
    let wet = layout.water_spaces()[0];
    let space = &layout.spaces()[wet];
    let centre = space.centre();
    // Standing on the channel bed: waist deep.
    let bed = Vec3::new(centre.x, space.min.y + 0.01, centre.z);
    let depth = layout.water_at(bed).expect("the channel bed is in the water");
    assert!((depth - (layout.water_level() - bed.y)).abs() < 1e-4);
    // On the walkway, above the water surface.
    let walk_y = layout.water_level() + cfg.walkway_above_water_m;
    let walkway = Vec3::new(space.min.x + 0.5, walk_y, centre.z);
    assert_eq!(layout.water_at(walkway), None, "the walkway is dry");
    // A dry junction room.
    let dry = layout.of_kind(SpaceKind::Junction)[0];
    assert_eq!(layout.water_at(layout.spaces()[dry].centre()), None, "junction rooms are dry");
}

fn test_city() -> CityLayout {
    CityLayout {
        origin: Vec2::ZERO,
        size: 1000.0,
        blocks: Vec::new(),
        streets: vec![
            StreetSegment { a: Vec2::new(100.0, 500.0), b: Vec2::new(300.0, 500.0), width: 12.0, blocked: false, avenue: true },
            StreetSegment { a: Vec2::new(500.0, 300.0), b: Vec2::new(500.0, 500.0), width: 8.0, blocked: false, avenue: false },
        ],
        lots: Vec::new(),
        entry: Vec2::ZERO,
        road: Vec::new(),
    }
}

#[test]
fn the_site_sits_on_the_city_street() {
    let (cfg, _) = sewers();
    let city = test_city();
    let ground = |x: f32, z: f32| 12.0 + x * 0.001 + z * 0.002;
    let site = place_in_city(&cfg, &city, ground).expect("a city street");
    // The street nearest the centre (500, 500) is the vertical one at x = 500.
    assert!((site.origin.x - 500.0).abs() < 1e-3, "on the nearest street");
    assert!((site.origin.z - 400.0).abs() < 1e-3, "its midpoint");
    assert!((site.origin.y - ground(site.origin.x, site.origin.z)).abs() < 1e-4);
    // Local/world round trip keeps inside mode exact.
    let local = Vec3::new(3.0, -4.0, 11.0);
    let back = site.to_local(site.to_world(local));
    assert!(back.abs_diff_eq(local, 1e-4), "site round trip");
}

#[test]
fn the_site_rejects_a_street_too_far() {
    let (mut cfg, _) = sewers();
    cfg.site.city_max_dist_m = 1.0;
    let city = test_city();
    assert_eq!(place_in_city(&cfg, &city, |_, _| 0.0), None, "the manhole stays in New Halden");
}
