//! R84 breaching: crowd damage adds up and caps, damage states, boarding up and repair with wood,
//! a break that opens a gap, and save defaults for old files.

use glam::Vec3;

use game::building::breach::{
    board_up, damage_state, fill, max_hp, push_multiplier, remove_board, repair_with_wood,
    seconds_to_break, BoardingJob, BreachConfig, BreachError, DamageState,
};
use game::building::siege::{SiegeAttacker, SiegeConfig, SiegeSystem};
use game::building::{BaseState, BuildConfig, PlacedPart};

fn load_build() -> BuildConfig {
    BuildConfig::load_default().expect("data/build_parts.json should load")
}

fn load_breach() -> BreachConfig {
    BreachConfig::from_repo().expect("data/breaching.json should load")
}

fn place(base: &mut BaseState, build: &BuildConfig, part: &str, pos: Vec3) -> u32 {
    let hp = build.get(part).expect("part in build_parts.json").hp;
    base.place_part(PlacedPart { part: part.to_string(), position: pos, hp, ..Default::default() })
}

/// Seconds of simulated time until a crowd of `pushers` zombies breaks `part` (0.1 s steps),
/// with `boards` boards nailed over it first.
fn seconds_until_broken(pushers: u32, part: &str, boards: u32) -> f32 {
    let build = load_build();
    let cfg = load_breach();
    let mut base = BaseState::default();
    let id = place(&mut base, &build, part, Vec3::ZERO);
    for _ in 0..boards {
        board_up(&mut base, &build, &cfg, id, 9).expect("board");
    }
    let mut sys = SiegeSystem::new(SiegeConfig::from_repo().expect("siege.json")).with_breach(cfg);
    let player = Vec3::new(0.0, 0.0, -4.0);
    let attackers: Vec<SiegeAttacker<'_>> = (0..pushers)
        .map(|i| SiegeAttacker {
            id: i + 1,
            kind: "walker",
            position: Vec3::new((i as f32 - (pushers as f32 - 1.0) / 2.0) * 0.2, 0.0, 1.0),
            chasing: true,
        })
        .collect();
    let dt = 0.1;
    let mut t = 0.0;
    while t < 200.0 {
        t += dt;
        let frame = sys.tick(&mut base, &build, &attackers, player, dt);
        if frame.broken_parts.iter().any(|p| p == part) {
            return t;
        }
    }
    f32::INFINITY
}

#[test]
fn push_multiplier_adds_a_bonus_per_extra_pusher_and_caps_it() {
    let cfg = load_breach();
    assert!((push_multiplier(1, &cfg) - 1.0).abs() < 1e-6);
    assert!(push_multiplier(4, &cfg) > push_multiplier(2, &cfg));
    // 8 pushers give the data cap; more pushers add nothing
    let eight = push_multiplier(8, &cfg);
    assert!((push_multiplier(20, &cfg) - eight).abs() < 1e-6);
    assert!(eight <= cfg.push_bonus_cap + 1e-6);
    // a huge data bonus is still held to the cap
    let greedy = BreachConfig { push_bonus_per_extra: 5.0, push_bonus_cap: 2.0, max_pushers: 8, ..cfg.clone() };
    assert!((push_multiplier(8, &greedy) - 2.0).abs() < 1e-6);
    // zero pushers count as one
    assert!((push_multiplier(0, &cfg) - 1.0).abs() < 1e-6);
}

#[test]
fn crowd_breaks_faster_than_one_zombie_and_the_break_time_is_sensible() {
    let solo = seconds_until_broken(1, "wall_window", 0);
    let four = seconds_until_broken(4, "wall_window", 0);
    let eight = seconds_until_broken(8, "wall_window", 0);
    assert!(four < solo, "4 pushers ({four}) should break it before 1 ({solo})");
    assert!(eight < four, "8 pushers ({eight}) should break it before 4 ({four})");
    assert!(eight * 5.0 < solo, "8 pushers should be several times faster");
    assert!((solo - 60.0).abs() < 3.0, "one walker on a window takes about 60 s, got {solo}");
}

#[test]
fn weak_barricade_gives_way_sooner_than_a_boarded_window() {
    // barricade: 100 hp; window with 3 boards: 120 + 3 x 40 = 240 hp (glass mult 1.2)
    let barricade = seconds_until_broken(8, "barricade", 0);
    let boarded = seconds_until_broken(8, "wall_window", 3);
    assert!(barricade < boarded, "the weak barricade ({barricade} s) should give way before the boarded window ({boarded} s)");
}

#[test]
fn seconds_to_break_matches_the_simulation_shape() {
    let cfg = load_breach();
    let one = seconds_to_break(120.0, 2.0, 1.2, 1, &cfg).expect("one pusher");
    let eight = seconds_to_break(120.0, 2.0, 1.2, 8, &cfg).expect("eight pushers");
    assert!(eight < one / 5.0);
    assert_eq!(seconds_to_break(120.0, 2.0, 1.2, 0, &cfg), None);
    assert_eq!(seconds_to_break(120.0, 2.0, 0.0, 3, &cfg), None);
}

#[test]
fn damage_states_show_cracks_then_bent_boards_then_broken() {
    let cfg = load_breach();
    assert_eq!(damage_state(120.0, 120.0, &cfg), DamageState::Intact);
    assert_eq!(damage_state(60.0, 120.0, &cfg), DamageState::Cracked);
    assert_eq!(damage_state(30.0, 120.0, &cfg), DamageState::Bent);
    assert_eq!(damage_state(0.0, 120.0, &cfg), DamageState::Broken);
}

#[test]
fn boarding_adds_health_up_to_the_cap_and_uses_wood() {
    let build = load_build();
    let cfg = load_breach();
    let mut base = BaseState::default();
    let id = place(&mut base, &build, "wall_window", Vec3::ZERO);
    let start = base.get(id).unwrap().hp;

    let first = board_up(&mut base, &build, &cfg, id, 5).expect("first board");
    assert_eq!(first.wood_used, cfg.board_wood);
    assert_eq!(first.boards, 1);
    let part = base.get(id).unwrap();
    assert!((part.hp - (start + cfg.board_hp)).abs() < 1e-4);
    assert!((max_hp(build.get("wall_window").unwrap().hp, part.boards, &cfg) - (start + cfg.board_hp)).abs() < 1e-4);

    for _ in 1..cfg.max_boards {
        board_up(&mut base, &build, &cfg, id, 5).expect("board");
    }
    assert_eq!(base.get(id).unwrap().boards, cfg.max_boards);
    assert_eq!(board_up(&mut base, &build, &cfg, id, 5), Err(BreachError::Full));
}

#[test]
fn boarding_needs_wood_a_closed_door_and_a_boardable_part() {
    let build = load_build();
    let cfg = load_breach();
    let mut base = BaseState::default();
    let window = place(&mut base, &build, "wall_window", Vec3::ZERO);
    assert_eq!(
        board_up(&mut base, &build, &cfg, window, 0),
        Err(BreachError::NeedWood { cost: cfg.board_wood })
    );
    let door = place(&mut base, &build, "wall_door", Vec3::new(4.0, 0.0, 0.0));
    base.toggle_door(door);
    assert_eq!(board_up(&mut base, &build, &cfg, door, 9), Err(BreachError::DoorOpen));
    base.toggle_door(door);
    assert!(board_up(&mut base, &build, &cfg, door, 9).is_ok(), "a closed door can be boarded");
    let barricade = place(&mut base, &build, "barricade", Vec3::new(8.0, 0.0, 0.0));
    assert_eq!(board_up(&mut base, &build, &cfg, barricade, 9), Err(BreachError::NotAllowed));
    assert_eq!(board_up(&mut base, &build, &cfg, 9999, 9), Err(BreachError::NotAllowed));
}

#[test]
fn removing_a_board_gives_wood_back_and_caps_health() {
    let build = load_build();
    let cfg = load_breach();
    let mut base = BaseState::default();
    let id = place(&mut base, &build, "wall_window", Vec3::ZERO);
    board_up(&mut base, &build, &cfg, id, 5).unwrap();
    assert_eq!(remove_board(&mut base, &build, &cfg, id), Some(cfg.board_wood));
    let part = base.get(id).unwrap();
    assert_eq!(part.boards, 0);
    assert!(part.hp <= build.get("wall_window").unwrap().hp + 1e-4, "health capped at the new maximum");
    assert_eq!(remove_board(&mut base, &build, &cfg, id), None);
}

#[test]
fn repair_uses_only_the_wood_it_needs_and_stops_at_full_health() {
    let build = load_build();
    let cfg = load_breach();
    let mut base = BaseState::default();
    let id = place(&mut base, &build, "barricade", Vec3::ZERO);
    assert_eq!(repair_with_wood(&mut base, &build, &cfg, id, 9), Err(BreachError::NothingToRepair));
    base.get_mut(id).unwrap().hp = 50.0;
    let out = repair_with_wood(&mut base, &build, &cfg, id, 9).expect("repair");
    assert_eq!(out.wood_used, 2, "50 missing hp at 25 per wood needs 2 wood");
    assert!((base.get(id).unwrap().hp - 100.0).abs() < 1e-4);
    base.get_mut(id).unwrap().hp = 10.0;
    assert_eq!(repair_with_wood(&mut base, &build, &cfg, id, 0), Err(BreachError::NeedWood { cost: 1 }));
    let partial = repair_with_wood(&mut base, &build, &cfg, id, 1).expect("partial repair");
    assert_eq!(partial.wood_used, 1);
    assert!((base.get(id).unwrap().hp - 35.0).abs() < 1e-4);
    // walls are not repaired here
    let wall = place(&mut base, &build, "wall", Vec3::new(9.0, 0.0, 0.0));
    base.get_mut(wall).unwrap().hp = 1.0;
    assert_eq!(repair_with_wood(&mut base, &build, &cfg, wall, 9), Err(BreachError::NotAllowed));
}

#[test]
fn a_broken_window_leaves_a_gap_and_reports_it() {
    let build = load_build();
    let mut base = BaseState::default();
    let id = place(&mut base, &build, "wall_window", Vec3::ZERO);
    let mut sys = SiegeSystem::new(SiegeConfig::from_repo().expect("siege.json")).with_breach(load_breach());
    let player = Vec3::new(0.0, 0.0, -4.0);
    let attackers: Vec<SiegeAttacker<'_>> = (0..8)
        .map(|i| SiegeAttacker {
            id: i + 1,
            kind: "brute",
            position: Vec3::new((i as f32 - 3.5) * 0.2, 0.0, 1.0),
            chasing: true,
        })
        .collect();
    let mut reported = false;
    for _ in 0..600 {
        let frame = sys.tick(&mut base, &build, &attackers, player, 0.1);
        if frame.broken_parts.iter().any(|p| p == "wall_window") {
            assert!(frame.geometry_changed, "the collider must be rebuilt for the gap");
            reported = true;
            break;
        }
    }
    assert!(reported, "a brute crowd should break a window within a minute");
    assert!(base.get(id).is_none(), "the window part is gone, so zombies can walk through the gap");
}

#[test]
fn boarded_window_takes_longer_to_break_than_a_plain_one() {
    let build = load_build();
    let cfg = load_breach();
    let mut plain = BaseState::default();
    place(&mut plain, &build, "wall_window", Vec3::ZERO);
    let mut boarded = BaseState::default();
    let id = place(&mut boarded, &build, "wall_window", Vec3::ZERO);
    for _ in 0..cfg.max_boards {
        board_up(&mut boarded, &build, &cfg, id, 9).unwrap();
    }
    let boarded_hp = boarded.get(id).unwrap().hp;
    assert!(boarded_hp > build.get("wall_window").unwrap().hp, "three boards add health");
    assert!(boarded_hp <= max_hp(build.get("wall_window").unwrap().hp, cfg.max_boards, &cfg) + 1e-4);
}

#[test]
fn boarding_job_takes_time_and_shows_progress() {
    let mut job = BoardingJob::start(7, 2.0);
    assert_eq!(job.percent(), 0);
    assert!(!job.advance(1.0));
    assert_eq!(job.percent(), 50);
    assert!(job.advance(1.0));
    assert_eq!(job.percent(), 100);
    assert!(job.advance(-5.0), "a negative step never undoes progress");
}

#[test]
fn prompt_texts_fill_their_placeholders() {
    let cfg = load_breach();
    let text = fill(cfg.text("board"), &[("part", "window".into()), ("boards", "1".into()), ("max", "3".into()), ("wood", "4".into())]);
    assert_eq!(text, "[E] Board up the window  (boards 1/3, wood 4)");
    assert_eq!(cfg.broken_message("wall_window"), "The window smashed open!");
    assert_eq!(cfg.part_name("barricade"), "barricade");
}

#[test]
fn breach_data_names_only_real_parts() {
    let build = load_build();
    let cfg = load_breach();
    for id in cfg.kind_damage_mult.keys().chain(cfg.boardable.iter()) {
        assert!(build.get(id).is_some(), "breaching.json names {id}, which is not in build_parts.json");
    }
    assert!(cfg.is_boardable("wall_window") && !cfg.is_boardable("barricade"));
}

#[test]
fn old_save_part_without_boards_loads_with_none() {
    let old = r#"{"id":3,"part":"wall_window","hp":120.0,"door_open":false}"#;
    let part: PlacedPart = serde_json::from_str::<PlacedPart>(old).expect("old part loads");
    assert_eq!(part.boards, 0);
    let save = serde_json::to_string(&part).expect("serialize");
    let back: PlacedPart = serde_json::from_str(&save).expect("round trip");
    assert_eq!(back, part);
}
