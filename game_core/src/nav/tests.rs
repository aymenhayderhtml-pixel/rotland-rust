//! Pure unit tests for navmesh generation, door gaps, blocked doors, bridges, water,
//! steep slopes, smoothing, repathing, time-slicing, multi-tile stitching, and determinism.

use super::*;
use glam::Vec3;

fn flat_floor(min: [f32; 2], max: [f32; 2], y: f32) -> NavInputMesh {
    let mut mesh = NavInputMesh::default();
    mesh.push_terrain_grid(min, max, 1.0, &|_, _| y, &|_, _| false, None);
    mesh
}

fn push_solid_box(mesh: &mut NavInputMesh, center: Vec3, half: Vec3) {
    if half.x <= 0.0 || half.y <= 0.0 || half.z <= 0.0 {
        return;
    }
    let min = center - half;
    let max = center + half;
    let verts = [
        [min.x, min.y, min.z],
        [max.x, min.y, min.z],
        [max.x, min.y, max.z],
        [min.x, min.y, max.z],
        [min.x, max.y, min.z],
        [max.x, max.y, min.z],
        [max.x, max.y, max.z],
        [min.x, max.y, max.z],
    ];
    const FACES: [[u32; 3]; 12] = [
        [4, 7, 6], [4, 6, 5], [0, 1, 2], [0, 2, 3],
        [0, 4, 5], [0, 5, 1], [1, 5, 6], [1, 6, 2],
        [2, 6, 7], [2, 7, 3], [3, 7, 4], [3, 4, 0],
    ];
    mesh.push_mesh(&verts, &FACES, false);
}

fn push_walkable_box(mesh: &mut NavInputMesh, center: Vec3, half: Vec3) {
    let min = center - half;
    let max = center + half;
    let verts = [
        [min.x, min.y, min.z],
        [max.x, min.y, min.z],
        [max.x, min.y, max.z],
        [min.x, min.y, max.z],
        [min.x, max.y, min.z],
        [max.x, max.y, min.z],
        [max.x, max.y, max.z],
        [min.x, max.y, max.z],
    ];
    const FACES: [[u32; 3]; 12] = [
        [4, 7, 6], [4, 6, 5], [0, 1, 2], [0, 2, 3],
        [0, 4, 5], [0, 5, 1], [1, 5, 6], [1, 6, 2],
        [2, 6, 7], [2, 7, 3], [3, 7, 4], [3, 4, 0],
    ];
    mesh.push_mesh(&verts, &FACES, true);
}

fn push_house_with_door(mesh: &mut NavInputMesh, center_z: f32, boarded: bool) {
    // South wall along center_z with a 1.2 m centered doorway around x = 12.0 (`x: 11.4..12.6`).
    push_solid_box(mesh, Vec3::new(8.5, 1.5, center_z), Vec3::new(2.9, 1.5, 0.25));
    push_solid_box(mesh, Vec3::new(15.5, 1.5, center_z), Vec3::new(2.9, 1.5, 0.25));
    // Door lintel above `walkable_height_m = 1.60` (`y: 2.15..3.0`).
    push_solid_box(mesh, Vec3::new(12.0, 2.575, center_z), Vec3::new(0.6, 0.425, 0.25));
    // Side & back walls enclosing `[6.0..18.0] x [center_z..center_z+6.0]`.
    push_solid_box(mesh, Vec3::new(5.85, 1.5, center_z + 3.0), Vec3::new(0.25, 1.5, 3.0));
    push_solid_box(mesh, Vec3::new(18.15, 1.5, center_z + 3.0), Vec3::new(0.25, 1.5, 3.0));
    push_solid_box(mesh, Vec3::new(12.0, 1.5, center_z + 6.0), Vec3::new(6.2, 1.5, 0.25));

    if boarded {
        push_solid_box(mesh, Vec3::new(12.0, 1.075, center_z), Vec3::new(0.6, 1.075, 0.2));
    }
}

fn build_single_tile_sys(cfg: NavConfig, mesh: NavInputMesh) -> NavSystem {
    let mut sys = NavSystem::new(cfg.clone());
    let built = build_tile_navmesh((0, 0), &cfg, &mesh);
    sys.apply_built_tiles(vec![BuiltNavTile {
        coord: (0, 0),
        revision: 0,
        mesh: built,
    }]);
    sys
}

#[test]
fn path_avoids_solid_wall_obstacle() {
    let cfg = NavConfig::default();
    let mut mesh = flat_floor([-2.0, -2.0], [26.0, 26.0], 0.0);
    // Wall right across x = 6..18 at z = 12 (no door gap).
    push_solid_box(&mut mesh, Vec3::new(12.0, 1.5, 12.0), Vec3::new(6.0, 1.5, 0.4));
    let sys = build_single_tile_sys(cfg, mesh);

    let start = Vec3::new(12.0, 0.0, 7.0);
    let goal = Vec3::new(12.0, 0.0, 17.0);
    let path = sys.find_path(start, goal).expect("detour path around wall");
    assert!(path.len() >= 3, "detour should bend around wall: {path:?}");
    // Path must go around x < 6 or x > 18 rather than straight through z = 12 at x = 12.
    assert!(
        path.iter().any(|p| (p.x - 12.0).abs() > 4.5),
        "path should detour outside wall ends: {path:?}"
    );
}

#[test]
fn path_goes_through_open_doorway_and_blocks_when_boarded() {
    let cfg = NavConfig::default();
    let mut open_mesh = flat_floor([-2.0, -2.0], [26.0, 26.0], 0.0);
    push_house_with_door(&mut open_mesh, 10.0, false);
    let open_sys = build_single_tile_sys(cfg.clone(), open_mesh);

    let outside = Vec3::new(8.5, 0.0, 7.0);
    let inside = Vec3::new(15.0, 0.0, 13.5);
    let path = open_sys
        .find_path(outside, inside)
        .expect("path must enter house through open/unboarded doorway");
    assert!(
        path.iter().any(|p| (p.x - 12.0).abs() < 1.2 && (p.z - 10.0).abs() < 1.5),
        "path should pass through doorway x~12 z~10: {path:?}"
    );

    // Now board the door -> path from outside to inside must fail.
    let mut boarded_mesh = flat_floor([-2.0, -2.0], [26.0, 26.0], 0.0);
    push_house_with_door(&mut boarded_mesh, 10.0, true);
    let boarded_sys = build_single_tile_sys(cfg, boarded_mesh);
    assert!(
        boarded_sys.find_path(outside, inside).is_none(),
        "boarded door on sealed room must block entry"
    );
}

#[test]
fn path_crosses_bridge_over_water_and_avoids_open_water() {
    let cfg = NavConfig::default();
    let mut mesh = NavInputMesh::default();
    // River strip running along X from z = 10..14 (`water_fn` = true inside strip).
    mesh.push_terrain_grid(
        [-2.0, -2.0],
        [26.0, 26.0],
        0.5,
        &|_, z| if (10.0..=14.0).contains(&z) { -1.0 } else { 0.0 },
        &|_, z| (9.8..=14.2).contains(&z),
        None,
    );
    // Bridge deck centered at x = 18.0 spanning z = 9.0..15.0, slightly above water at y = 0.2.
    push_walkable_box(&mut mesh, Vec3::new(18.0, 0.1, 12.0), Vec3::new(2.0, 0.1, 3.5));
    let sys = build_single_tile_sys(cfg, mesh);

    // Crossing at x = 6 (where there is no bridge) must route over the bridge at x ~ 18!
    let south = Vec3::new(6.0, 0.0, 6.0);
    let north = Vec3::new(6.0, 0.0, 18.0);
    let path = sys
        .find_path(south, north)
        .expect("agent must cross river via bridge deck");
    assert!(
        path.iter().any(|p| (p.x - 18.0).abs() <= 2.2 && (p.z - 12.0).abs() <= 2.5),
        "path should route across bridge at x~18: {path:?}"
    );
    // Water far from bridge (e.g. x = 6, z = 12) must not be walkable.
    assert!(sys.find_path(south, Vec3::new(6.0, -1.0, 12.0)).is_none());
}

#[test]
fn steep_slope_is_unwalkable() {
    let cfg = NavConfig::default();
    let mut mesh = NavInputMesh::default();
    // 65-degree cliff at z = 10..14 rising by 8 m over 4 m.
    mesh.push_terrain_grid(
        [-2.0, -2.0],
        [26.0, 26.0],
        0.5,
        &|_, z| {
            if z < 10.0 {
                0.0
            } else if z > 14.0 {
                8.0
            } else {
                (z - 10.0) * 2.0
            }
        },
        &|_, _| false,
        None,
    );
    let sys = build_single_tile_sys(cfg, mesh);
    assert!(
        sys.find_path(Vec3::new(12.0, 0.0, 5.0), Vec3::new(12.0, 8.0, 19.0))
            .is_none(),
        "63-deg cliff exceeds 45-deg walkable_slope_deg and must disconnect lower/upper plateaus"
    );
}

#[test]
fn follower_smooths_repaths_and_handles_dynamic_door() {
    let mut sys = NavSystem::new(NavConfig::default());
    let mut mesh_closed = flat_floor([-2.0, -2.0], [26.0, 26.0], 0.0);
    push_house_with_door(&mut mesh_closed, 10.0, true);
    let cfg = sys.config().clone();
    let built_closed = build_tile_navmesh((0, 0), &cfg, &mesh_closed);
    sys.apply_built_tiles(vec![BuiltNavTile {
        coord: (0, 0),
        revision: 0,
        mesh: built_closed,
    }]);

    let mut follower = NavPathFollower::default();
    let pos = Vec3::new(8.5, 0.0, 7.0);
    let goal = Vec3::new(15.0, 0.0, 13.5);
    let out1 = follower.steer_towards(pos, goal, 0.1, true, Some(&sys));
    assert!(!out1.using_nav_path, "boarded door leaves no nav path");

    // Break planks -> mark tile dirty -> rebuild via time slice -> follower automatically re-paths!
    sys.mark_tile_dirty((0, 0));
    let built_count = sys.step_sync_budget(pos, 1, 50.0, |_, _| {
        let mut m = flat_floor([-2.0, -2.0], [26.0, 26.0], 0.0);
        push_house_with_door(&mut m, 10.0, false);
        m
    });
    assert_eq!(built_count, 1);

    let out2 = follower.steer_towards(pos, goal, 0.1, true, Some(&sys));
    assert!(out2.using_nav_path, "after breach, follower must re-path through doorway");

    let raw = vec![
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(5.0, 0.0, 0.0),
        Vec3::new(10.0, 0.0, 0.0),
        Vec3::new(10.0, 0.0, 10.0),
    ];
    let smoothed = smooth_collinear_waypoints(&raw);
    assert_eq!(smoothed.len(), 3);
}

#[test]
fn time_slice_budget_limits_builds_per_frame_and_stitches_tiles() {
    let mut cfg = NavConfig {
        active_radius_m: 36.0,
        ..NavConfig::default()
    };
    cfg.max_sync_tile_builds_per_frame = 1;
    let mut sys = NavSystem::new(cfg);
    sys.update_focus(Vec3::new(24.0, 0.0, 12.0));
    let total_dirty = sys.dirty_count();
    assert!(total_dirty >= 4);

    let built = sys.step_sync_budget(Vec3::new(24.0, 0.0, 12.0), 1, 50.0, |coord, c| {
        let ([min_x, min_z], [max_x, max_z]) = tile_bounds(coord, c);
        let pad = c.border_margin_m();
        flat_floor([min_x - pad, min_z - pad], [max_x + pad, max_z + pad], 0.0)
    });
    assert_eq!(built, 1);
    assert_eq!(sys.dirty_count(), total_dirty - 1);

    // Build all remaining tiles and verify seamless path across tiles `(0, 0) -> (1, 0)`.
    while sys.dirty_count() > 0 {
        sys.step_sync_budget(Vec3::new(24.0, 0.0, 12.0), 4, 200.0, |coord, c| {
            let ([min_x, min_z], [max_x, max_z]) = tile_bounds(coord, c);
            let pad = c.border_margin_m();
            flat_floor([min_x - pad, min_z - pad], [max_x + pad, max_z + pad], 0.0)
        });
    }
    let path_across_seam = sys
        .find_path(Vec3::new(12.0, 0.0, 12.0), Vec3::new(36.0, 0.0, 12.0))
        .expect("adjacent tiles must stitch across border seam");
    assert!(path_across_seam.len() >= 2);
}

#[test]
fn build_and_path_are_deterministic() {
    let cfg = NavConfig::default();
    let run_once = || {
        let mut mesh = flat_floor([-2.0, -2.0], [26.0, 26.0], 0.0);
        push_house_with_door(&mut mesh, 10.0, false);
        let sys = build_single_tile_sys(cfg.clone(), mesh);
        sys.find_path(Vec3::new(8.5, 0.0, 7.0), Vec3::new(15.0, 0.0, 13.5))
            .unwrap()
    };
    assert_eq!(run_once(), run_once());
}

/// A tile with no walkable geometry is a valid result: it must be built once and never again
/// while nothing in the world changes (it used to be re-requested every frame forever).
#[test]
fn empty_tiles_are_built_once_not_every_frame() {
    let cfg = NavConfig {
        active_radius_m: 36.0,
        ..NavConfig::default()
    };
    let mut sys = NavSystem::new(cfg);
    let focus = Vec3::new(24.0, 0.0, 12.0);
    sys.update_focus(focus);
    assert!(sys.dirty_count() > 0);

    let mut gathers = 0;
    while sys.dirty_count() > 0 {
        sys.step_sync_budget(focus, 8, 1000.0, |_, _| {
            gathers += 1;
            NavInputMesh::default()
        });
    }
    let first_round = gathers;
    assert!(first_round > 0);

    for _ in 0..5 {
        sys.update_focus(focus);
        assert_eq!(sys.dirty_count(), 0);
        let built = sys.step_sync_budget(focus, 8, 1000.0, |_, _| {
            gathers += 1;
            NavInputMesh::default()
        });
        assert_eq!(built, 0);
    }
    assert_eq!(gathers, first_round, "no tile may be gathered twice while nothing changes");
}

/// Standing in the same tile: `update_focus` must not request anything, whether tiles were
/// built to a real mesh or to nothing.
#[test]
fn unchanged_focus_requests_nothing() {
    let cfg = NavConfig {
        active_radius_m: 36.0,
        ..NavConfig::default()
    };
    let mut sys = NavSystem::new(cfg);
    let focus = Vec3::new(24.0, 0.0, 12.0);
    sys.update_focus(focus);
    let mut gathers = 0;
    while sys.dirty_count() > 0 {
        sys.step_sync_budget(focus, 8, 1000.0, |coord, c| {
            gathers += 1;
            let ([min_x, min_z], [max_x, max_z]) = tile_bounds(coord, c);
            let pad = c.border_margin_m();
            flat_floor([min_x - pad, min_z - pad], [max_x + pad, max_z + pad], 0.0)
        });
    }
    let first_round = gathers;
    assert!(first_round > 0);
    for _ in 0..5 {
        sys.update_focus(focus);
        let built = sys.step_sync_budget(focus, 8, 1000.0, |coord, c| {
            gathers += 1;
            let ([min_x, min_z], [max_x, max_z]) = tile_bounds(coord, c);
            let pad = c.border_margin_m();
            flat_floor([min_x - pad, min_z - pad], [max_x + pad, max_z + pad], 0.0)
        });
        assert_eq!(built, 0);
    }
    assert_eq!(gathers, first_round);
}

/// Loading the 7 x 7 chunks around the player (49 x 64 m) used to queue 361 tiles although
/// only the ~49 tiles inside the active radius matter.
#[test]
fn loading_chunks_around_player_queues_only_active_radius_tiles() {
    let cfg = NavConfig::default();
    let mut sys = NavSystem::new(cfg.clone());
    let focus = Vec3::new(0.0, 0.0, 0.0);
    sys.update_focus(focus);

    // Upper bound: every tile whose centre is within active radius + one tile.
    let center = world_to_tile(focus, &cfg);
    let reach = (cfg.active_radius_m / cfg.tile_size_m).ceil() as i32 + 1;
    let limit = cfg.active_radius_m + cfg.tile_size_m;
    let mut expected_max = 0;
    for dz in -reach..=reach {
        for dx in -reach..=reach {
            let c = tile_center((center.0 + dx, center.1 + dz), &cfg);
            if (c[0] - focus.x).powi(2) + (c[1] - focus.z).powi(2) <= limit * limit {
                expected_max += 1;
            }
        }
    }

    let chunk = 64.0;
    for cz in -3..=3 {
        for cx in -3..=3 {
            let (min_x, min_z) = (cx as f32 * chunk, cz as f32 * chunk);
            sys.mark_bounds_dirty([min_x, min_z], [min_x + chunk, min_z + chunk]);
        }
    }

    assert!(
        sys.dirty_count() <= expected_max,
        "49 loaded chunks queued {} tiles, more than the {expected_max} near the player",
        sys.dirty_count()
    );
}

/// A tile changed while far away keeps its island (inside the keep radius); when the player
/// walks back it must still be rebuilt, not silently skipped because an island exists.
#[test]
fn far_dirty_tile_is_rebuilt_when_player_walks_near() {
    let cfg = NavConfig {
        active_radius_m: 36.0,
        keep_radius_m: 100.0,
        ..NavConfig::default()
    };
    let mut sys = NavSystem::new(cfg.clone());
    let origin = Vec3::new(0.0, 0.0, 0.0);
    let away = Vec3::new(80.0, 0.0, 0.0);
    let gather = |sys: &mut NavSystem, focus: Vec3, seen: &mut Vec<NavTileCoord>| {
        while sys.dirty_count() > 0 {
            sys.step_sync_budget(focus, 8, 1000.0, |coord, c| {
                seen.push(coord);
                let ([min_x, min_z], [max_x, max_z]) = tile_bounds(coord, c);
                let pad = c.border_margin_m();
                flat_floor([min_x - pad, min_z - pad], [max_x + pad, max_z + pad], 0.0)
            });
        }
    };

    sys.update_focus(origin);
    let mut seen = Vec::new();
    gather(&mut sys, origin, &mut seen);
    assert!(seen.contains(&(0, 0)), "origin tile must start built");

    sys.update_focus(away);
    seen.clear();
    gather(&mut sys, away, &mut seen);

    // Tile (0, 0) is ~69 m away: outside active (36 m), inside keep (100 m), island kept.
    sys.mark_tile_dirty((0, 0));
    assert_eq!(sys.dirty_count(), 0, "a far change must not be built right away");

    sys.update_focus(origin);
    seen.clear();
    gather(&mut sys, origin, &mut seen);
    assert!(
        seen.contains(&(0, 0)),
        "deferred tile must be rebuilt when the player comes back near"
    );
}

/// A newer change while a tile is being built must be rebuilt once the stale result arrives,
/// and the tile must not be sent twice at the same time.
#[test]
fn invalidation_while_building_requeues_after_stale_result() {
    let mut sys = NavSystem::new(NavConfig::default());
    sys.mark_tile_dirty((0, 0));
    let batch = sys.pop_dirty_batch(Vec3::ZERO, 1);
    assert_eq!(batch.len(), 1);
    let (coord, old_rev) = batch[0];

    sys.mark_tile_dirty(coord);
    assert!(
        sys.pop_dirty_batch(Vec3::ZERO, 1).is_empty(),
        "a tile already in flight must not be queued twice"
    );

    sys.apply_built_tiles(vec![BuiltNavTile {
        coord,
        revision: old_rev,
        mesh: None,
    }]);
    assert_eq!(sys.dirty_count(), 1, "the newer change must stay queued");
    let rebuilt = sys.pop_dirty_batch(Vec3::ZERO, 1);
    assert_eq!(rebuilt.len(), 1);
    assert!(rebuilt[0].1 > old_rev);
}
