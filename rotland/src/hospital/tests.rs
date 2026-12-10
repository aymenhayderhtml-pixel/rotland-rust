//! Checks of the hospital's inside-world entry and its game helpers (V10 W4A).

use glam::{Vec2, Vec3};
use world::hospital::{self as world_hospital, HospitalConfig, HospitalSite};
use world::inside_world::InsideLayout;

use super::*;

fn cfg() -> HospitalConfig {
    HospitalConfig::load().expect("data/hospital.json loads")
}

fn site() -> HospitalSite {
    HospitalSite {
        origin: Vec3::new(120.0, 7.5, -60.0),
        yaw: 1.1,
        biome: world::BiomeId::Plains,
    }
}

#[test]
fn the_hospital_is_entry_two_of_the_inside_worlds() {
    let c = cfg();
    let def = crate::inside_world::hospital_entry().expect("the hospital entry");
    assert_eq!(def.id, crate::inside_world::HOSPITAL_INSIDE_ID);
    assert_eq!(
        def.portal, c.portal,
        "inside_worlds.json and hospital.json agree on the portal"
    );
    let layout = HospitalLayout::new(&c);
    for name in &def.outside_parts {
        assert!(
            layout.part_index(name).is_some(),
            "outside part '{name}' is in the layout"
        );
    }
    assert_eq!(def.layout, "hospital");
}

#[test]
fn the_portal_is_the_site_origin_plus_the_inner_door() {
    let c = cfg();
    let s = site();
    let inside = crate::inside_world::hospital_inside(&c, s).expect("the hospital inside world");
    let portal = s.to_world(Vec3::from_array(c.portal));
    assert!(inside.portal.abs_diff_eq(portal, 1e-4));
}

#[test]
fn props_turn_with_the_site() {
    let s = site();
    // A prop facing local -Z must face the site's turned -Z in the world.
    let local = Vec3::new(10.0, 0.0, 0.0);
    let yaw = super::props::world_yaw(&s, local, 0.0);
    let front = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
    let expected = (s.to_world(local + Vec3::NEG_Z) - s.to_world(local)).normalize();
    assert!(
        front.abs_diff_eq(expected, 1e-3),
        "{front:?} vs {expected:?}"
    );
}

#[test]
fn the_inside_spot_is_inside_the_hospital() {
    let c = cfg();
    let s = site();
    let pose = super::spot::pose(HospitalSpot::Inside, &c, &s).expect("a pose");
    let at = Vec3::new(pose.xz.x, s.origin.y, pose.xz.y);
    let part = world_hospital::part_at(&c, s.to_local(at)).expect("the spot is in a room");
    assert_eq!(c.rooms[part].id, c.spot_room);
}

#[test]
fn the_zombie_runtime_has_points() {
    let c = cfg();
    let rt = zombies::HospitalZombieRuntime::new(&c, 9);
    assert!(!rt.points().is_empty());
    let saved = rt.to_save();
    assert!(saved.get("dead").is_some());
}

#[test]
fn no_hospital_zombie_point_is_near_the_start_spot() {
    let c = cfg();
    let rt = zombies::HospitalZombieRuntime::new(&c, 7);
    assert!(!rt.points().is_empty(), "the hospital keeps some zombie points");
    let starts = zombies::hospital_starts(&c);
    for p in rt.points() {
        for s in &starts {
            let d = Vec2::new(p.local.x - s.x, p.local.z - s.y).length();
            assert!(d >= c.zombies.min_start_dist_m, "{} is {d} m from a start spot", p.id);
        }
    }
}
