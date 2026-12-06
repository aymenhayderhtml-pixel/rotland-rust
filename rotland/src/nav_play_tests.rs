//! Integration test verifying a dog navigates through a closed-then-opened town/building door.

use super::*;
use game::{DogConfigData, DogMode, DogUpdateContext, Dogs};

#[test]
fn dog_walks_through_town_door_opening_closed_leaf() {
    let mut physics = PhysicsWorld::new();
    physics.add_ground_chunk(glam::IVec2::ZERO, &vec![0.0; physics::CHUNK_SAMPLES * physics::CHUNK_SAMPLES]);
    let mut bm = BuildModeState::new();
    let pack = pack::ModelPack::load(paths::repo_path("assets/models.pack"))
        .expect("load assets/models.pack");

    // Sealed 6m x 6m house at `[9..15] x [8..14]`: south wall at z = 8 has a centered `wall_door` at x = 12.
    bm.base.parts.push(game::building::PlacedPart {
        id: 1,
        part: "wall_door".to_string(),
        position: Vec3::new(12.0, 0.0, 8.0),
        yaw: 0.0,
        door_open: false,
        boards: 0,
        ..Default::default()
    });
    for (id, pos, yaw) in [
        (2, Vec3::new(10.0, 0.0, 8.0), 0.0),
        (3, Vec3::new(14.0, 0.0, 8.0), 0.0),
        (4, Vec3::new(9.0, 0.0, 9.0), std::f32::consts::FRAC_PI_2),
        (5, Vec3::new(9.0, 0.0, 11.0), std::f32::consts::FRAC_PI_2),
        (6, Vec3::new(9.0, 0.0, 13.0), std::f32::consts::FRAC_PI_2),
        (7, Vec3::new(15.0, 0.0, 9.0), std::f32::consts::FRAC_PI_2),
        (8, Vec3::new(15.0, 0.0, 11.0), std::f32::consts::FRAC_PI_2),
        (9, Vec3::new(15.0, 0.0, 13.0), std::f32::consts::FRAC_PI_2),
        (10, Vec3::new(10.0, 0.0, 14.0), 0.0),
        (11, Vec3::new(12.0, 0.0, 14.0), 0.0),
        (12, Vec3::new(14.0, 0.0, 14.0), 0.0),
    ] {
        bm.base.parts.push(game::building::PlacedPart {
            id,
            part: "wall".to_string(),
            position: pos,
            yaw,
            door_open: false,
            boards: 0,
            ..Default::default()
        });
    }
    build_mode::sync_colliders(&mut bm, &mut physics, &pack);

    let mut nav = NavPlay::new();
    nav.warm_around(Vec3::new(12.0, 0.0, 10.0), 20.0, None, &physics, &bm);

    let mut dogs = Dogs::new(DogConfigData::default());
    // Start outside south-west so a direct line hits the solid wall at x ~ 9.8, z = 8.
    dogs.spawn_dog(Vec3::new(9.5, 0.0, 4.5), 100.0, DogMode::Follow, "Spot", 1, -1.0);
    let target_inside = Vec3::new(14.0, 0.0, 12.0);
    let reach = nav.system.config().door_open_reach_m;

    let mut passed_doorway = false;
    let dt = 1.0 / 30.0;
    for _ in 0..360 {
        let dog_pos = dogs.dog().unwrap().position();
        if open_unboarded_doors_for_positions(reach, &[dog_pos], &mut bm, &mut physics, Some(&pack)) {
            nav.update(
                dog_pos,
                None,
                None,
                &physics,
                &TreeFelling::default(),
                &bm,
                &ParkedCarSolids::new(),
            );
        }
        let ctx = DogUpdateContext::new(target_inside)
            .with_forward(Vec3::Z)
            .with_nav(&nav.system);
        dogs.update(dt, &ctx, &physics);

        let p = dogs.dog().unwrap().position();
        if (p.x - 12.0).abs() < 1.0 && (p.z - 8.0).abs() < 1.0 {
            passed_doorway = true;
        }
        if p.distance(target_inside) < 2.2 {
            break;
        }
    }

    let final_pos = dogs.dog().unwrap().position();
    assert!(
        bm.base.parts[0].door_open,
        "closed unboarded door must be opened when dog reaches it"
    );
    assert!(
        passed_doorway,
        "dog must pass through doorway around x=12, z=8; final_pos={final_pos:?}"
    );
    assert!(
        final_pos.z > 8.5,
        "dog must end inside the building instead of hitting the exterior wall: {final_pos:?}"
    );
}
