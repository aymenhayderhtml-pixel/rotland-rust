use glam::Vec2;
use world::rail::{RailData, RailLine};
use world::towns::TownSite;
use world::BiomeId;

use super::*;

fn data() -> RailData {
    RailData::from_json(include_str!("../../../data/train.json")).expect("valid train.json")
}

fn cfg() -> TrainConfig {
    TrainConfig::embedded()
}

fn line() -> RailLine {
    let d = data();
    let towns: Vec<TownSite> = d
        .route
        .iter()
        .enumerate()
        .map(|(i, key)| {
            let angle = i as f32 * std::f32::consts::FRAC_PI_2;
            TownSite {
                key: key.clone(),
                name: key.clone(),
                biome: BiomeId::Plains,
                center: Vec2::new(angle.cos(), angle.sin()) * (3400.0 + i as f32 * 200.0),
                radius: 120.0,
                street_dir: Vec2::X,
                lots: Vec::new(),
            }
        })
        .collect();
    RailLine::build(&d, &towns, Vec2::ZERO)
}

fn riding_train() -> TrainState {
    let mut s = TrainState::new(7, &cfg());
    assert!(s.board(0, 2, &line()));
    s
}

#[test]
fn config_loads_from_data() {
    let c = cfg();
    assert!(c.speed_mps > 0.0);
    assert!(c.stop_seconds > 0.0);
    assert!(c.block_chance > 0.0 && c.block_chance < 1.0);
}

#[test]
fn train_waits_then_departs_and_arrives_at_the_next_station() {
    let line = line();
    let cfg = cfg();
    let mut s = TrainState::new(1, &cfg);
    let events = s.step(cfg.stop_seconds + 0.1, &line, &cfg);
    assert_eq!(events, vec![TrainEvent::Departed(0)]);
    assert_eq!(s.phase, TrainPhase::Moving);
    let mut arrived = false;
    for _ in 0..10_000 {
        if s.step(0.1, &line, &cfg).iter().any(|e| matches!(e, TrainEvent::Arrived(1))) {
            arrived = true;
            break;
        }
    }
    assert!(arrived, "train never reached station 1");
    assert!(matches!(s.phase, TrainPhase::Dwell { station: 1, .. }));
}

#[test]
fn board_only_while_stopped_there_and_toward_another_stop() {
    let line = line();
    let mut s = TrainState::new(1, &cfg());
    assert!(!s.board(1, 2, &line), "not stopped at station 1");
    assert!(!s.board(0, 0, &line), "same stop");
    assert!(!s.board(0, 99, &line), "no such stop");
    assert!(s.board(0, 3, &line));
    assert!(s.is_riding());
    s.disembark();
    assert!(!s.is_riding());
}

#[test]
fn ride_ends_at_the_picked_stop() {
    let line = line();
    let mut cfg = cfg();
    cfg.block_chance = 0.0;
    cfg.climb_chance = 0.0;
    let mut s = riding_train(); // destination station 2
    let mut ended = None;
    for _ in 0..100_000 {
        for e in s.step(0.2, &line, &cfg) {
            if let TrainEvent::RideEnded(station) = e {
                ended = Some(station);
            }
        }
        if ended.is_some() {
            break;
        }
    }
    assert_eq!(ended, Some(2));
    assert!(!s.is_riding());
}

#[test]
fn a_block_stops_the_train_until_cleared() {
    let line = line();
    let mut cfg = cfg();
    cfg.block_chance = 1.0;
    cfg.wreck_share = 1.0;
    cfg.climb_chance = 0.0;
    let mut s = riding_train();
    s.step(cfg.stop_seconds + 0.1, &line, &cfg);
    assert!(s.pending_block.is_some(), "a block was planned");
    let mut blocked = None;
    for _ in 0..10_000 {
        if let Some(TrainEvent::Blocked { kind, at_s }) =
            s.step(0.1, &line, &cfg).into_iter().next()
        {
            blocked = Some((kind, at_s));
            break;
        }
    }
    let (kind, at_s) = blocked.expect("train blocked");
    assert_eq!(kind, BlockKind::Wreck);
    assert!((s.position(&line).pos - line.point_at(at_s).pos).length() < 1e-3);
    assert_eq!(s.phase, TrainPhase::Blocked);
    let before = s.distance;
    s.step(1.0, &line, &cfg);
    assert_eq!(s.distance, before, "a blocked train does not move");
    s.clear_block();
    assert_eq!(s.phase, TrainPhase::Moving);
    s.step(0.1, &line, &cfg);
    assert_ne!(s.distance, before, "cleared train moves again");
}

#[test]
fn zombies_can_climb_while_riding() {
    let line = line();
    let mut cfg = cfg();
    cfg.climb_chance = 1.0;
    cfg.block_chance = 0.0;
    let mut s = riding_train();
    s.step(cfg.stop_seconds + 0.1, &line, &cfg);
    let mut climbed = false;
    for _ in 0..10_000 {
        if s.step(0.1, &line, &cfg)
            .iter()
            .any(|e| matches!(e, TrainEvent::Climb { count } if *count == cfg.climb_zombies))
        {
            climbed = true;
            break;
        }
    }
    assert!(climbed, "no climb event at the stop");
}

#[test]
fn save_round_trip_and_old_save_loads_fresh() {
    let line = line();
    let cfg = cfg();
    let mut s = riding_train();
    s.step(3.0, &line, &cfg);
    let value = super::save::to_extra(&s);
    let back = super::save::restore(Some(&value), &line, &cfg, 9);
    assert!((back.distance - s.distance).abs() < 1e-3);
    assert_eq!(back.ride.map(|r| r.destination), s.ride.map(|r| r.destination));
    let fresh = super::save::restore(None, &line, &cfg, 9);
    assert_eq!(fresh.distance, 0.0);
    assert!(matches!(fresh.phase, TrainPhase::Dwell { station: 0, .. }));
    let broken = serde_json::json!({ "distance": "nope" });
    let loaded = super::save::restore(Some(&broken), &line, &cfg, 9);
    assert_eq!(loaded.distance, 0.0, "a broken value loads a fresh train");
}
