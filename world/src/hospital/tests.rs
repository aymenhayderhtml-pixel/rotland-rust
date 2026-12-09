//! Checks of the hospital data and its layout (V10 W4A): the file loads, every room is joined to
//! the entrance, the stairs reach the first floor, and every room kind used by the data exists.

use super::*;

fn cfg() -> HospitalConfig {
    HospitalConfig::load().expect("data/hospital.json loads")
}

#[test]
fn the_data_file_loads_and_names_its_rooms() {
    let c = cfg();
    assert!(!c.id.is_empty());
    assert!(c.rooms.len() >= 10, "the hospital has several rooms");
    assert!(c.room(&c.entrance).is_some());
    assert!(c.room(&c.spot_room).is_some());
}

#[test]
fn the_two_floors_are_joined_by_stairs() {
    let c = cfg();
    assert!(!c.stairs.is_empty(), "the hospital has stairs");
    let seen = reachable_from(&c, &c.entrance);
    let upper: Vec<bool> = c
        .rooms
        .iter()
        .enumerate()
        .filter(|(_, r)| r.floor > 0)
        .map(|(i, _)| seen[i])
        .collect();
    assert!(
        !upper.is_empty() && upper.iter().all(|&ok| ok),
        "every first-floor room is reachable"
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
fn the_shell_is_never_reached_from_a_room() {
    let c = cfg();
    let hops = hops_from(&c, 0);
    assert_eq!(
        hops[shell_part(&c)],
        usize::MAX,
        "the shell is drawn from outside only"
    );
}
