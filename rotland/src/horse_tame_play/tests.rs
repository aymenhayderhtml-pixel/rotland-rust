//! Horse taming tests (R51-06b): shots and noises, trust, holds, cleanup, promotion, the eat
//! override, the spook window, the scripted run's verdict, and the world rules for water, camp,
//! buildings and the tamed horse's wait.

use game::horse_herds::{HerdStepConfig, WildHorseState};
use game::horses::try_feed;
use game::horses::{HorseConfig, HorseMode, TamedHorse, WildTameState};
use glam::Vec3;
use physics::{CharacterMover, PhysicsWorld};
use world::{HerdSpot, WorldGenerator};

use super::run::{RunPhase, TameRun};
use super::{flat_dist, nearest_wild, post_step, taming_pre};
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

/// Runs the taming rules, the herd step and the post step for `frames` frames of `dt`. The noise (if
/// any) is heard on the first frame only.
fn step_frames(sim: &mut HorseSim, player: Vec3, pc: PlayerHorseState, frames: usize, dt: f32, first_noise: Option<(Vec3, f32)>) {
    for k in 0..frames {
        let noises: Vec<(Vec3, f32)> = if k == 0 { first_noise.into_iter().collect() } else { Vec::new() };
        sim.begin_noises(&noises, &[]);
        taming_pre(sim, player, pc, dt);
        sim.step(dt, player, pc, &|_, _| 0.0, &|_, _| false);
        post_step(sim, player);
        sim.clear_frame_events();
    }
}

fn fleeing(sim: &HorseSim) -> usize {
    sim.herds.horses().filter(|h| matches!(h.state, WildHorseState::Flee | WildHorseState::Rear)).count()
}

fn mean_z(sim: &HorseSim) -> f32 {
    let v: Vec<f32> = sim.herds.horses().map(|h| h.position.z).collect();
    v.iter().sum::<f32>() / v.len() as f32
}

#[test]
fn horse_tame_one_scare_runs_once_for_flee_seconds_then_stays_wary() {
    // Fails on the old code: a spooked horse kept its herd running for the whole 18 s window.
    let player = near();
    let (mut sim, id) = herd_near(player);
    sim.tame.states.insert(id, WildTameState { trust: 60.0, ..Default::default() });
    let start: Vec<(u64, Vec3)> = sim.herds.horses().map(|h| (h.id, h.position)).collect();
    // One loud noise at the herd's centre, heard on the first frame only
    step_frames(&mut sim, player, crouched(), 80, 0.1, Some((CENTER, 30.0)));
    assert_eq!(fleeing(&sim), 0, "no horse is still running after 8 s");
    for (hid, p0) in &start {
        let now = sim.herds.horses().find(|h| h.id == *hid).expect("still here").position;
        assert!(flat_dist(now, *p0) <= 75.0, "a horse ran {} m from where it started", flat_dist(now, *p0));
    }
    assert!((trust(&sim, id) - 35.0).abs() < 1e-3, "one scare costs 25 once: {}", trust(&sim, id));
    let cfg = HorseConfig::default();
    let mut bag = game::items::Inventory::new();
    bag.add("apple", 1);
    let state = sim.tame.states.get(&id).cloned().expect("state");
    assert!(state.spooked, "still too scared to feed");
    assert!(try_feed(&mut state.clone(), 1.0, &mut bag, &cfg).is_err(), "feeding is refused while spooked");
    // The timer (flee + calm = 18 s) ends: the horse can be fed again
    step_frames(&mut sim, player, crouched(), 110, 0.1, None);
    let state = sim.tame.states.get(&id).cloned().expect("state");
    assert!(!state.spooked, "the spook ends with its timer");
    assert!(try_feed(&mut state.clone(), 1.0, &mut bag, &cfg).is_ok(), "then feeding works");
}

#[test]
fn horse_tame_flight_runs_away_from_a_noise_beyond_the_herd() {
    // Fails on the old code: the next frames re-spooked the herd from the PLAYER's side (north).
    let player = near();
    let (mut sim, _) = herd_near(player);
    let z0 = mean_z(&sim);
    // The noise is 14 m north of the herd's centre, the player 7 m south of it
    step_frames(&mut sim, player, crouched(), 20, 0.1, Some((Vec3::new(100.0, 0.0, 114.0), 25.0)));
    assert!(mean_z(&sim) < z0 - 2.0, "the herd ran south, away from the noise: z {} -> {}", z0, mean_z(&sim));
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
        ridden: false,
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

/// The terrain height with a slope (`slope` per metre along x) and an optional drop of `drop` metres
/// from x = `step_x` on.
fn slope_h(slope: f32, step: Option<(f32, f32)>, x: f32) -> f32 {
    let mut y = 10.0 + slope * (x - 2944.0);
    if let Some((sx, drop)) = step
        && x >= sx
    {
        y -= drop;
    }
    y
}

/// The physics ground for that terrain: chunks cx in 42..=50 (64 m each, 33 samples, 2 m apart), so
/// the horse's collision walks have floor for the whole run.
fn slope_physics(slope: f32, step: Option<(f32, f32)>) -> PhysicsWorld {
    let mut phys = PhysicsWorld::new();
    for cx in 42..=50 {
        for cz in 44..=48 {
            let mut h = vec![0.0f32; 33 * 33];
            for j in 0..33 {
                for i in 0..33 {
                    let x = cx as f32 * 64.0 + i as f32 * 2.0;
                    h[j * 33 + i] = slope_h(slope, step, x);
                }
            }
            phys.add_ground_chunk_deferred(glam::IVec2::new(cx, cz), &h);
        }
    }
    phys.update_broad_phase();
    phys
}

/// A tamed horse follows a player who walks along x over that terrain. Returns the largest gap (m)
/// between the horse's feet and the terrain under it, after the first second.
/// Walk settings for `follow_feet_error`: direction, player speed, start gap and seconds.
struct Walk {
    dir: f32,
    speed: f32,
    gap: f32,
    secs: f32,
}

fn follow_feet_error(wgen: &WorldGenerator, phys: &PhysicsWorld, slope: f32, step: Option<(f32, f32)>, walk: Walk) -> f32 {
    let Walk { dir, speed: player_speed, gap, secs } = walk;
    let ground = |x: f32, _z: f32| slope_h(slope, step, x);
    let dt = 1.0 / 60.0;
    let mut player = Vec3::new(2960.0, 0.0, 2960.0);
    player.y = ground(player.x, player.z);
    let start = Vec3::new(player.x - dir * gap, 0.0, player.z);
    let mut sim = HorseSim::new(HorseConfig::default(), HerdStepConfig::default());
    sim.tamed = Some(TamedHorse {
        id: 7,
        wild_uid: Some(7),
        coat: game::horses::HorseCoat::Bay,
        name: "Bay horse".to_string(),
        mode: HorseMode::Follow,
        position: Vec3::new(start.x, ground(start.x, start.z), start.z),
        yaw: 0.0,
        clip: "idle".to_string(),
        speed: 0.0,
    });
    let mut worst = 0.0f32;
    let frames = (secs / dt) as usize;
    for k in 0..frames {
        player.x += dir * player_speed * dt;
        player.y = ground(player.x, player.z);
        let pc = PlayerHorseState { crouch: false, sprint: player_speed > 5.0, speed: player_speed };
        let f = HorseFrame {
            dt,
            player,
            pc,
            camera_forward: Vec3::new(dir, 0.0, 0.0),
            on_surface: true,
            ridden: false,
            wgen,
            ground: &ground,
            physics: phys,
            mover: super::follow::horse_mover(),
        };
        super::follow::step_tamed(&mut sim, &f);
        let h = sim.tamed.as_ref().expect("tamed");
        if k as f32 * dt > 1.0 {
            worst = worst.max((h.position.y - ground(h.position.x, h.position.z)).abs());
        }
    }
    worst
}

#[test]
fn horse_tame_ground_feet_stay_within_015m_on_slopes_and_steps() {
    // Fails on the old code: the feet were only the mover's snap (0.3 m), so a 0.5 m drop left the horse floating.
    let wgen = world();
    type Case = (&'static str, f32, Option<(f32, f32)>, f32, f32, f32);
    let cases: [Case; 5] = [
        ("walk up a 20 deg slope", 0.364, None, 1.6, 5.0, 25.0),
        ("gallop down a 20 deg slope", -0.364, None, 4.0, 30.0, 25.0),
        ("gallop up a 20 deg slope", 0.364, None, 4.0, 30.0, 25.0),
        ("trot down a 20 deg slope", -0.364, None, 4.0, 10.0, 25.0),
        ("walk over a 0.5 m step down", 0.0, Some((2980.0, 0.5)), 1.6, 6.0, 25.0),
    ];
    let mut report = Vec::new();
    for (name, slope, step, speed, gap, secs) in cases {
        let phys = slope_physics(slope, step);
        let err = follow_feet_error(&wgen, &phys, slope, step, Walk { dir: 1.0, speed, gap, secs });
        report.push(format!("{name}: {err:.3} m"));
    }
    eprintln!("feet error report: {report:?}");
    for r in &report {
        let err: f32 = r.rsplit(": ").next().unwrap().trim_end_matches(" m").parse().unwrap();
        assert!(err <= 0.15, "{r} (limit 0.15 m)");
    }
}

#[test]
fn horse_tame_coming_home_the_tamed_horse_follows_into_the_camp_zone() {
    // Fails on the old code if the horse stops short of the zone; passes when it walks in with the player.
    let wgen = world();
    let camp = wgen.settlements()[0].center;
    let clear = wgen.config().clear_radius;
    let phys = PhysicsWorld::new();
    let ground = |x: f32, z: f32| wgen.height(x, z);
    let dt = 1.0 / 60.0;
    let start_z = camp.z - clear - 40.0;
    let mut player = Vec3::new(camp.x, ground(camp.x, start_z), start_z);
    let mut sim = HorseSim::new(HorseConfig::default(), HerdStepConfig::default());
    sim.tamed = Some(TamedHorse {
        id: 8,
        wild_uid: Some(8),
        coat: game::horses::HorseCoat::Bay,
        name: "Bay horse".to_string(),
        mode: HorseMode::Follow,
        position: Vec3::new(camp.x + 3.0, ground(camp.x + 3.0, start_z), start_z),
        yaw: 0.0,
        clip: "idle".to_string(),
        speed: 0.0,
    });
    let mut biggest_jump = 0.0f32;
    for _ in 0..(60.0 / dt) as usize {
        if player.z < camp.z {
            player.z += 4.0 * dt;
        }
        player.y = ground(player.x, player.z);
        let before = sim.tamed.as_ref().expect("tamed").position;
        let f = HorseFrame {
            dt,
            player,
            pc: PlayerHorseState { crouch: false, sprint: false, speed: 4.0 },
            camera_forward: Vec3::Z,
            on_surface: true,
            ridden: false,
            wgen: &wgen,
            ground: &ground,
            physics: &phys,
            mover: CharacterMover::new(0.6, 1.6),
        };
        super::follow::step_tamed(&mut sim, &f);
        let after = sim.tamed.as_ref().expect("tamed").position;
        biggest_jump = biggest_jump.max(flat_dist(after, before));
    }
    let horse = sim.tamed.as_ref().expect("tamed").position;
    let inside = wgen.settlements().iter().any(|s| {
        world::SettlementGround::in_clear_zone(std::slice::from_ref(s), player.x, player.z, 0.0, clear)
    });
    assert!(inside, "the player walked into the clear zone");
    let gap = flat_dist(horse, player);
    assert!(gap <= 8.0, "the horse is {gap:.1} m from the player inside the zone (limit 8)");
    assert!(biggest_jump < 1.0, "no teleport: the horse jumped {biggest_jump:.2} m in one frame");
}

#[test]
fn horse_tame_edges_slide_along_a_blocked_edge_and_a_horse_on_one_walks_out() {
    // Before the fix the horse stopped dead at a blocked edge (both axes put back), and a horse that
    // was already on a blocked spot could never leave it.
    use super::follow::slide_xz;
    let wall_x = |p: glam::Vec2| p.x > 10.0;
    // A diagonal wish into the wall: the x part is blocked, so the z part goes through
    assert_eq!(slide_xz(glam::Vec2::new(9.0, 0.0), glam::Vec2::new(10.5, 1.0), &wall_x), glam::Vec2::new(9.0, 1.0));
    // A wall along z: the x part goes through, the z part is blocked
    let wall_z = |p: glam::Vec2| p.y > 10.0;
    assert_eq!(slide_xz(glam::Vec2::new(0.0, 9.0), glam::Vec2::new(0.5, 10.5), &wall_z), glam::Vec2::new(0.5, 9.0));
    // A horse that starts on the blocked side walks out of it
    let mut p = glam::Vec2::new(11.0, 0.0);
    for _ in 0..60 {
        p = slide_xz(p, p + glam::Vec2::new(0.5, 0.0), &wall_x);
    }
    assert!(!wall_x(p), "it walked out of the blocked spot: {p:?}");
}
