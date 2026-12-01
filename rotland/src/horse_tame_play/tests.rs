//! Horse taming tests (R51-06b): shots and noises, trust, holds, cleanup, promotion, the eat
//! override, the spook window, the scripted run's verdict, and the world rules for water, camp,
//! buildings and the tamed horse's wait.

use game::horse_herds::{HerdStepConfig, WildHorseState};
use game::horses::{HorseConfig, HorseMode, TamedHorse, WildTameState};
use glam::Vec3;
use physics::{CharacterMover, PhysicsWorld};
use world::{HerdSpot, WorldGenerator};

use super::run::{RunPhase, TameRun};
use super::{nearest_wild, post_step, taming_pre};
use crate::horse_view::{HorseFrame, HorseSim, PlayerHorseState};

const HERD: u64 = 9;
const CENTER: Vec3 = Vec3::new(100.0, 0.0, 100.0);

fn herd_spot() -> HerdSpot {
    HerdSpot {
        herd_uid: HERD,
        center: CENTER,
        member_offsets: vec![
            (101, Vec3::new(3.0, 0.0, 0.0), 0),
            (102, Vec3::new(-3.0, 0.0, 0.0), 1),
            (103, Vec3::new(0.0, 0.0, 4.0), 2),
        ],
    }
}

/// A sim with the herd spawned, and the nearest horse to `player` (its id).
fn herd_near(player: Vec3) -> (HorseSim, u64) {
    let mut sim = HorseSim::new(HorseConfig::default(), HerdStepConfig::default());
    sim.refresh(&[herd_spot()], player);
    let (id, _) = nearest_wild(&sim, player, 100.0).expect("a horse near the player");
    (sim, id)
}

fn crouched() -> PlayerHorseState {
    PlayerHorseState { crouch: true, sprint: false, speed: 2.0 }
}

fn trust(sim: &HorseSim, id: u64) -> f32 {
    sim.tame.states.get(&id).map_or(-1.0, |s| s.trust)
}

fn near() -> Vec3 {
    Vec3::new(100.0, 0.0, 93.0)
}

#[test]
fn horse_tame_one_shot_costs_trust_once() {
    let player = near();
    let (mut sim, id) = herd_near(player);
    sim.tame.states.insert(id, WildTameState { trust: 60.0, ..Default::default() });
    let pos = sim.live_wild(id).expect("live").position;
    // The gunshot: it hits the horse (a shot scare) and its noise is in the combined list
    sim.hits.push(id);
    sim.push_shot(pos, 40.0);
    sim.begin_noises(&[(pos, 40.0)], &[]);
    taming_pre(&mut sim, player, crouched(), 0.1);
    assert!((trust(&sim, id) - 15.0).abs() < 1e-3, "a shot costs 45 once: {}", trust(&sim, id));
    // The same noise again next frame: only the timer moves, no trust
    sim.clear_frame_events();
    sim.begin_noises(&[(pos, 40.0)], &[]);
    taming_pre(&mut sim, player, crouched(), 0.1);
    assert!((trust(&sim, id) - 15.0).abs() < 1e-3, "the same shot never costs twice: {}", trust(&sim, id));
}

#[test]
fn horse_tame_other_noise_is_an_ordinary_scare_and_small_noise_is_nothing() {
    let player = near();
    let (mut sim, id) = herd_near(player);
    sim.tame.states.insert(id, WildTameState { trust: 60.0, ..Default::default() });
    let pos = sim.live_wild(id).expect("live").position;
    sim.begin_noises(&[(pos, 30.0)], &[]);
    taming_pre(&mut sim, player, crouched(), 0.1);
    assert!((trust(&sim, id) - 35.0).abs() < 1e-3, "a loud non-gun noise is a scare (25): {}", trust(&sim, id));

    let (mut quiet, qid) = herd_near(player);
    quiet.tame.states.insert(qid, WildTameState { trust: 60.0, ..Default::default() });
    let qpos = quiet.live_wild(qid).expect("live").position;
    quiet.begin_noises(&[(qpos, 6.0)], &[]);
    taming_pre(&mut quiet, player, crouched(), 0.1);
    assert!(trust(&quiet, qid) >= 60.0 && trust(&quiet, qid) < 60.1, "a small noise (6 m) costs nothing (only the calm gain of one frame)");
}

#[test]
fn horse_tame_calm_trust_caps_at_the_calm_maximum() {
    let player = near();
    let (mut sim, id) = herd_near(player);
    for _ in 0..600 {
        taming_pre(&mut sim, player, crouched(), 0.1);
    }
    let cfg = HorseConfig::default();
    assert!((trust(&sim, id) - cfg.calm_trust_max).abs() < 1e-3, "calm trust stops at {}", cfg.calm_trust_max);
}

#[test]
fn horse_tame_state_ends_when_the_horse_dies() {
    let player = near();
    let (mut sim, id) = herd_near(player);
    sim.tame.states.insert(id, WildTameState::default());
    assert!(sim.hit_wild(id, 1000.0, Vec3::X), "the hit kills it");
    taming_pre(&mut sim, player, crouched(), 0.1);
    assert!(!sim.tame.states.contains_key(&id), "a dead horse's taming state is removed");
}

#[test]
fn horse_tame_hold_is_only_for_the_approached_horse_and_always_ends() {
    let player = near();
    let (mut sim, id) = herd_near(player);
    taming_pre(&mut sim, player, crouched(), 0.1);
    assert!(sim.live_wild(id).expect("live").calm_hold, "the nearest horse is held");
    let others_held = sim.herds.horses().filter(|h| h.id != id && h.calm_hold).count();
    assert_eq!(others_held, 0, "no other horse is held");

    // The player walks away: the hold ends
    taming_pre(&mut sim, Vec3::new(100.0, 0.0, 40.0), crouched(), 0.1);
    assert!(!sim.live_wild(id).expect("live").calm_hold, "the hold ends when the player leaves");

    // Scared while held: the hold ends too
    taming_pre(&mut sim, player, crouched(), 0.1);
    sim.tame.states.get_mut(&id).expect("state").spooked = true;
    taming_pre(&mut sim, player, crouched(), 0.1);
    assert!(!sim.live_wild(id).expect("live").calm_hold, "a scared horse is not held");
}

#[test]
fn horse_tame_tamed_promotion_keeps_place_and_yaw_and_the_wild_twin_is_gone() {
    let player = near();
    let (mut sim, id) = herd_near(player);
    let before = sim.live_wild(id).expect("live").clone();
    sim.tame.states.insert(id, WildTameState { trust: 100.0, feeds: 3, calm_trust: 25.0, ..Default::default() });
    let promoted = taming_pre(&mut sim, player, crouched(), 0.1);
    assert_eq!(promoted, Some(id), "the horse is tamed this frame");
    let tamed = sim.tamed.clone().expect("a tamed horse");
    assert_eq!(tamed.position, before.position, "same place");
    assert_eq!(tamed.yaw, before.yaw, "same yaw");
    assert_eq!(tamed.wild_uid, Some(before.wild_uid));
    assert_eq!(tamed.name, "Bay horse", "a plain name until R52");
    assert!(!sim.wild_uid_alive(before.wild_uid), "its wild twin is gone");
    assert!(sim.tamed_wild_ids.contains(&before.wild_uid), "and never spawns wild again");
    assert!(sim.tame.states.is_empty(), "no taming states after a tame");
}

#[test]
fn horse_tame_with_a_tamed_horse_no_states_start_on_others() {
    let player = near();
    let (mut sim, _) = herd_near(player);
    sim.tamed = Some(TamedHorse {
        id: 1,
        wild_uid: None,
        coat: game::horses::HorseCoat::Black,
        name: "Black horse".to_string(),
        mode: HorseMode::Follow,
        position: Vec3::new(0.0, 0.0, 0.0),
        yaw: 0.0,
        clip: "idle".to_string(),
        speed: 0.0,
    });
    taming_pre(&mut sim, player, crouched(), 0.1);
    assert!(sim.tame.states.is_empty(), "a tamed horse means no food and no new taming");
    assert!(sim.tame.approached.is_none());
}

#[test]
fn horse_tame_eating_horse_shows_graze() {
    let player = near();
    let (mut sim, id) = herd_near(player);
    sim.tame.states.insert(id, WildTameState { eat_timer: 6.0, ..Default::default() });
    post_step(&mut sim, player);
    let draw = sim.draws().into_iter().find(|d| d.key == id).expect("drawn");
    assert_eq!(draw.clip, "graze");
}

#[test]
fn horse_tame_herd_scare_costs_trust_once_and_skips_scared_now() {
    let player = near();
    let (mut sim, id) = herd_near(player);
    sim.tame.states.insert(id, WildTameState { trust: 60.0, ..Default::default() });
    sim.last_scared = vec![HERD];
    post_step(&mut sim, player);
    assert!((trust(&sim, id) - 35.0).abs() < 1e-3);
    post_step(&mut sim, player);
    assert!((trust(&sim, id) - 35.0).abs() < 1e-3, "a second scare in the window costs nothing");

    let (mut sim2, id2) = herd_near(player);
    sim2.tame.states.insert(id2, WildTameState { trust: 60.0, ..Default::default() });
    sim2.tame.scared_now.insert(id2);
    sim2.last_scared = vec![HERD];
    post_step(&mut sim2, player);
    assert!((trust(&sim2, id2) - 60.0).abs() < 1e-3, "a horse the taming rules already cut is skipped");
}

#[test]
fn horse_tame_spooked_herd_keeps_running_while_the_window_runs() {
    let player = near();
    let (mut sim, id) = herd_near(player);
    sim.tame.states.insert(id, WildTameState { spooked: true, spook_timer: 5.0, trust: 40.0, ..Default::default() });
    taming_pre(&mut sim, player, crouched(), 0.1);
    assert!(
        sim.herds.horses().any(|h| matches!(h.state, WildHorseState::Flee | WildHorseState::Rear)),
        "the herd runs while the spook lasts"
    );
    // The window ends while the herd still runs: the horse stays spooked until it stops
    sim.tame.states.get_mut(&id).expect("state").spook_timer = 0.0;
    taming_pre(&mut sim, player, crouched(), 0.1);
    assert!(sim.tame.states.get(&id).is_some_and(|s| s.spooked), "still spooked while the herd runs");
}

#[test]
fn horse_tame_run_verdict_passes_only_inside_all_the_rules() {
    let mut run = TameRun::new(1, 1, 5);
    run.phase = RunPhase::Done;
    run.tame_secs = Some(75.0);
    run.food_left = 2;
    run.twin_gone = true;
    run.follow_m = 20.0;
    assert_eq!(run.verdict(), Ok(()));
    assert_eq!(run.report()[1], "horse tame: PASS");

    run.tame_secs = Some(55.0);
    assert!(run.verdict().unwrap_err().contains("need 60-120 s"));
    run.tame_secs = Some(75.0);
    run.food_left = 1;
    assert!(run.verdict().unwrap_err().contains("need exactly 3"));
    run.food_left = 2;
    run.twin_gone = false;
    assert!(run.verdict().is_err());
    run.twin_gone = true;
    run.follow_m = 5.0;
    assert!(run.verdict().unwrap_err().contains("need 15 m"));
    assert!(run.report()[1].starts_with("horse tame: FAIL: "));
}

fn world() -> WorldGenerator {
    WorldGenerator::from_data_dir(42, paths::repo_path("data")).expect("world generator loads")
}

fn frame<'a>(wgen: &'a WorldGenerator, physics: &'a PhysicsWorld, ground: &'a dyn Fn(f32, f32) -> f32, player: Vec3, on_surface: bool) -> HorseFrame<'a> {
    HorseFrame {
        dt: 0.1,
        player,
        pc: crouched(),
        camera_forward: Vec3::NEG_Z,
        on_surface,
        wgen,
        ground,
        physics,
        mover: CharacterMover::new(0.6, 1.6),
    }
}

/// A point in the lake's middle, found by scanning (None when the world has no lake near).
fn lake_point(wgen: &WorldGenerator) -> Option<glam::Vec2> {
    let lake = wgen.lake()?;
    let mut best = None;
    for i in -60..=60 {
        for j in -60..=60 {
            let p = glam::Vec2::new(i as f32 * 50.0, j as f32 * 50.0);
            let d = lake.shore_distance(p);
            if d < -10.0 && best.is_none_or(|(bd, _): (f32, glam::Vec2)| d < bd) {
                best = Some((d, p));
            }
        }
    }
    best.map(|(_, p)| p)
}

#[test]
fn horse_tame_world_water_is_blocked_and_the_camp_is_open() {
    let wgen = world();
    let Some(water) = lake_point(&wgen) else {
        panic!("seed 42 has a lake to test against");
    };
    assert!(super::follow::tamed_blocked(&wgen, water.x, water.y), "the lake is blocked");
    let camp = wgen.settlements()[0].center;
    let open = (0..40).any(|i| {
        let a = i as f32 * 0.25;
        let r = 4.0 + (i % 5) as f32 * 3.0;
        !super::follow::tamed_blocked(&wgen, camp.x + a.cos() * r, camp.z + a.sin() * r)
    });
    assert!(open, "the tamed horse can walk into the camp (some ground there is open)");
}

#[test]
fn horse_tame_world_free_spot_refuses_water_and_wait_outside_when_underground() {
    let wgen = world();
    let physics = PhysicsWorld::new();
    let ground = |x: f32, z: f32| wgen.height(x, z);
    let Some(water) = lake_point(&wgen) else {
        panic!("seed 42 has a lake to test against");
    };
    let wet = Vec3::new(water.x, 0.0, water.y);
    let f = frame(&wgen, &physics, &ground, wet + Vec3::new(10.0, 0.0, 0.0), true);
    assert!(super::follow::free_spot(&f, wet).is_none(), "no free spot in the lake");

    // Underground (not on the surface): the tamed horse stands still and does not teleport
    let mut sim = HorseSim::new(HorseConfig::default(), HerdStepConfig::default());
    let start = Vec3::new(water.x + 300.0, ground(water.x + 300.0, water.y), water.y);
    sim.tamed = Some(TamedHorse {
        id: 5,
        wild_uid: None,
        coat: game::horses::HorseCoat::Bay,
        name: "Bay horse".to_string(),
        mode: HorseMode::Follow,
        position: start,
        yaw: 0.0,
        clip: "walk".to_string(),
        speed: 1.6,
    });
    let far_player = start + Vec3::new(120.0, 0.0, 0.0);
    let f = frame(&wgen, &physics, &ground, far_player, false);
    super::follow::step_tamed(&mut sim, &f);
    let h = sim.tamed.as_ref().expect("tamed");
    assert_eq!(h.position, start, "it waits outside: no teleport, no walk");
    assert_eq!(h.clip, "idle");
    assert_eq!(sim.tamed_draw_clip, "idle");
}
