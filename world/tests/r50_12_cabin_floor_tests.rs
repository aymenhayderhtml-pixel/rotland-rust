//! R50-12: the island cabin's crates stand on free floor at the floor's height, and the floor
//! is never below the ground at a corner.

use glam::Vec2;
use paths::repo_path;
use world::lake::island_content::{island_content, IslandContent};
use world::lake::island_loot::island_cabin_loot;
use world::lake::island_spots::{cabin_placement, local_to_world};
use world::lake::Island;
use world::{LakeLayout, LootSpot, WorldGenerator};

const SEED: i32 = 42;
/// Half size of the crate_loot model in the cabin frame (0.8 x 0.6 m, tools/blender/props/crate_loot.py).
const CRATE_HALF: Vec2 = Vec2::new(0.4, 0.3);
/// Inside the walls (tools/blender/buildings/cabin.py: walls at 3.0 and 2.5, 0.15 thick).
const INNER_X: f32 = 2.85;
const INNER_Z: f32 = 2.35;
/// Cabin frame rectangles `(lo, hi)` from tools/blender/buildings/cabin.py (x across, z forward = -Blender y).
const FURNITURE: [(&str, Vec2, Vec2); 4] = [
    ("table", Vec2::new(1.0, -0.4), Vec2::new(2.0, 0.4)), // solid (1.0,-0.4)-(2.0,0.4)
    ("bed", Vec2::new(-2.8, 0.2), Vec2::new(-1.6, 2.2)),  // frame and mattress (-2.8..-1.6, -2.2..-0.2)
    ("shelf", Vec2::new(-1.0, 1.98), Vec2::new(0.4, 2.35)), // shelf and its front boards
    ("wall crate", Vec2::new(2.25, 1.65), Vec2::new(2.75, 2.15)), // k.crate(2.5,-1.9,0.5)
];
/// The walk from the door (negative z) into the room: no crate may stand here.
const DOOR_PATH: (Vec2, Vec2) = (Vec2::new(-0.6, -2.35), Vec2::new(0.6, -0.9));

fn world() -> WorldGenerator {
    WorldGenerator::from_data_dir(SEED, repo_path("data")).expect("world from data")
}

fn island_of(lake: &LakeLayout) -> Island {
    lake.island.clone().expect("the lake has an island")
}

/// Strictly overlapping rectangles.
fn overlaps(a: (Vec2, Vec2), b: (Vec2, Vec2)) -> bool {
    a.0.x < b.1.x && b.0.x < a.1.x && a.0.y < b.1.y && b.0.y < a.1.y
}

fn inside(p: Vec2, (lo, hi): (Vec2, Vec2)) -> bool {
    p.x >= lo.x && p.x <= hi.x && p.y >= lo.y && p.y <= hi.y
}

fn crate_rect(c: Vec2) -> (Vec2, Vec2) {
    (c - CRATE_HALF, c + CRATE_HALF)
}

/// Cabin-frame position of each container: the content list in cabin coordinates.
fn cabin_frame_crates(content: &IslandContent) -> Vec<Vec2> {
    content.cabin_crates.iter().map(|c| Vec2::from(*c)).collect()
}

/// The cabin's containers, with their cabin-frame positions.
fn cabin_spots(wgen: &WorldGenerator, lake: &LakeLayout, content: &IslandContent) -> (Vec<LootSpot>, Vec2, f32) {
    let island = island_of(lake);
    let (at, yaw) = cabin_placement(lake, &island);
    (island_cabin_loot(wgen, lake, content), at, yaw)
}

#[test]
fn r50_12_cabin_crates_do_not_stand_in_furniture_or_walls() {
    let content = island_content();
    for c in cabin_frame_crates(content) {
        let footprint = crate_rect(c);
        assert!(
            footprint.0.x >= -INNER_X && footprint.1.x <= INNER_X && footprint.0.y >= -INNER_Z && footprint.1.y <= INNER_Z,
            "crate at {c:?} is inside the walls"
        );
        for (name, lo, hi) in FURNITURE {
            assert!(!overlaps(footprint, (lo, hi)), "crate at {c:?} overlaps the {name}");
        }
        assert!(!overlaps(footprint, DOOR_PATH), "crate at {c:?} blocks the door path");
    }
}

#[test]
fn r50_12_cabin_crates_are_apart_and_each_can_be_searched_from_free_floor() {
    let content = island_content();
    let crates = cabin_frame_crates(content);
    for (i, a) in crates.iter().enumerate() {
        for b in &crates[i + 1..] {
            assert!(!overlaps(crate_rect(*a), crate_rect(*b)), "crates {a:?} and {b:?} overlap");
        }
    }
    // A player must be able to stand 1 m away on a free floor cell (not furniture, crate or the door path).
    for c in &crates {
        let free = (0..8).any(|k| {
            let a = k as f32 * std::f32::consts::TAU / 8.0;
            let p = *c + Vec2::new(a.cos(), a.sin()) * 1.0;
            p.x.abs() <= INNER_X - 0.3
                && p.y.abs() <= INNER_Z - 0.3
                && !FURNITURE.iter().any(|(_, lo, hi)| inside(p, (*lo, *hi)))
                && !crates.iter().any(|o| inside(p, crate_rect(*o)))
                && !inside(p, DOOR_PATH)
        });
        assert!(free, "a free floor cell is 1 m from the crate at {c:?}");
    }
}

#[test]
fn r50_12_cabin_crates_stand_on_the_floor_top_not_under_it() {
    let wgen = world();
    let lake = wgen.lake().expect("lake").clone();
    let content = island_content();
    let (spots, at, yaw) = cabin_spots(&wgen, &lake, content);
    let floor_y = wgen.height(at.x, at.y) + content.cabin_floor_m;
    assert_eq!(spots.len(), content.cabin_crates.len());
    for (spot, c) in spots.iter().zip(&content.cabin_crates) {
        assert!(
            (spot.position.y - floor_y).abs() < 1e-4,
            "crate {} at y {} stands on the floor top {floor_y}",
            spot.crate_id,
            spot.position.y
        );
        let p = local_to_world(at, yaw, Vec2::from(*c));
        assert!((spot.position.x - p.x).abs() < 1e-3 && (spot.position.z - p.y).abs() < 1e-3);
    }
}

#[test]
fn r50_12_cabin_floor_is_never_below_the_ground_at_a_corner() {
    let wgen = world();
    let lake = wgen.lake().expect("lake").clone();
    let content = island_content();
    let island = island_of(&lake);
    let (at, yaw) = cabin_placement(&lake, &island);
    let floor_y = wgen.height(at.x, at.y) + content.cabin_floor_m;
    // The floor slab spans the walls' outer corners (tools/blender/buildings/cabin.py: x +-3.0, z +-2.5).
    for (x, z) in [(-3.0, -2.5), (3.0, -2.5), (-3.0, 2.5), (3.0, 2.5), (0.0, 0.0)] {
        let p = local_to_world(at, yaw, Vec2::new(x, z));
        let ground = wgen.height(p.x, p.y);
        assert!(
            ground <= floor_y,
            "ground {ground} at local ({x}, {z}) is above the floor top {floor_y}"
        );
    }
}
