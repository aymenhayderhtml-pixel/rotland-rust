//! Checks of the mall's inside-world entry and its game helpers (V10 W6 W4D).

use glam::Vec3;
use world::inside_world::InsideLayout;
use world::mall::{self as world_mall, MallConfig, MallSite};

use super::*;

fn cfg() -> MallConfig {
    MallConfig::load().expect("data/mall.json loads")
}

fn site() -> MallSite {
    MallSite {
        origin: Vec3::new(120.0, 7.5, -60.0),
        yaw: 1.1,
        biome: world::BiomeId::Plains,
    }
}

#[test]
fn the_mall_is_entry_five_of_the_inside_worlds() {
    let c = cfg();
    let def = crate::inside_world::mall_entry().expect("the mall entry");
    assert_eq!(def.id, crate::inside_world::MALL_INSIDE_ID);
    assert_eq!(
        def.portal, c.portal,
        "inside_worlds.json and mall.json agree on the portal"
    );
    let layout = MallLayout::new(&c);
    for name in &def.outside_parts {
        assert!(
            layout.part_index(name).is_some(),
            "outside part '{name}' is in the layout"
        );
    }
    assert_eq!(def.layout, "mall");
}

#[test]
fn the_portal_is_the_site_origin_plus_the_street_door() {
    let c = cfg();
    let s = site();
    let inside = crate::inside_world::mall_inside(&c, s).expect("the mall inside world");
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
    assert!(front.abs_diff_eq(expected, 1e-3), "{front:?} vs {expected:?}");
}

#[test]
fn the_inside_spot_is_inside_the_mall() {
    let c = cfg();
    let s = site();
    let pose = super::spot::pose(MallSpot::Inside, &c, &s).expect("a pose");
    let at = Vec3::new(pose.xz.x, s.origin.y, pose.xz.y);
    let part = world_mall::part_at(&c, s.to_local(at)).expect("the spot is in a room");
    assert_eq!(c.rooms[part].id, c.spot_room);
}

#[test]
fn the_zombie_runtime_has_points() {
    let c = cfg();
    let rt = zombies::MallZombieRuntime::new(&c, 9);
    assert!(!rt.points().is_empty());
    let saved = rt.to_save();
    assert!(saved.get("dead").is_some());
}
