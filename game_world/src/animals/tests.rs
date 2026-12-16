//! V10-D4: spawn tables, traits and models of the new wild species (bear, cougar, moose, fox).

use glam::Vec3;
use physics::PhysicsWorld;

use super::{
    AnimalAI, AnimalConfigData, AnimalLoot, AnimalRng, AnimalState, Animals, pick_spawn_spot,
    plan_herd, resolve_clip,
};

const NEW_SPECIES: [&str; 4] = ["bear", "cougar", "moose", "fox"];

fn config() -> AnimalConfigData {
    AnimalConfigData::from_repo().expect("data/animals.json must load")
}

#[test]
fn v10_d4_every_spawn_biome_lists_known_species() {
    let cfg = config();
    for (biome, ids) in &cfg.spawn.biomes {
        assert!(!ids.is_empty(), "spawn biome '{biome}' has no species");
        for id in ids {
            assert!(
                cfg.species(id).is_some(),
                "spawn biome '{biome}' lists unknown species '{id}'"
            );
        }
    }
}

#[test]
fn v10_d4_new_species_spawn_in_taiga_snow_and_forest() {
    let cfg = config();
    for biome in ["taiga", "snow", "forest"] {
        let ids = cfg
            .spawn
            .biomes
            .get(biome)
            .unwrap_or_else(|| panic!("spawn biome '{biome}' exists"));
        for id in NEW_SPECIES {
            assert!(
                ids.iter().any(|s| s == id),
                "'{id}' must spawn in '{biome}'"
            );
        }
    }
    let forest = cfg.spawn.biomes.get("forest").expect("forest spawns");
    assert!(
        forest.iter().any(|s| s == "wolf"),
        "old species keep their biomes"
    );
}

#[test]
fn v10_d4_spawn_spot_picks_only_species_of_that_biome() {
    let cfg = config();
    let physics = PhysicsWorld::new();
    let mut rng = AnimalRng::new(7);
    for (biome, listed) in &cfg.spawn.biomes {
        let mut picked = 0;
        for _ in 0..10 {
            if let Some((id, feet)) = pick_spawn_spot(
                Vec3::ZERO,
                Vec3::NEG_Z,
                &cfg,
                biome,
                &mut rng,
                &physics,
                |_| false,
            ) {
                assert!(
                    listed.contains(&id),
                    "biome '{biome}' spawned unlisted species '{id}'"
                );
                assert!(feet.is_finite(), "spawn point is finite");
                picked += 1;
            }
        }
        assert!(picked > 0, "biome '{biome}' never spawned any animal");
    }
    let unknown = pick_spawn_spot(
        Vec3::ZERO,
        Vec3::NEG_Z,
        &cfg,
        "no_such_biome",
        &mut rng,
        &physics,
        |_| false,
    );
    assert!(unknown.is_none(), "an unknown biome spawns nothing");
}

#[test]
fn v10_d4_herd_plan_stays_inside_each_species_herd_size() {
    let cfg = config();
    let physics = PhysicsWorld::new();
    for (id, sp) in &cfg.species {
        let spots = plan_herd(
            id,
            Vec3::ZERO,
            99,
            sp,
            &mut AnimalRng::new(3),
            &physics,
            |_| false,
        );
        assert!(
            spots.len() >= sp.herd[0] && spots.len() <= sp.herd[1],
            "'{id}' herd {} is outside {:?}",
            spots.len(),
            sp.herd
        );
        for (_, model) in &spots {
            assert!(
                model == &sp.model || sp.buck_model.as_deref() == Some(model.as_str()),
                "'{id}' planned an unknown model '{model}'"
            );
        }
    }
}

#[test]
fn v10_d4_new_species_traits_match_their_role() {
    let cfg = config();
    let bear = cfg.species("bear").expect("bear");
    assert!(bear.danger, "bear is dangerous");
    assert!(
        bear.territory.is_some_and(|t| t > 0.0),
        "bear is territorial"
    );
    assert!(
        bear.health >= 300.0 && bear.attack_damage >= 40.0,
        "bear is very strong"
    );
    assert!(bear.run_speed <= 7.0, "bear is slow");

    let cougar = cfg.species("cougar").expect("cougar");
    assert!(cougar.danger && cougar.stalk, "cougar stalks");
    assert!(
        cougar.pounce_range > 0.0 && cougar.charge_speed > cougar.walk_speed,
        "cougar pounces fast"
    );

    let moose = cfg.species("moose").expect("moose");
    assert!(moose.danger && moose.charge_speed >= 10.0, "moose charges");
    assert!(moose.health >= 200.0, "moose is big");

    let fox = cfg.species("fox").expect("fox");
    assert!(!fox.danger, "fox is prey");
    assert!(fox.flees_zombies, "fox flees");
    assert_eq!(fox.scale, 1.0, "fox uses its own real-size model");
    assert!(fox.meat <= 1 && fox.hide <= 1, "fox gives little");
}

#[test]
fn v10_d4_every_species_has_a_real_model_and_a_positive_scale() {
    let cfg = config();
    let dir = paths::repo_path("assets/models/animals");
    for (id, sp) in &cfg.species {
        assert!(sp.scale > 0.0, "'{id}' scale must be positive");
        for model in std::iter::once(&sp.model).chain(sp.buck_model.iter()) {
            assert!(
                dir.join(format!("{model}.glb")).exists(),
                "'{id}' model '{model}' is missing from assets/models/animals"
            );
        }
    }
}

#[test]
fn v10_d4_butcher_yields_of_the_new_species() {
    let cfg = config();
    let roll = |id: &str, buck: bool| {
        let sp = cfg.species(id).expect("species");
        AnimalLoot::roll(sp, buck, 0)
    };
    let bear = roll("bear", false);
    assert!(
        bear.contains(&("raw_meat".to_string(), 8)),
        "bear gives 8 meat: {bear:?}"
    );
    assert!(
        bear.contains(&("hide".to_string(), 2)),
        "bear gives 2 hide: {bear:?}"
    );
    let fox = roll("fox", false);
    assert!(
        fox.contains(&("raw_meat".to_string(), 1)),
        "fox gives 1 meat: {fox:?}"
    );

    // The moose is always the antlered model, so butchering it gives antlers.
    let mut animals = Animals::new(cfg.clone(), 11);
    let id = animals
        .spawn_at("moose", Vec3::ZERO, None, None)
        .expect("spawn moose");
    assert!(
        animals.list.iter().find(|a| a.id == id).unwrap().is_buck(),
        "moose spawns as the antlered model"
    );
    animals.hit(id, game_core::damage::DamageInfo::new(1000.0), Vec3::ZERO);
    let mut bag = game_core::items::Inventory::new();
    animals.butcher(id, &mut bag);
    assert_eq!(bag.count("raw_meat"), 10, "moose gives 10 meat");
    assert_eq!(bag.count("antler"), 2, "moose gives 2 antlers");
}

#[test]
fn v10_d4_new_species_clips_resolve_in_their_reused_models() {
    let cfg = config();
    for id in NEW_SPECIES {
        let sp = cfg.species(id).expect("species");
        let clips = model_clips(&sp.model);
        let has = |n: &str| clips.iter().any(|c| c == n);
        for wanted in [
            "idle", "graze", "walk", "run", "charge", "alert", "attack", "die",
        ] {
            let got = resolve_clip(wanted, &sp.clip_fallbacks, has)
                .unwrap_or_else(|| panic!("'{id}' has no clip for '{wanted}'"));
            assert!(
                has(got),
                "'{id}': '{wanted}' resolves to '{got}', which '{}' does not have",
                sp.model
            );
        }
    }
}

/// Clip names stored in a model GLB's JSON chunk.
fn model_clips(model: &str) -> Vec<String> {
    let path = paths::repo_path(&format!("assets/models/animals/{model}.glb"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let len = u32::from_le_bytes(bytes[12..16].try_into().expect("4 bytes")) as usize;
    let json: serde_json::Value =
        serde_json::from_slice(&bytes[20..20 + len]).expect("glb json chunk");
    json["animations"]
        .as_array()
        .expect("animations array")
        .iter()
        .filter_map(|a| a["name"].as_str().map(String::from))
        .collect()
}

#[test]
fn v10_d4_bear_hunts_only_inside_its_territory() {
    let cfg = config();
    let b = cfg.behaviour.clone();
    let bear = cfg.species("bear").expect("bear").clone();
    let mut ai = AnimalAI::new(&bear, 1);
    ai.reset(Vec3::ZERO);
    let animal = Vec3::ZERO;
    assert!(
        ai.hunting(animal, Some(Vec3::new(0.0, 0.0, 8.0)), &bear, &b),
        "bear hunts near home"
    );
    assert!(
        !ai.hunting(animal, Some(Vec3::new(0.0, 0.0, 40.0)), &bear, &b),
        "bear gives up far from home"
    );
}

#[test]
fn v10_d4_cougar_stalks_far_and_pounces_close() {
    let cfg = config();
    let b = cfg.behaviour.clone();
    let cougar = cfg.species("cougar").expect("cougar").clone();
    let mut ai = AnimalAI::new(&cougar, 2);
    ai.reset(Vec3::ZERO);
    ai.state = AnimalState::Charge;
    let player_at = |z: f32| Some((Vec3::new(0.0, 0.0, z), false, false, false, 0.0));
    let far = ai.think(0.1, Vec3::ZERO, 0.0, player_at(20.0), &cougar, &b);
    assert_eq!(far.locomotion, "walk", "cougar stalks from far away");
    let near = ai.think(0.1, Vec3::ZERO, 0.0, player_at(5.0), &cougar, &b);
    assert_eq!(near.locomotion, "charge", "cougar pounces when close");
}
