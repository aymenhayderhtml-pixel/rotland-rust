//! Tests for the Sector 4 Bunker layout, mesh and site (V10 W4B).

use glam::{Vec2, Vec3};

use super::*;
use crate::biome::BiomeId;
use crate::inside_world::{InsideLayout, classify};

fn bunker() -> (BunkerConfig, BunkerLayout) {
    let cfg = BunkerConfig::load().expect("data/bunker.json");
    let layout = BunkerLayout::new(&cfg);
    (cfg, layout)
}

#[test]
fn the_bunker_data_loads() {
    let (cfg, layout) = bunker();
    assert!(layout.spaces().len() >= 10, "a bunker has rooms, halls and stairs");
    assert!(!layout.links().is_empty());
    assert!(cfg.spaces.iter().any(|s| s.kind == SpaceKind::Hatch), "there is a hatch");
    assert!(layout.of_kind(SpaceKind::Stairs).len() >= 2, "two stairwells for two levels");
}

#[test]
fn every_space_is_reachable_from_the_hatch() {
    let (_, layout) = bunker();
    let hatch = layout.space_index("hatch").expect("the hatch");
    let hops = layout.hops_from(hatch);
    for (i, h) in hops.iter().enumerate() {
        assert_ne!(*h, usize::MAX, "space {} cannot be reached from the hatch", layout.spaces()[i].id);
    }
}

#[test]
fn the_stairs_join_two_floors() {
    let (_, layout) = bunker();
    for part in layout.of_kind(SpaceKind::Stairs) {
        let n = layout.neighbours(part);
        assert_eq!(n.len(), 2, "stairwell {} joins exactly two spaces", layout.spaces()[part].id);
        let (a, b) = (layout.spaces()[n[0]].floor_y(), layout.spaces()[n[1]].floor_y());
        assert!((a - b).abs() >= 3.0, "stairwell {} must change floor", layout.spaces()[part].id);
    }
}

#[test]
fn every_space_holds_its_own_centre() {
    let (_, layout) = bunker();
    for (i, space) in layout.spaces().iter().enumerate() {
        assert_eq!(layout.part_at(space.centre()), Some(i), "centre of {}", space.id);
        assert_eq!(layout.part_index(&space.id), Some(i));
        assert_eq!(layout.part_name(i), space.id);
    }
    assert_eq!(layout.part_at(Vec3::splat(10_000.0)), None, "far away is no part");
}

#[test]
fn every_link_shares_a_face() {
    let (_, layout) = bunker();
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
    let (cfg, layout) = bunker();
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
    }
}

#[test]
fn inside_mode_starts_outside_at_the_hatch() {
    let (_, layout) = bunker();
    let hatch = layout.space_index("hatch").expect("the hatch");
    let barracks = layout.space_index("barracks").expect("the barracks");
    let at_hatch = classify(&layout, &[hatch], layout.spaces()[hatch].centre());
    assert!(!at_hatch.inside, "standing in the hatch still shows the outside world");
    let in_room = classify(&layout, &[hatch], layout.spaces()[barracks].centre());
    assert!(in_room.inside, "past the hatch the bunker is drawn alone");
}

#[test]
fn the_site_search_finds_a_flat_allowed_spot() {
    let (cfg, _) = bunker();
    let natural = |_x: f32, _z: f32| 10.0f32;
    let biome = |_x: f32, _z: f32| BiomeId::Mountains;
    let blocked = |_x: f32, _z: f32| false;
    let inp = SiteInputs { natural: &natural, biome: &biome, is_blocked: &blocked, centre: Vec2::ZERO };
    let found = find_site(&cfg, 7, &inp);
    assert!(!found.fallback);
    assert!((found.site.origin.y - 10.0).abs() < 1e-4);
    // Same seed, same site: the hatch does not move between runs.
    let again = find_site(&cfg, 7, &inp);
    assert_eq!(found.site, again.site);
}

#[test]
fn the_site_search_avoids_blocked_ground() {
    let (cfg, _) = bunker();
    let natural = |_x: f32, _z: f32| 0.0f32;
    let biome = |_x: f32, _z: f32| BiomeId::Badlands;
    // Everything near the centre is blocked; only far away is free.
    let blocked = |x: f32, z: f32| x.hypot(z) < 1000.0;
    let inp = SiteInputs { natural: &natural, biome: &biome, is_blocked: &blocked, centre: Vec2::ZERO };
    let found = find_site(&cfg, 3, &inp);
    assert!(found.site.origin.x.hypot(found.site.origin.z) >= 1000.0, "the hatch keeps off blocked ground");
}

#[test]
fn the_hatch_is_where_the_bunker_meets_the_ground() {
    let (_, layout) = bunker();
    let hatch = layout.space_index("hatch").expect("the hatch");
    let space = &layout.spaces()[hatch];
    assert_eq!(space.min.y, 0.0, "the hatch floor is the bunker's origin");
    let site = BunkerSite { origin: Vec3::new(120.0, 7.5, -60.0), yaw: 1.1 };
    let world = site.to_world(space.centre());
    let back = site.to_local(world);
    assert!(back.abs_diff_eq(space.centre(), 1e-4), "site round trip");
}
