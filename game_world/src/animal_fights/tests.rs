//! V10 W5 Z5: targeting rules of the animal-vs-zombie fights.

use glam::Vec3;

use crate::animals::{AnimalConfigData, Animals};

use super::{AnimalFights, AnimalFightsConfig, AnimalRow};

fn fight_config() -> AnimalFightsConfig {
    AnimalFightsConfig::from_json(
        r#"{
            "checkInterval": 0.5,
            "nearPlayerRadius": 30,
            "zombieAttackRange": 2,
            "zombieDamage": 5,
            "zombieKnockback": 1,
            "maxZombieHitsPerAnimal": 2,
            "fleeRadius": 10,
            "predators": { "wolf": { "range": 2.5, "damage": 10, "knockback": 2 } },
            "prey": ["deer", "boar"]
        }"#,
    )
    .expect("test config parses")
}

fn row(id: u64, species: &str, x: f32, z: f32) -> AnimalRow<'_> {
    AnimalRow {
        id,
        species,
        position: Vec3::new(x, 0.0, z),
        dead: false,
    }
}

#[test]
fn repo_data_loads_and_has_the_named_fighters() {
    let cfg = AnimalFightsConfig::from_repo().expect("data/animal_fights.json must load");
    for predator in ["wolf", "bear", "cougar"] {
        assert!(
            cfg.predators.contains_key(predator),
            "'{predator}' must be a predator"
        );
    }
    for prey in ["deer", "moose", "boar"] {
        assert!(cfg.prey.iter().any(|s| s == prey), "'{prey}' must be prey");
    }
}

#[test]
fn predator_bites_the_nearest_zombie_in_range() {
    let fights = AnimalFights::new(fight_config());
    let animals = [row(1, "wolf", 0.0, 0.0)];
    let zombies = [
        (10, Vec3::new(2.0, 0.0, 0.0), false),
        (11, Vec3::new(1.0, 0.0, 0.0), false),
        (12, Vec3::new(20.0, 0.0, 0.0), false),
    ];
    let frame = fights.plan(Vec3::ZERO, &animals, &zombies);
    let hits: Vec<_> = frame.hits.iter().filter(|h| h.by_predator).collect();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].zombie_id, 11);
    assert_eq!(hits[0].damage, 10.0);
}

#[test]
fn nothing_fights_far_from_the_player() {
    let fights = AnimalFights::new(fight_config());
    let animals = [row(1, "wolf", 100.0, 0.0)];
    let zombies = [(10, Vec3::new(100.0, 0.0, 1.0), false)];
    let frame = fights.plan(Vec3::ZERO, &animals, &zombies);
    assert!(frame.hits.is_empty());
    assert!(frame.flee.is_empty());
}

#[test]
fn zombies_bite_an_animal_but_not_more_than_the_cap() {
    let fights = AnimalFights::new(fight_config());
    let animals = [row(1, "deer", 0.0, 0.0)];
    let zombies: Vec<(u64, Vec3, bool)> = (0..5)
        .map(|i| (10 + i, Vec3::new(1.0, 0.0, 0.0), false))
        .collect();
    let frame = fights.plan(Vec3::ZERO, &animals, &zombies);
    let bites: Vec<_> = frame.hits.iter().filter(|h| !h.by_predator).collect();
    assert_eq!(bites.len(), 2, "the per-animal cap holds");
    assert!(bites.iter().all(|h| h.animal_id == 1 && h.damage == 5.0));
}

#[test]
fn prey_flees_from_a_near_zombie_but_a_predator_does_not() {
    let fights = AnimalFights::new(fight_config());
    let animals = [row(1, "deer", 0.0, 0.0), row(2, "wolf", 5.0, 0.0)];
    let zombies = [(10, Vec3::new(8.0, 0.0, 0.0), false)];
    let frame = fights.plan(Vec3::ZERO, &animals, &zombies);
    assert_eq!(frame.flee, vec![(1, Vec3::new(8.0, 0.0, 0.0))]);
}

#[test]
fn dead_animals_and_dead_zombies_are_ignored() {
    let fights = AnimalFights::new(fight_config());
    let mut dead_deer = row(1, "deer", 0.0, 0.0);
    dead_deer.dead = true;
    let animals = [dead_deer, row(2, "wolf", 0.0, 1.0)];
    let zombies = [(10, Vec3::new(1.0, 0.0, 1.0), true)];
    let frame = fights.plan(Vec3::ZERO, &animals, &zombies);
    assert!(frame.hits.is_empty());
    assert!(frame.flee.is_empty());
}

#[test]
fn pair_checks_only_run_every_check_interval() {
    let mut fights = AnimalFights::new(fight_config());
    assert!(fights.ready(0.25), "the first frame runs");
    assert!(!fights.ready(0.25), "half an interval later it does not");
    assert!(fights.ready(0.25), "after a full interval it runs again");
}

#[test]
fn update_returns_predator_hits_and_lowers_animal_health() {
    let animal_cfg = AnimalConfigData::from_repo().expect("data/animals.json must load");
    let mut animals = Animals::new(animal_cfg, 7);
    let deer = animals
        .spawn_at("deer", Vec3::ZERO, None, None)
        .expect("deer spawns");
    let wolf = animals
        .spawn_at("wolf", Vec3::new(5.0, 0.0, 0.0), None, None)
        .expect("wolf spawns");
    let mut fights = AnimalFights::new(fight_config());
    let zombies = [
        (10, Vec3::new(1.5, 0.0, 0.0), false),
        (11, Vec3::new(6.0, 0.0, 0.0), false),
    ];
    let hits = fights.update(0.5, Vec3::ZERO, &mut animals, &zombies);
    assert!(
        hits.iter().any(|h| h.by_predator && h.zombie_id == 11),
        "the wolf bites the zombie beside it"
    );
    let deer = animals
        .list
        .iter()
        .find(|a| a.id == deer)
        .expect("the deer is still there");
    assert!(
        deer.health.current() < deer.health.max(),
        "the zombie bit the deer"
    );
    let wolf = animals
        .list
        .iter()
        .find(|a| a.id == wolf)
        .expect("the wolf is still there");
    assert!(
        wolf.health.current() < wolf.health.max(),
        "the other zombie bit the wolf"
    );
}
