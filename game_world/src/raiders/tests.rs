//! Unit tests for the raider AI state machine, the active cap, placement and loot.

use glam::{Vec2, Vec3};
use world::{Road, RoadKind};

use super::ai::{AiInput, step_ai};
use super::config::{LootEntry, RaiderConfig};
use super::loot::roll_loot;
use super::placement::checkpoint_spots;
use super::rng::RaiderRng;
use super::squad::Raiders;
use super::state::{FIRST_RAIDER_ID, Raider, RaiderState, RaiderTarget};

fn cfg() -> RaiderConfig {
    RaiderConfig {
        // Always hit, so a test can assert the shot landed.
        hit_chance: 1.0,
        zombie_hit_chance: 1.0,
        ..Default::default()
    }
}

fn raider() -> Raider {
    let mut r = Raider::new(FIRST_RAIDER_ID, 7, Vec3::ZERO, 60.0);
    r.yaw = 0.0; // faces -Z
    r
}

fn flat_ground(_x: f32, _z: f32) -> Option<f32> {
    Some(0.0)
}

fn clear(_a: Vec3, _b: Vec3) -> bool {
    true
}

fn test_road() -> Road {
    Road {
        kind: RoadKind::Highway,
        points: (0..=20)
            .map(|i| Vec2::new(-200.0 + i as f32 * 20.0, 0.0))
            .collect(),
        name: "test road".to_string(),
    }
}

#[test]
fn sees_player_goes_alert_then_combat_and_fires() {
    let cfg = cfg();
    let mut r = raider();
    let zombies: [(u64, Vec3, bool); 0] = [];
    let mut rng = RaiderRng::new(1);
    let player = Vec3::new(0.0, 0.0, -10.0);
    let mut input = AiInput {
        player,
        player_alive: true,
        player_visibility: 1.0,
        zombies: &zombies,
        cover_points: &[],
        los: &clear,
        ground: &flat_ground,
        cfg: &cfg,
        rng: &mut rng,
    };
    step_ai(&mut r, 0.016, &mut input);
    assert_eq!(
        r.state,
        RaiderState::Alert,
        "seeing the player first raises the alarm"
    );
    for _ in 0..80 {
        step_ai(&mut r, 0.016, &mut input);
    }
    assert_eq!(r.state, RaiderState::Combat);
    let mut shot = None;
    for _ in 0..200 {
        if let Some(s) = step_ai(&mut r, 0.016, &mut input).shot {
            shot = Some(s);
            break;
        }
    }
    let shot = shot.expect("a raider in combat fires");
    assert_eq!(shot.target, RaiderTarget::Player);
    assert!(shot.hit, "hit chance 1 always lands");
}

#[test]
fn stealth_visibility_shortens_the_sight() {
    let cfg = RaiderConfig {
        sight_range_m: 40.0,
        min_visibility: 0.1,
        ..cfg()
    };
    let mut r = raider();
    let zombies: [(u64, Vec3, bool); 0] = [];
    let mut rng = RaiderRng::new(1);
    // 30 m away: seen at full visibility, not seen at 10% visibility.
    let player = Vec3::new(0.0, 0.0, -30.0);
    let mut input = AiInput {
        player,
        player_alive: true,
        player_visibility: 1.0,
        zombies: &zombies,
        cover_points: &[],
        los: &clear,
        ground: &flat_ground,
        cfg: &cfg,
        rng: &mut rng,
    };
    step_ai(&mut r, 0.016, &mut input);
    assert_eq!(r.state, RaiderState::Alert);
    r.state = RaiderState::Patrol;
    input.player_visibility = 0.1;
    step_ai(&mut r, 0.016, &mut input);
    assert_eq!(r.state, RaiderState::Patrol, "sneaking past is possible");
}

#[test]
fn loses_the_player_and_returns_to_patrol() {
    let cfg = cfg();
    let mut r = raider();
    r.state = RaiderState::Combat;
    r.target = Some(RaiderTarget::Player);
    let zombies: [(u64, Vec3, bool); 0] = [];
    let mut rng = RaiderRng::new(1);
    let mut input = AiInput {
        // Far outside the sight range, so the player is lost.
        player: Vec3::new(0.0, 0.0, -200.0),
        player_alive: true,
        player_visibility: 1.0,
        zombies: &zombies,
        cover_points: &[],
        los: &clear,
        ground: &flat_ground,
        cfg: &cfg,
        rng: &mut rng,
    };
    for _ in 0..400 {
        step_ai(&mut r, 0.016, &mut input);
        if r.state == RaiderState::Patrol {
            break;
        }
    }
    assert_eq!(r.state, RaiderState::Patrol);
    assert_eq!(r.target, None);
}

#[test]
fn fights_a_zombie_and_takes_bites() {
    let cfg = cfg();
    let mut r = raider();
    let zombies = [(9u64, Vec3::new(0.0, 0.0, -4.0), false)];
    let mut rng = RaiderRng::new(1);
    let mut input = AiInput {
        player: Vec3::new(0.0, 0.0, 100.0),
        player_alive: true,
        player_visibility: 1.0,
        zombies: &zombies,
        cover_points: &[],
        los: &clear,
        ground: &flat_ground,
        cfg: &cfg,
        rng: &mut rng,
    };
    step_ai(&mut r, 0.016, &mut input);
    assert_eq!(r.state, RaiderState::Combat);
    assert_eq!(r.target, Some(RaiderTarget::Zombie(9)));
    let mut shot = None;
    for _ in 0..200 {
        if let Some(s) = step_ai(&mut r, 0.016, &mut input).shot {
            shot = Some(s);
            break;
        }
    }
    assert_eq!(
        shot.expect("shoots the zombie").target,
        RaiderTarget::Zombie(9)
    );

    // A zombie in reach bites on its own clock.
    let close = [(9u64, r.position + Vec3::new(0.0, 0.0, -0.5), false)];
    let mut bitten = AiInput {
        zombies: &close,
        ..input
    };
    let out = step_ai(&mut r, 0.016, &mut bitten);
    assert_eq!(out.bite_damage, cfg.zombie_bite_damage);
}

#[test]
fn hurt_raider_runs_to_cover() {
    let cfg = cfg();
    let mut r = raider();
    r.state = RaiderState::Combat;
    r.target = Some(RaiderTarget::Player);
    r.health = 10.0;
    let zombies: [(u64, Vec3, bool); 0] = [];
    let mut rng = RaiderRng::new(1);
    let covers = [Vec3::new(4.0, 0.0, 0.0)];
    let mut input = AiInput {
        player: Vec3::new(0.0, 0.0, -10.0),
        player_alive: true,
        player_visibility: 1.0,
        zombies: &zombies,
        cover_points: &covers,
        los: &clear,
        ground: &flat_ground,
        cfg: &cfg,
        rng: &mut rng,
    };
    step_ai(&mut r, 0.016, &mut input);
    assert_eq!(r.state, RaiderState::Cover);
    assert_eq!(r.cover_point, Some(covers[0]));
}

#[test]
fn dead_raider_stops_fighting() {
    let cfg = cfg();
    let mut r = raider();
    r.state = RaiderState::Dead;
    let zombies: [(u64, Vec3, bool); 0] = [];
    let mut rng = RaiderRng::new(1);
    let mut input = AiInput {
        player: Vec3::new(0.0, 0.0, -5.0),
        player_alive: true,
        player_visibility: 1.0,
        zombies: &zombies,
        cover_points: &[],
        los: &clear,
        ground: &flat_ground,
        cfg: &cfg,
        rng: &mut rng,
    };
    let out = step_ai(&mut r, 0.016, &mut input);
    assert!(out.shot.is_none());
    assert_eq!(r.anim, super::state::RaiderAnim::Die);
}

#[test]
fn active_count_is_capped_and_groups_are_deterministic() {
    let make = || {
        Raiders::new(
            RaiderConfig {
                max_active: 10,
                spawn_radius_m: 500.0,
                min_spawn_distance_m: 0.0,
                checkpoint_chance: 1.0,
                checkpoint_spacing_m: 20.0,
                ..Default::default()
            },
            3,
        )
    };
    let road = test_road();
    let no_spawn = |_: Vec3| false;
    let mut a = make();
    let mut b = make();
    a.sync(
        Vec3::ZERO,
        std::slice::from_ref(&road),
        &flat_ground,
        &no_spawn,
    );
    b.sync(
        Vec3::ZERO,
        std::slice::from_ref(&road),
        &flat_ground,
        &no_spawn,
    );
    assert!(a.active_count() <= 10);
    assert!(!a.raiders().is_empty());
    let pos = |s: &Raiders| s.raiders().iter().map(|r| r.position).collect::<Vec<_>>();
    assert_eq!(pos(&a), pos(&b), "same seed, same groups");

    // A second sync never doubles a group already standing there.
    a.sync(
        Vec3::ZERO,
        std::slice::from_ref(&road),
        &flat_ground,
        &no_spawn,
    );
    assert!(a.active_count() <= 10);
    let mut per_group = std::collections::HashMap::new();
    for r in a.raiders().iter().filter(|r| !r.is_dead()) {
        *per_group.entry(r.group).or_insert(0usize) += 1;
    }
    assert!(
        per_group.values().all(|&n| n <= 6),
        "a group stays a group: {per_group:?}"
    );
}

#[test]
fn killing_a_raider_queues_loot_and_a_death() {
    let mut squad = Raiders::new(
        RaiderConfig {
            spawn_radius_m: 500.0,
            min_spawn_distance_m: 0.0,
            checkpoint_chance: 1.0,
            checkpoint_spacing_m: 60.0,
            ..Default::default()
        },
        9,
    );
    let road = test_road();
    squad.sync(
        Vec3::ZERO,
        std::slice::from_ref(&road),
        &flat_ground,
        &|_| false,
    );
    let id = squad.raiders()[0].id;
    assert!(!squad.hit(id, 1.0, Vec3::ZERO));
    assert!(squad.hit(id, 1000.0, Vec3::ZERO));
    let deaths = squad.take_deaths();
    assert_eq!(deaths.len(), 1);
    assert_eq!(deaths[0].id, id);
    assert!(deaths[0].killed_by_player);
    assert_eq!(squad.raiders().iter().filter(|r| r.is_dead()).count(), 1);
    assert!(
        squad.take_deaths().is_empty(),
        "each death is handed out once"
    );
}

#[test]
fn checkpoint_spots_are_stable_per_seed() {
    let cfg = RaiderConfig {
        spawn_radius_m: 1000.0,
        min_spawn_distance_m: 0.0,
        checkpoint_chance: 1.0,
        ..Default::default()
    };
    let roads = [test_road()];
    let a = checkpoint_spots(&roads, 42, Vec3::ZERO, &cfg, &flat_ground);
    let b = checkpoint_spots(&roads, 42, Vec3::ZERO, &cfg, &flat_ground);
    let c = checkpoint_spots(&roads, 43, Vec3::ZERO, &cfg, &flat_ground);
    assert!(!a.is_empty());
    assert_eq!(a, b);
    assert_ne!(
        a.iter().map(|s| s.key).collect::<Vec<_>>(),
        c.iter().map(|s| s.key).collect::<Vec<_>>(),
        "another seed gives other checkpoint keys"
    );
}

#[test]
fn loot_rolls_each_entry() {
    let cfg = RaiderConfig {
        loot: vec![
            LootEntry {
                item: "bandage".to_string(),
                min: 2,
                max: 2,
                chance: 1.0,
            },
            LootEntry {
                item: "never".to_string(),
                min: 1,
                max: 1,
                chance: 0.0,
            },
        ],
        ..Default::default()
    };
    let mut rng = RaiderRng::new(5);
    assert_eq!(roll_loot(&cfg, &mut rng), vec![("bandage".to_string(), 2)]);
}
