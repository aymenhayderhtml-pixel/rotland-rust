//! Plague nest data, placement and the town threat hook (V10 W4 Z3).

use glam::Vec2;

use game::economy::town_threat::{ThreatConfig, TownThreat};
use game::nests::{place_nests, NestAnchor, NestConfigData, Nests};

#[test]
fn nests_json_loads() {
    let cfg = NestConfigData::from_repo().expect("data/nests.json loads");
    assert!(cfg.max_hp > 0.0);
    assert!(!cfg.loot.is_empty());
}

#[test]
fn a_nest_places_and_saves() {
    let cfg = NestConfigData::from_repo().expect("data/nests.json loads");
    let towns = [NestAnchor { id: "dusthollow".into(), center: Vec2::ZERO, radius: 200.0 }];
    let spots = place_nests(11, &towns, None, &cfg);
    assert_eq!(spots.len(), cfg.per_town as usize);
    let mut nests = Nests::new(&spots, &cfg);
    assert!(nests.hit(0, 10.0, &cfg).is_some());
    let saved = nests.to_save();
    let mut back = Nests::new(&spots, &cfg);
    back.load_save(&saved, &cfg);
    assert_eq!(back.list[0].hp, nests.list[0].hp);
}

#[test]
fn town_threat_rises_with_a_nest_and_falls_when_it_dies() {
    let threat_cfg = ThreatConfig::from_repo().expect("data/town_threat.json loads");
    let living_cfg = game::LivingConfig::from_repo().expect("data/living_world.json loads");
    let mut living = game::LivingWorld::new(&living_cfg, &threat_cfg);
    let town = living_cfg.towns[0].id.clone();
    let start = living.threat_level(&town);
    living.change_threat(&town, 0.04);
    assert!((living.threat_level(&town) - (start + 0.04)).abs() < 1e-6);
    living.change_threat(&town, -0.25);
    let expected = (start + 0.04 - 0.25).max(0.0);
    assert!((living.threat_level(&town) - expected).abs() < 1e-6);
    // an unknown town is ignored
    living.change_threat("nowhere", 1.0);
}

#[test]
fn an_overrun_town_keeps_its_threat() {
    let mut town = TownThreat { level: 0.5, overrun: true };
    town.add_threat(0.5);
    assert_eq!(town.level, 0.5);
    let mut town = TownThreat { level: 0.1, overrun: false };
    town.add_threat(-0.5);
    assert_eq!(town.level, 0.0, "threat never goes below zero");
}
