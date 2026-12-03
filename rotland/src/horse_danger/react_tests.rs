//! Horse reaction tests (R53-07). Names contain `horse_reactions`, so `tools/gate.sh --test horse_reactions` runs them.

use game::Health;
use game::DamageInfo;
use game::horse_herds::HerdStepConfig;
use game::horses::danger::{DangerConfig, HorseEvent, HorseMood, throw_damage};
use game::horses::{HorseCoat, HorseConfig, HorseMode, TamedHorse};
use glam::Vec3;

use super::{flee_target, push_events, run, throw_off};
use crate::horse_ride::{RidePhase, request_mount};
use crate::horse_view::HorseSim;

/// A sim with one saddled tamed horse (wild uid 7) at the origin, facing -Z, standing still.
fn sim_with_horse() -> HorseSim {
    let mut sim = HorseSim::new(HorseConfig::default(), HerdStepConfig::default());
    sim.tamed = Some(TamedHorse {
        id: 7,
        wild_uid: Some(7),
        coat: HorseCoat::all()[0],
        name: "Test".to_string(),
        mode: HorseMode::Follow,
        position: Vec3::ZERO,
        yaw: 0.0,
        clip: "idle".to_string(),
        speed: 0.0,
    });
    sim.care.saddled = true;
    sim
}

#[test]
fn horse_reactions_flee_point_is_away_from_the_zombie_at_gallop_distance() {
    let p = flee_target([0.0, 0.0], &[[10.0, 0.0]], 9.0).expect("a zombie 10 m east");
    assert!((p[0] + 9.0).abs() < 1e-4, "west of the horse, 9 m: x was {}", p[0]);
    assert!(p[1].abs() < 1e-4, "no sideways move: z was {}", p[1]);
}

#[test]
fn horse_reactions_no_flee_point_without_a_zombie_within_60_m() {
    assert_eq!(flee_target([0.0, 0.0], &[], 9.0), None);
    assert_eq!(flee_target([0.0, 0.0], &[[70.0, 0.0]], 9.0), None, "70 m is out of the scan");
}

#[test]
fn horse_reactions_thrown_event_sets_the_throw_once() {
    let mut sim = sim_with_horse();
    sim.danger_events.push(HorseEvent::Thrown);
    run(&mut sim, 0.1, &[]);
    assert!(sim.throw_pending, "a Thrown event asks for a throw");
    assert!(!sim.danger_events.contains(&HorseEvent::Thrown), "the event is used up");
    sim.throw_pending = false;
    run(&mut sim, 0.1, &[]);
    assert!(!sim.throw_pending, "a second frame does not throw again");
}

#[test]
fn horse_reactions_body_gone_clears_the_horse_but_keeps_its_wild_uid() {
    let mut sim = sim_with_horse();
    sim.tamed_wild_ids.insert(7);
    let cfg = sim.danger_cfg.clone();
    sim.danger.take_hit(999.0, false, &cfg);
    assert_eq!(sim.danger.mood, HorseMood::Dead);
    sim.danger.body_s = 0.05;
    run(&mut sim, 0.1, &[]);
    assert!(sim.tamed.is_none(), "the body is gone from the map");
    assert!(!sim.care.saddled, "the saddle goes with it");
    assert!(sim.tamed_wild_ids.contains(&7), "it never respawns wild");
}

#[test]
fn horse_reactions_mount_refused_while_fleeing_dead_or_getting_up() {
    let cfg = DangerConfig::default();
    let mut sim = sim_with_horse();
    sim.danger.take_hit(80.0, false, &cfg);
    assert!(sim.danger.is_fleeing());
    assert_eq!(request_mount(&mut sim, 1.0), Err("The horse is running away"));
    assert_eq!(sim.ride_phase, RidePhase::Off, "a refused mount starts nothing");

    let mut sim = sim_with_horse();
    sim.getup_s = 0.5;
    assert_eq!(request_mount(&mut sim, 1.0), Err("Getting up"));

    let mut sim = sim_with_horse();
    sim.danger.take_hit(999.0, false, &cfg);
    assert_eq!(request_mount(&mut sim, 1.0), Err("No horse here"));

    let mut sim = sim_with_horse();
    assert_eq!(request_mount(&mut sim, 1.0), Ok(()), "calm and not getting up: allowed");
}

#[test]
fn horse_reactions_get_up_counts_down_in_one_second() {
    let mut sim = sim_with_horse();
    sim.getup_s = 1.0;
    for _ in 0..3 {
        run(&mut sim, 0.25, &[]);
    }
    assert!(sim.getup_s > 0.0, "still getting up after 0.75 s");
    run(&mut sim, 0.25, &[]);
    assert!(sim.getup_s.abs() < 1e-6, "up after 1.0 s: {}", sim.getup_s);
}

#[test]
fn horse_reactions_rider_takes_exactly_the_throw_damage() {
    let cfg = DangerConfig::default();
    let mut rider = Health::new(100.0);
    let _ = rider.take_damage(DamageInfo::new(throw_damage(&cfg)));
    assert!((rider.current() - 90.0).abs() < 1e-4, "10 hp lost: now {}", rider.current());
}

#[test]
fn horse_reactions_throw_lands_the_rider_on_the_left_and_ends_the_ride() {
    let mut sim = sim_with_horse();
    sim.ride_phase = RidePhase::Mounting(0.3);
    let flat_ground = |_: f32, _: f32| 2.0;
    let spot = throw_off(&mut sim, &flat_ground).expect("a horse to throw from");
    assert_eq!(sim.ride_phase, RidePhase::Off, "the ride ends at once");
    // Yaw 0 faces -Z, so the left is -X: one metre out, on the ground plus the lift
    assert!((spot.x + 1.0).abs() < 1e-4, "left side: x was {}", spot.x);
    assert!(spot.z.abs() < 1e-4, "z was {}", spot.z);
    assert!(spot.y > 2.0, "on the ground with the lift: y was {}", spot.y);
}

#[test]
fn horse_reactions_event_list_keeps_the_newest_32() {
    let mut sim = sim_with_horse();
    push_events(&mut sim, vec![HorseEvent::Hit; 40]);
    assert_eq!(sim.danger_events.len(), 32);
}
