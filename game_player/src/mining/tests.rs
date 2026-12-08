//! Tests for the pickaxe ore rocks (MINE-5). Numbers come from data/mine.json.

use glam::Vec3;
use serde_json::json;
use world::mine::{ore_spot_positions, MineConfig, Ore};

use super::*;

const SEED: u64 = 4242;

fn cfg() -> MiningConfig {
    MiningConfig::from_repo().expect("data/mine.json mining block")
}

/// One coal rock at the origin.
fn one_rock(ore: Ore) -> OreNodes {
    OreNodes::new(&[(ore, Vec3::ZERO)], SEED, cfg())
}

/// A swing from one metre in front of the rock, facing it.
fn swing(nodes: &mut OreNodes, weapon: &str, day: u32) -> Option<MineHit> {
    nodes.strike(Vec3::new(0.0, 0.0, -1.0), Vec3::Z, weapon, day)
}

#[test]
fn mining_only_the_pickaxe_mines() {
    let mut nodes = one_rock(Ore::Coal);
    assert!(swing(&mut nodes, "axe", 1).is_none());
    assert!(swing(&mut nodes, "bat", 1).is_none());
    assert!(swing(&mut nodes, "", 1).is_none());
    assert_eq!(nodes.nodes()[0].hits_left, cfg().def(Ore::Coal).unwrap().hits);
    let hit = swing(&mut nodes, "pickaxe", 1).expect("pickaxe hits the rock");
    assert!(!hit.broke);
    assert_eq!(hit.hits_left, cfg().def(Ore::Coal).unwrap().hits - 1);
}

#[test]
fn mining_misses_rocks_out_of_reach_or_behind() {
    let mut nodes = one_rock(Ore::Iron);
    let reach = cfg().reach_m;
    let far = nodes.nodes()[0].position + Vec3::new(0.0, 0.0, -(reach + 0.5));
    assert!(nodes.strike(far, Vec3::Z, "pickaxe", 1).is_none());
    let behind = Vec3::new(0.0, 0.0, 1.0);
    assert!(nodes.strike(behind, Vec3::Z, "pickaxe", 1).is_none());
}

#[test]
fn rock_breaks_after_exactly_its_hits_and_yields_in_range() {
    let def = cfg().def(Ore::Coal).unwrap().clone();
    let mut nodes = one_rock(Ore::Coal);
    for n in 1..def.hits {
        let hit = swing(&mut nodes, "pickaxe", 1).expect("hit");
        assert!(!hit.broke, "hit {n} of {} must not break", def.hits);
        assert!(hit.yielded.is_none());
    }
    let hit = swing(&mut nodes, "pickaxe", 1).expect("last hit");
    assert!(hit.broke);
    assert_eq!(hit.hits_left, 0);
    let (item, count) = hit.yielded.expect("yield");
    assert_eq!(item, def.item);
    assert!(count >= def.yield_range[0] && count <= def.yield_range[1]);
}

#[test]
fn yield_is_deterministic_for_seed_and_day_and_stays_in_range() {
    let range = [2, 3];
    for day in 0..40 {
        let a = roll_yield(SEED, "ore_coal_0", day, range);
        let b = roll_yield(SEED, "ore_coal_0", day, range);
        assert_eq!(a, b);
        assert!((2..=3).contains(&a));
    }
    assert_eq!(roll_yield(SEED, "ore_gem_0", 3, [1, 1]), 1);
}

#[test]
fn same_seed_and_day_give_the_same_break() {
    let mut first = one_rock(Ore::Copper);
    let mut second = one_rock(Ore::Copper);
    let hits = cfg().def(Ore::Copper).unwrap().hits;
    let a = (0..hits).filter_map(|_| swing(&mut first, "pickaxe", 9)).last();
    let b = (0..hits).filter_map(|_| swing(&mut second, "pickaxe", 9)).last();
    assert_eq!(a, b);
}

#[test]
fn broken_rock_regrows_after_respawn_days_not_before() {
    let mut nodes = one_rock(Ore::Gold);
    let (hits, respawn) = (cfg().def(Ore::Gold).unwrap().hits, cfg().respawn_days);
    let broke_day = 5;
    for _ in 0..hits {
        swing(&mut nodes, "pickaxe", broke_day);
    }
    assert!(nodes.nodes()[0].broken_day == Some(broke_day));
    let node = nodes.nodes()[0].clone();
    assert!(nodes.is_broken(&node, broke_day + respawn - 1));
    assert!(swing(&mut nodes, "pickaxe", broke_day + respawn - 1).is_none());
    assert!(!nodes.is_broken(&node, broke_day + respawn));
    let hit = swing(&mut nodes, "pickaxe", broke_day + respawn).expect("regrown rock is hit");
    assert!(!hit.broke);
    assert_eq!(hit.hits_left, hits - 1);
}

#[test]
fn save_keeps_broken_rocks_and_their_regrow_day() {
    let mut nodes = one_rock(Ore::Silver);
    let (hits, respawn) = (cfg().def(Ore::Silver).unwrap().hits, cfg().respawn_days);
    for _ in 0..hits {
        swing(&mut nodes, "pickaxe", 4);
    }
    let value = nodes.to_save();
    assert_eq!(value[MINE_ORE_KEY][nodes.nodes()[0].id.as_str()], json!(4));

    let mut loaded = one_rock(Ore::Silver);
    loaded.from_save(&value);
    let node = loaded.nodes()[0].clone();
    assert_eq!(node.broken_day, Some(4));
    assert!(loaded.is_broken(&node, 4 + respawn - 1));
    assert!(!loaded.is_broken(&node, 4 + respawn));
}

#[test]
fn old_save_without_the_key_loads_with_every_rock_standing() {
    let mut nodes = one_rock(Ore::Quartz);
    nodes.from_save(&json!({ "fallen_trees": ["tree_0_0_1"] }));
    assert!(nodes.nodes().iter().all(|n| n.broken_day.is_none()));
    assert!(swing(&mut nodes, "pickaxe", 1).is_some());
}

#[test]
fn every_ore_spot_gets_a_rock_with_stable_ids() {
    let mine = MineConfig::load().expect("data/mine.json mine config");
    let spots = ore_spot_positions(&mine, SEED as i32);
    assert!(!spots.is_empty());
    let first = OreNodes::new(&spots, SEED, cfg());
    let second = OreNodes::new(&ore_spot_positions(&mine, SEED as i32), SEED, cfg());
    assert_eq!(first.nodes().len(), spots.len());
    for (node, (ore, _)) in first.nodes().iter().zip(&spots) {
        assert_eq!(node.ore, *ore);
    }
    let ids = |n: &OreNodes| n.nodes().iter().map(|x| x.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&first), ids(&second));
}
