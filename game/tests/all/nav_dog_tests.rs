//! Cross-crate tests for navmesh steering of dogs, squad companions, and camp residents.

use std::collections::HashSet;

use game::camp::{CampNext, CampResident};
use game::guild::companion::{CompanionConfig, CompanionSquad, CompanionWorld};
use game::guild::{GuildRecruit, RecruitRole, RecruitState};
use game::nav::{tile_bounds, NavConfig, NavInputMesh, NavSystem};
use game::{DogConfigData, DogMode, DogUpdateContext, Dogs};
use glam::{IVec2, Vec3};
use physics::{PhysicsWorld, CHUNK_SAMPLES};

fn build_walled_house_physics_and_nav(physics: &mut PhysicsWorld, nav: &mut NavSystem) {
    // Ground heightfield & flat house walls with centered doorway around `(12, 0, 8)` (`x: 11.35..12.65`).
    let box_pts = |hx: f32, hy: f32, hz: f32| -> Vec<Vec<[f32; 3]>> {
        vec![vec![
            [-hx, 0.0, -hz],
            [hx, 0.0, -hz],
            [hx, 0.0, hz],
            [-hx, 0.0, hz],
            [-hx, hy * 2.0, -hz],
            [hx, hy * 2.0, -hz],
            [hx, hy * 2.0, hz],
            [-hx, hy * 2.0, hz],
        ]]
    };

    physics.add_ground_chunk(IVec2::ZERO, &vec![0.0; CHUNK_SAMPLES * CHUNK_SAMPLES]);
    physics.add_static(&box_pts(3.65, 1.5, 0.25), Vec3::new(7.7, 0.0, 8.0), 0.0, 1.0);
    physics.add_static(&box_pts(3.65, 1.5, 0.25), Vec3::new(16.3, 0.0, 8.0), 0.0, 1.0);
    physics.add_static(&box_pts(0.25, 1.5, 4.0), Vec3::new(4.3, 0.0, 12.0), 0.0, 1.0);
    physics.add_static(&box_pts(0.25, 1.5, 4.0), Vec3::new(19.7, 0.0, 12.0), 0.0, 1.0);
    physics.add_static(&box_pts(7.8, 1.5, 0.25), Vec3::new(12.0, 0.0, 16.0), 0.0, 1.0);
    physics.update_broad_phase();

    nav.mark_tile_dirty((0, 0));
    nav.step_sync_budget(Vec3::new(12.0, 0.0, 10.0), 1, 200.0, |coord, c| {
        let ([min_x, min_z], [max_x, max_z]) = tile_bounds(coord, c);
        let pad = c.border_margin_m();
        let mut input = NavInputMesh::default();
        input.push_terrain_grid(
            [min_x - pad, min_z - pad],
            [max_x + pad, max_z + pad],
            1.0,
            &|_, _| 0.0,
            &|_, _| false,
            None,
        );
        for s in physics.collect_static_nav_shapes(
            min_x - pad,
            min_z - pad,
            max_x + pad,
            max_z + pad,
            &HashSet::new(),
        ) {
            input.push_mesh(&s.vertices, &s.triangles, s.walkable_surface);
        }
        input
    });
}

#[test]
fn companion_follows_player_through_doorway_instead_of_wall() {
    let mut physics = PhysicsWorld::new();
    let mut nav = NavSystem::new(NavConfig::default());
    build_walled_house_physics_and_nav(&mut physics, &mut nav);

    let mut squad = CompanionSquad::new(CompanionConfig::default());
    let mut recruit = GuildRecruit::new("r1", "Maya", RecruitRole::Guard, 1, 10, 100, 50);
    recruit.state = RecruitState::FollowingPlayer;
    let camp = Vec3::ZERO;
    squad.set_spawn_position("r1", Vec3::new(7.5, 0.0, 4.5));
    squad.sync(&[recruit], camp);

    let world = CompanionWorld {
        player: Vec3::new(15.0, 0.0, 12.5),
        player_forward: Vec3::Z,
        camp,
        zombies: &[],
    };
    let mut events = Vec::new();
    let mut step = |from: Vec3, delta: Vec3| -> Vec3 {
        let dir = delta.normalize_or_zero();
        if dir.length_squared() > 0.0
            && let Some(hit) = physics.raycast(from + Vec3::Y * 0.5, dir, delta.length() + 0.35)
            && hit.distance <= delta.length() + 0.3
        {
            return from;
        }
        from + delta
    };
    for _ in 0..240 {
        squad.tick_with_nav(&world, &mut step, 1.0 / 30.0, &mut events, Some(&nav), Some(&physics));
    }
    let final_pos = squad.draws().next().unwrap().position;
    assert!(
        final_pos.z > 8.5,
        "companion must pass through doorway to reach player inside: {final_pos:?}"
    );
}

#[test]
fn dog_and_resident_detour_around_wall_via_door() {
    let mut physics = PhysicsWorld::new();
    let mut nav = NavSystem::new(NavConfig::default());
    build_walled_house_physics_and_nav(&mut physics, &mut nav);

    let mut dogs = Dogs::new(DogConfigData::default());
    dogs.spawn_dog(Vec3::new(7.0, 0.0, 4.5), 100.0, DogMode::Follow, "Buddy", 1, -1.0);
    let inside = Vec3::new(15.0, 0.0, 12.5);
    for _ in 0..300 {
        let ctx = DogUpdateContext::new(inside)
            .with_forward(Vec3::Z)
            .with_nav(&nav);
        dogs.update(1.0 / 30.0, &ctx, &physics);
    }
    let dog_pos = dogs.dog().unwrap().position();
    assert!(dog_pos.z > 8.5, "dog must walk through doorway around wall: {dog_pos:?}");

    let mut resident = CampResident::new(0, "c1", "worker", "survivor", Vec3::new(7.5, 0.0, 4.5), 0.0, 2.5, 1.0);
    resident.walk(inside, CampNext::Idle, None);
    for _ in 0..300 {
        resident.update_with_nav(1.0 / 30.0, Some(&nav), Some(&physics));
    }
    assert!(
        resident.position.z > 8.5,
        "camp resident must pass through doorway around wall: {:?}",
        resident.position
    );
}
