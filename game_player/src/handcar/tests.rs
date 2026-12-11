use glam::Vec2;
use world::rail::{RailData, RailLine};
use world::towns::TownSite;
use world::BiomeId;

use super::*;

fn line() -> RailLine {
    let d = RailData::from_json(include_str!("../../../data/train.json")).expect("valid train.json");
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

fn cfg() -> HandcarConfig {
    HandcarConfig::embedded()
}

/// A handcar parked midway between station 0 and station 1, with no station stop under it.
fn parked(line: &RailLine) -> HandcarState {
    let s1 = line.stations()[1].s;
    HandcarState::new(s1 * 0.5, &cfg())
}

#[test]
fn pumping_moves_forward_along_the_track() {
    let line = line();
    let c = cfg();
    let mut h = parked(&line);
    let start = h.s;
    for _ in 0..30 {
        h.step(1.0 / 30.0, 1, 1.0, &line, &c, None);
    }
    assert!(h.speed > 0.0);
    assert!(h.s > start);
    assert!(h.s < start + line.length() * 0.5);
}

#[test]
fn speed_is_capped_at_max() {
    let line = line();
    let c = cfg();
    let mut h = parked(&line);
    for _ in 0..200 {
        h.step(0.1, 3, 1.0, &line, &c, None);
        h.stamina = c.stamina_max;
    }
    assert!(h.speed <= c.max_speed_mps + 1e-4);
}

#[test]
fn tired_pumps_add_less_speed() {
    let line = line();
    let c = cfg();
    let mut fresh = parked(&line);
    fresh.step(0.0001, 1, 1.0, &line, &c, None);
    let fresh_gain = fresh.speed;
    let mut tired = parked(&line);
    tired.stamina = 0.0;
    tired.step(0.0001, 1, 1.0, &line, &c, None);
    assert!(tired.speed < fresh_gain);
    assert!(tired.speed > 0.0);
}

#[test]
fn handcar_coasts_to_a_stop_without_pumping() {
    let line = line();
    let c = cfg();
    let mut h = parked(&line);
    h.speed = 3.0;
    for _ in 0..400 {
        h.step(0.1, 0, 0.0, &line, &c, None);
    }
    assert_eq!(h.speed, 0.0);
}

#[test]
fn stamina_regenerates_when_not_pumping() {
    let line = line();
    let c = cfg();
    let mut h = parked(&line);
    h.stamina = 10.0;
    h.step(1.0, 0, 0.0, &line, &c, None);
    assert!(h.stamina > 10.0);
    assert!(h.stamina <= c.stamina_max);
}

#[test]
fn stops_at_a_station_then_departs() {
    let line = line();
    let c = cfg();
    let s1 = line.stations()[1].s;
    let mut h = HandcarState::new(s1 - 5.0, &c);
    h.speed = 8.0;
    let events = h.step(1.0, 0, 0.0, &line, &c, None);
    assert!(events.contains(&HandcarEvent::Stopped(1)));
    assert_eq!(h.speed, 0.0);
    assert!((h.s - s1).abs() < 1e-3);
    let mut departed = false;
    for _ in 0..200 {
        if h.step(0.1, 0, 0.0, &line, &c, None).contains(&HandcarEvent::Departed(1)) {
            departed = true;
            break;
        }
    }
    assert!(departed);
}

#[test]
fn held_back_by_the_train_ahead() {
    let line = line();
    let c = cfg();
    let mut h = parked(&line);
    h.speed = 6.0;
    let before = h.s;
    let train_s = h.s + c.train_gap_m * 0.5;
    let events = h.step(1.0, 0, 0.0, &line, &c, Some(train_s));
    assert!(events.contains(&HandcarEvent::Blocked));
    assert_eq!(h.s, before);
}

#[test]
fn board_needs_the_player_close() {
    let line = line();
    let c = cfg();
    let mut h = parked(&line);
    let at = h.position(&line).pos;
    assert!(!h.board(at + Vec2::new(c.board_radius_m + 5.0, 0.0), &line, &c));
    assert!(h.board(at + Vec2::new(0.5, 0.0), &line, &c));
    assert!(h.rider);
    assert!(!h.board(at, &line, &c));
}

#[test]
fn upgrades_cost_and_own() {
    let c = cfg();
    let mut ups = CarUpgrades::default();
    let mut funds = c.upgrades.armored_cost + c.upgrades.cargo_cost;
    assert!(ups.buy(CarUpgrade::Armored, &mut funds, &c.upgrades));
    assert!(!ups.buy(CarUpgrade::Armored, &mut funds, &c.upgrades));
    assert!(ups.blocks_zombie_boarding());
    assert!(ups.buy(CarUpgrade::Cargo, &mut funds, &c.upgrades));
    assert_eq!(funds, 0);
    assert_eq!(ups.extra_storage_slots(&c.upgrades), c.upgrades.cargo_extra_slots);
    assert!(!ups.buy(CarUpgrade::Turret, &mut funds, &c.upgrades));
}

#[test]
fn turret_picks_nearest_in_range() {
    let c = cfg();
    let car = Vec2::ZERO;
    let zombies = [Vec2::new(100.0, 0.0), Vec2::new(10.0, 0.0), Vec2::new(5.0, 5.0)];
    assert_eq!(turret_target(&zombies, car, &c.upgrades), Some(2));
    assert_eq!(turret_target(&[Vec2::new(500.0, 0.0)], car, &c.upgrades), None);
}

#[test]
fn save_round_trip_keeps_position_and_upgrades() {
    let c = cfg();
    let mut h = HandcarState::new(1234.0, &c);
    h.dir = -1.0;
    h.stamina = 40.0;
    let ups = CarUpgrades { armored: true, turret: false, cargo: true };
    let v = to_value(&h, &ups);
    let (back, back_ups) = from_value(Some(&v), &c);
    assert!((back.s - 1234.0).abs() < 1e-3);
    assert_eq!(back.dir, -1.0);
    assert!((back.stamina - 40.0).abs() < 1e-3);
    assert_eq!(back_ups, ups);
    let (fresh, fresh_ups) = from_value(None, &c);
    assert_eq!(fresh.s, 0.0);
    assert_eq!(fresh_ups, CarUpgrades::default());
}
