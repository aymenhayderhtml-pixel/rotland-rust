//! Checks of the mall data and its layout (V10 W6 W4D): the file loads, every shop unit is joined
//! to the entrance, the escalators reach the upper floor, and nothing spawns on the start spot.

use glam::Vec3;

use super::*;

fn cfg() -> MallConfig {
    MallConfig::load().expect("data/mall.json loads")
}

#[test]
fn the_data_file_loads_and_names_its_rooms() {
    let c = cfg();
    assert!(!c.id.is_empty());
    assert!(c.rooms.len() >= 12, "the mall has several rooms");
    assert!(c.room(&c.entrance).is_some());
    assert!(c.room(&c.spot_room).is_some());
}

#[test]
fn every_unit_is_reachable_from_the_entrance() {
    let c = cfg();
    let seen = reachable_from(&c, &c.entrance);
    // The exterior shell is its own part and is never reached by a door, so only the rooms must
    // be reachable.
    for (i, ok) in seen.iter().take(c.rooms.len()).enumerate() {
        assert!(
            *ok,
            "room '{}' cannot be reached from '{}'",
            c.rooms[i].id, c.entrance
        );
    }
    assert!(!shop_units(&c).is_empty(), "the mall has shop units");
}

#[test]
fn the_two_floors_are_joined_by_escalators() {
    let c = cfg();
    assert!(!c.escalators.is_empty(), "the mall has escalators");
    for s in &c.escalators {
        let lo = part_index(&c, &s.lower).expect("lower escalator room");
        let hi = part_index(&c, &s.upper).expect("upper escalator room");
        assert_eq!(
            c.rooms[hi].floor,
            c.rooms[lo].floor + 1,
            "escalators go up one floor"
        );
        assert!(are_joined(&c, lo, hi));
    }
    // A room on the first floor is reachable from the entrance, through the escalator.
    let seen = reachable_from(&c, &c.entrance);
    assert!(
        c.rooms
            .iter()
            .enumerate()
            .any(|(i, r)| r.floor > 0 && seen[i])
    );
}

#[test]
fn the_skylight_is_over_the_top_floor() {
    let c = cfg();
    let r = c.room(&c.skylight.room).expect("skylight room");
    let top = c.rooms.iter().map(|r| r.floor).max().unwrap_or(0);
    assert_eq!(r.floor, top, "the skylight is in the roof");
    assert!(c.skylight.hole > 0.0 && c.skylight.hole < 1.0);
}

#[test]
fn a_point_is_in_the_room_that_holds_it() {
    let c = cfg();
    let r = &c.rooms[0];
    let y = room_floor(&c, r);
    let mid = Vec3::new(
        (r.rect[0] + r.rect[2]) * 0.5,
        y + 1.0,
        (r.rect[1] + r.rect[3]) * 0.5,
    );
    assert_eq!(part_at(&c, mid), Some(0));
    // Above the top floor is nobody's room.
    let above = Vec3::new(mid.x, y + c.floor_height_m + 0.5, mid.z);
    assert_eq!(part_at(&c, above), None);
}

#[test]
fn the_portal_is_the_street_door() {
    let c = cfg();
    let r = c.room(&c.entrance).expect("entrance");
    assert!(
        (c.portal[0] - r.rect[0]).abs() < 1e-3,
        "the portal is on the entrance's street face"
    );
    assert!(
        (c.portal[2] - (r.rect[1] + r.rect[3]) * 0.5).abs() < 1e-3,
        "the portal is in the middle of it"
    );
}

#[test]
fn every_dressed_room_kind_exists() {
    let c = cfg();
    for d in &c.dress {
        assert!(
            c.rooms.iter().any(|r| r.kind == d.kind),
            "dress for unknown kind {}",
            d.kind
        );
    }
    for d in &c.containers {
        assert!(
            c.rooms.iter().any(|r| r.kind == d.kind),
            "containers for unknown kind {}",
            d.kind
        );
    }
}

#[test]
fn props_containers_and_zombies_are_placed() {
    let c = cfg();
    assert!(!dress(&c, 42).is_empty(), "some furniture");
    assert!(!containers(&c, 42).is_empty(), "some loot containers");
    assert!(!spawn_points(&c, 42).is_empty(), "some zombie spawn points");
    assert!(!local_lamps(&c).is_empty(), "some lamps");
    // Every placed thing is inside its room.
    for p in dress(&c, 42)
        .iter()
        .map(|p| (p.part, p.local))
        .chain(containers(&c, 42).iter().map(|p| (p.part, p.local)))
    {
        let b = room_bounds(&c, p.0);
        assert!(
            p.1.cmpge(b.0 - glam::Vec3::splat(0.5)).all()
                && p.1.cmple(b.1 + glam::Vec3::splat(0.5)).all(),
            "{:?} in room {}",
            p.1,
            c.rooms[p.0].id
        );
    }
}

#[test]
fn no_zombie_spawns_on_the_start_spot() {
    let c = cfg();
    let start = start_point(&c);
    for p in spawn_points(&c, 42) {
        let d = Vec3::new(p.local.x, 0.0, p.local.z).distance(Vec3::new(start.x, 0.0, start.z));
        assert!(
            d >= c.zombies.start_clear_m,
            "spawn {} is only {d} m from the start",
            p.id
        );
    }
}

#[test]
fn the_shell_is_never_reached_from_a_room() {
    let c = cfg();
    let hops = hops_from(&c, 0);
    assert_eq!(
        hops[shell_part(&c)],
        usize::MAX,
        "the shell is drawn from outside only"
    );
}

#[test]
fn the_atrium_mesh_has_walls_not_just_slabs() {
    // One box is six quads, each quad two triangles in both windings: 72 indices per box.
    let c = cfg();
    let blocks = build_blocks(&c);
    for (i, blk) in blocks.iter().enumerate() {
        assert!(!blk.indices.is_empty(), "block {i} has triangles");
        assert_eq!(blk.indices.len() % 3, 0, "block {i} is whole triangles");
    }
    let atrium = part_index(&c, "atrium").expect("the atrium room");
    let n = blocks[atrium].indices.len();
    // Floor, ceiling and at least four wall pieces: six boxes.
    assert!(n >= 72 * 6, "the atrium has walls too, got {n} indices");
}
