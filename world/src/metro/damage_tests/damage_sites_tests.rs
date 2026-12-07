use glam::Vec3;

use super::super::soot_sheets;
use super::super::*;
use super::*;


#[test]
fn same_site_gives_same_sites_and_different_seed_differs() {
    let (mcfg, dcfg, world) = setup_world();
    let again = damage_sites(&world.layout, &world.towers, &dcfg);
    assert_eq!(world.damage, again);

    let mut moved = site(&mcfg);
    moved.center.x += 64.0;
    let other_layout = MetroLayout::generate(moved, &mcfg);
    let other_towers = plan_towers(&other_layout, &mcfg);
    let other = damage_sites(&other_layout, &other_towers, &dcfg);
    assert_ne!(
        (world.damage.fallen.block, world.damage.leaning.block, world.damage.burnt_block),
        (other.fallen.block, other.leaning.block, other.burnt_block)
    );
}

#[test]
fn nothing_on_reserved_block_or_avenue() {
    let (_, dcfg, world) = setup_world();
    let d = &world.damage;
    for bkey in [d.fallen.block, d.leaning.block, d.burnt_block] {
        let b = world.layout.block_at(bkey.0, bkey.1).expect("site block present");
        assert!(b.reserved.is_none(), "damage block {bkey:?} is reserved");
    }
    assert_ne!(d.fallen.block, d.leaning.block);
    assert_ne!(d.fallen.block, d.burnt_block);
    assert_ne!(d.leaning.block, d.burnt_block);

    for p in all_props(&world, &dcfg, &|_, _| 10.0) {
        let xz = Vec2::new(p.position.x, p.position.z);
        if let Some(b) = world.layout.block_at_point(xz) {
            assert!(b.reserved.is_none(), "{} landed on reserved block {:?}", p.model, (b.ix, b.iz));
        }
        if let Some(s) = world.layout.street_at(xz) {
            assert!(!s.avenue, "{} landed on avenue", p.model);
        }
    }
}

#[test]
fn tower_is_replaced_matches_fallen_leaning_and_crushed_only() {
    let (_, dcfg, world) = setup_world();
    let half_ext = Vec2::new(
        FALLEN_MODEL_LENGTH_M.clamp(dcfg.fallen_length_m[0], dcfg.fallen_length_m[1]) * 0.5,
        dcfg.fallen_width_m * 0.5,
    );
    let mut replaced_count = 0usize;
    for (i, t) in world.towers.iter().enumerate() {
        if world.damage.tower_is_replaced(i) {
            replaced_count += 1;
        } else {
            assert!(
                !obb_overlaps(world.damage.fallen.pos, world.damage.fallen.yaw, half_ext, t.pos, t.yaw, t.half),
                "non-replaced tower {i} overlaps fallen section"
            );
            assert_ne!(t.pos, world.damage.leaning.pos, "leaning tower was not replaced");
        }
    }
    assert!(replaced_count >= 2, "expected at least fallen + leaning replaced, got {replaced_count}");
    assert!(world.towers.iter().enumerate().any(|(i, t)| t.block == world.damage.fallen.block && world.damage.tower_is_replaced(i)));
    assert!(world.towers.iter().enumerate().any(|(i, t)| t.pos == world.damage.leaning.pos && world.damage.tower_is_replaced(i)));
    for &i in world.towers_by_block.get(&world.damage.burnt_block).expect("burnt block has towers") {
        assert!(!world.damage.tower_is_replaced(i), "burnt tower should remain standing");
    }
}

#[test]
fn fallen_section_spans_across_street_into_opposite_block() {
    let (_, dcfg, world) = setup_world();
    let f = &world.damage.fallen;
    let street = world.layout.street_at(f.pos).expect("fallen centre sits on a street");
    assert!(!street.avenue, "fallen street must be a plain street");

    let across = x_axis(f.yaw);
    let s_dir = (world.layout.site.to_world(street.b) - world.layout.site.to_world(street.a)).normalize();
    assert!(across.dot(s_dir).abs() < 1e-3, "fallen section must lie across (perpendicular to) the street");

    let half_len = FALLEN_MODEL_LENGTH_M.clamp(dcfg.fallen_length_m[0], dcfg.fallen_length_m[1]) * 0.5;
    assert!(half_len * 2.0 > street.width && dcfg.fallen_width_m >= street.width);
    let end_a = world.layout.block_at_point(f.pos - across * half_len).expect("base end in block");
    let end_b = world.layout.block_at_point(f.pos + across * half_len).expect("top end in opposite block");
    assert_eq!((end_a.ix, end_a.iz), f.block);
    assert_ne!((end_b.ix, end_b.iz), f.block);
    assert!(end_b.reserved.is_none());
}

#[test]
fn leaning_direction_points_at_neighbour_tower() {
    let (_, dcfg, world) = setup_world();
    let l = &world.damage.leaning;
    let block = world.layout.block_at(l.block.0, l.block.1).expect("leaning block");
    assert_eq!(block.district, dcfg.leaning_district);
    let tower = world.towers.iter().find(|t| t.pos == l.pos).expect("leaning matches a tower");
    assert!(tower.size >= dcfg.leaning_min_size);

    let lean_dir = x_axis(l.yaw);
    let cos_30 = 30.0_f32.to_radians().cos();
    let hits_neighbour = NEIGHBOURS.iter().any(|&(dx, dz)| {
        world.towers_by_block.get(&(l.block.0 + dx, l.block.1 + dz)).is_some_and(|list| {
            list.iter().any(|&i| (world.towers[i].pos - l.pos).normalize().dot(lean_dir) >= cos_30)
        })
    });
    assert!(hits_neighbour, "leaning yaw does not point within 30 deg of a neighbour tower");
}

#[test]
fn burnt_block_towers_overlays_ash_and_cars() {
    let (_, dcfg, world) = setup_world();
    let bb = world.damage.burnt_block;
    let block = world.layout.block_at(bb.0, bb.1).expect("burnt block exists");
    assert_eq!(block.district, dcfg.burnt_district);
    assert!(world.damage.tower_is_burnt(bb));
    assert!(!world.damage.tower_is_burnt(world.damage.fallen.block));

    let burnt_towers = world.towers_by_block.get(&bb).expect("burnt towers");
    assert!(burnt_towers.len() >= dcfg.burnt_min_towers);

    let props = all_props(&world, &dcfg, &|_, _| 10.0);
    let overlays: Vec<_> = props.iter().filter(|p| p.model == "burnt_floor_overlay").collect();
    let expected: usize = burnt_towers.iter().map(|&ti| soot_sheets(&world.towers[ti]).len()).sum();
    assert_eq!(overlays.len(), expected);
    for &ti in burnt_towers {
        let t = &world.towers[ti];
        // Every tower gets sheets on all four faces, reaching its upper floors.
        assert!(overlays.iter().filter(|p| p.position.distance(Vec3::new(t.pos.x, 10.0, t.pos.y)) < t.height).count() >= 4);
        assert!(overlays.iter().any(|p| (Vec2::new(p.position.x, p.position.z) - t.pos).length() < t.size as f32 && p.position.y > 10.0 + t.height * 0.5));
    }

    let ashes: Vec<_> = props.iter().filter(|p| p.model == "ash_patch").collect();
    assert_eq!(ashes.len(), burnt_towers.len() * dcfg.ash_patches_per_tower);
    for a in ashes {
        let xz = Vec2::new(a.position.x, a.position.z);
        assert!(world.layout.street_at(xz).is_none(), "ash_patch on street");
        assert!(!world.in_tower_footprint(xz), "ash_patch inside tower footprint");
    }

    let cars: Vec<_> = props.iter().filter(|p| p.model == "car_burnt_pile").collect();
    assert!((dcfg.burnt_car_count[0]..=dcfg.burnt_car_count[1]).contains(&cars.len()));
    for c in cars {
        let xz = Vec2::new(c.position.x, c.position.z);
        let s = world.layout.street_at(xz).expect("car_burnt_pile on street");
        assert!(!s.avenue);
        let local = world.layout.site.to_local(xz);
        assert!(s.closest_point(local).distance(local) >= CAR_MIN_CENTER_DIST_M - 1e-3);
    }
}

#[test]
fn in_tower_footprint_skips_replaced_towers() {
    let (_, _, world) = setup_world();
    let fallen_idx = world.damage.replaced_towers[0];
    let fallen_pos = world.towers[fallen_idx].pos;
    assert!(!world.in_tower_footprint(fallen_pos), "fallen tower footprint must be ignored");
    assert!(!world.in_tower_footprint(world.damage.leaning.pos), "leaning tower footprint must be ignored");
    let standing = world
        .towers
        .iter()
        .enumerate()
        .find(|(i, _)| !world.damage.tower_is_replaced(*i))
        .expect("standing tower")
        .1;
    assert!(world.in_tower_footprint(standing.pos), "standing tower footprint must still block");
}
