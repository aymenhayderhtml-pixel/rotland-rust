//! Unit tests for the deterministic mine zombie spawn selection (MINE-7).
//! Run with the task filter: `cargo test mine_spawn`.

use glam::Vec3;
use world::mine::{part_name, MineConfig};

use crate::mine_spawn::{mine_spawn_points, MineZombieConfig};

// data: mine.json game.outsideParts (node ids and from-to tunnel names seen from outside).
const OUTSIDE: &[&str] = &["entrance", "entrance-adit", "adit", "adit-bend", "bend"];
const SEED: i32 = 42; // new: DECISIONS 2026-12-09 (test seed, matches the mine_zombies scene)

fn outside_names() -> Vec<String> {
    OUTSIDE.iter().map(|s| s.to_string()).collect()
}

fn load() -> (MineConfig, MineZombieConfig) {
    let cfg = MineConfig::load().expect("data/mine.json layout should load");
    let z = MineZombieConfig::load().expect("data/mine.json zombies block should load");
    (cfg, z)
}

#[test]
fn mine_spawn_points_skip_outside_parts_and_mouth() {
    let (cfg, z) = load();
    let points = mine_spawn_points(&cfg, &outside_names(), SEED, &z);
    assert!(!points.is_empty(), "the mine should have some zombie spawn points");

    for p in &points {
        let name = part_name(&cfg, p.part);
        assert!(
            !OUTSIDE.contains(&name.as_str()),
            "spawn point {} is in outside part {name}",
            p.id
        );
        assert!(
            p.local.length() >= z.min_from_entrance_m - 1e-4,
            "spawn point {} is {:.1} m from the mouth, under minFromEntranceM {}",
            p.id,
            p.local.length(),
            z.min_from_entrance_m
        );
    }
}

#[test]
fn mine_spawn_points_are_spaced() {
    let (cfg, z) = load();
    let points = mine_spawn_points(&cfg, &outside_names(), SEED, &z);
    for i in 0..points.len() {
        for j in (i + 1)..points.len() {
            let d = points[i].local.distance(points[j].local);
            assert!(
                d + 1e-4 >= z.spacing_m,
                "{} and {} are only {:.2} m apart (< spacingM {})",
                points[i].id,
                points[j].id,
                d,
                z.spacing_m
            );
        }
    }
}

#[test]
fn mine_spawn_same_seed_gives_same_points() {
    let (cfg, z) = load();
    let a = mine_spawn_points(&cfg, &outside_names(), SEED, &z);
    let b = mine_spawn_points(&cfg, &outside_names(), SEED, &z);
    assert_eq!(a, b, "same seed must select the same spawn points");

    // A different seed is still valid and deterministic for its own seed.
    let c = mine_spawn_points(&cfg, &outside_names(), SEED + 1, &z);
    let d = mine_spawn_points(&cfg, &outside_names(), SEED + 1, &z);
    assert_eq!(c, d, "same seed (other value) must also be stable");
}

#[test]
fn mine_spawn_count_per_level_and_total() {
    let (cfg, z) = load();
    let points = mine_spawn_points(&cfg, &outside_names(), SEED, &z);

    // start small: ~12-20 spawn points for the whole mine.
    assert!(
        (12..=20).contains(&points.len()),
        "expected 12-20 total mine spawn points, got {}",
        points.len()
    );

    let mut counts = [0u32; 3];
    for p in &points {
        let li = (p.level as usize).saturating_sub(1).min(2);
        counts[li] += 1;
    }
    eprintln!("mine_spawn per-level counts (seed {SEED}): {counts:?}, total {}", points.len());

    // Deeper levels are configured to get at least as many target points as shallower ones.
    assert!(
        z.per_level[2] >= z.per_level[1] && z.per_level[1] >= z.per_level[0],
        "perLevel targets should not decrease with depth: {:?}",
        z.per_level
    );

    // Actual selected counts never exceed the configured per-level caps.
    for (level, &count) in counts.iter().enumerate() {
        let cap = z.per_level.get(level).copied().unwrap_or(u32::MAX);
        assert!(count <= cap, "level {} has {count} points over cap {cap}", level + 1);
    }

    // Every point has a stable unique id and a finite local position.
    let mut ids: Vec<&str> = points.iter().map(|p| p.id.as_str()).collect();
    let before = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), before, "spawn point ids must be unique");
    for p in &points {
        assert!(p.local.is_finite(), "point {} has a non-finite position", p.id);
        let _ = Vec3::ZERO; // keep the glam import used for the position type
    }
}
