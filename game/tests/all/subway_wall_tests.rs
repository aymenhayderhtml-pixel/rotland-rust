//! R48: every wall you can see in a subway station is solid, exactly where you see it.

use game::camera_rig::CameraRig;
use glam::{Quat, Vec3};
use physics::PhysicsWorld;
use world::metro::subway::SubwayStation;
use world::metro::subway_walk::{pillar_colliders, station_colliders_open};
use world::metro::subway_loot::station_loot;
use world::metro::subway_wall_solids::{SEGMENT_HEIGHT_M, WallFace, wall_colliders, wall_faces};
use world::metro::subway_zombies::station_zombie_groups;
use world::metro::tunnel::subway_tunnels;
use world::metro::tunnel_path::open_ends_for;
use world::metro::tunnel_walk::tunnel_colliders;

use crate::subway_walk_support::stations;

/// How far out in the room the check rays start (m).
const START_M: f32 = 0.6;

/// The same solid parts the game adds: stations, pillars, wall panels, tunnels.
fn solid_world(all: &[SubwayStation]) -> PhysicsWorld {
    let mut world = PhysicsWorld::new();
    let tunnels = subway_tunnels(all);
    let sets = all
        .iter()
        .flat_map(|st| {
            let open = open_ends_for(st, all);
            station_colliders_open(st, open).into_iter().chain(wall_colliders(st, open))
        })
        .chain(all.iter().flat_map(pillar_colliders))
        .chain(tunnels.iter().flat_map(tunnel_colliders));
    for set in sets {
        world.add_static_deferred(&[set], Vec3::ZERO, 0.0, 1.0);
    }
    world.update_broad_phase();
    world
}

fn inward(w: &WallFace) -> Vec3 {
    Vec3::new(w.inward.x, 0.0, w.inward.y)
}

#[test]
fn every_visible_wall_panel_is_solid_at_its_tiles() {
    let all = stations();
    let world = solid_world(&all);
    let (mut total, mut deep, mut none) = (0, 0, 0);
    for st in &all {
        for w in wall_faces(st, open_ends_for(st, &all)) {
            total += 1;
            let from = w.face + Vec3::Y * 1.5 + inward(&w) * START_M;
            match world.raycast(from, -inward(&w), START_M + 2.0) {
                None => none += 1,
                Some(hit) if hit.distance > START_M + 0.01 => deep += 1,
                Some(_) => {}
            }
        }
    }
    assert!(total > 100, "only {total} wall panels found");
    assert_eq!((deep, none), (0, 0), "of {total} panels: {deep} solid too deep, {none} not solid at all");
}

#[test]
fn camera_with_the_back_to_any_hall_wall_stays_in_front_of_the_tiles() {
    let all = stations();
    let world = solid_world(&all);
    for st in &all {
        for w in wall_faces(st, open_ends_for(st, &all)) {
            let feet = w.face + inward(&w) * START_M;
            let mut rig = CameraRig::new();
            rig.is_first_person = false;
            rig.pitch = -0.25;
            // Godot convention: forward = (-sin yaw, -cos yaw), here straight into the room.
            rig.yaw = (-w.inward.x).atan2(-w.inward.y);
            let cam = rig.camera(&feet, &world);
            let in_front = (cam.position - w.face).dot(inward(&w));
            assert!(in_front >= 0.09, "camera {in_front} m in front of the tiles at {:?}", w.face);
        }
    }
}

#[test]
fn no_zombie_or_crate_is_inside_a_solid_wall_panel() {
    let all = stations();
    for st in &all {
        let faces = wall_faces(st, open_ends_for(st, &all));
        let mut stuck = Vec::new();
        let zombies = station_zombie_groups(st).into_iter().flat_map(|g| {
            let turn = Quat::from_rotation_y(g.yaw);
            g.spawn_offsets.iter().map(|o| ("zombie", g.position + turn * *o)).collect::<Vec<_>>()
        });
        let crates = station_loot(st).into_iter().map(|l| ("crate", l.position));
        for (what, p) in zombies.chain(crates) {
            for w in &faces {
                let d = p - w.face;
                let along = (d.x * -w.inward.y + d.z * w.inward.x).abs();
                let front = d.dot(inward(w));
                let inside = along <= 1.0 && front < 0.0 && front > -w.depth_m && (-0.5..SEGMENT_HEIGHT_M).contains(&d.y);
                if inside {
                    stuck.push(format!("{what} {p:?} is {front:.2} m into the wall at {:?}", w.face));
                }
            }
        }
        assert!(stuck.is_empty(), "{}:\n{}", st.id, stuck.join("\n"));
    }
}
