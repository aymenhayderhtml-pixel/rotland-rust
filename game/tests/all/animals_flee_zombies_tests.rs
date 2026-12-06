//! R93: deer run from live zombies, wolf packs charge together, wolf data loads.
use game::animals::{flee_from_zombies, nearest_live_zombie, resolve_clip, AnimalAI, AnimalConfigData, AnimalState};
use glam::Vec3;

fn config() -> AnimalConfigData {
    AnimalConfigData::from_repo().expect("data/animals.json must load")
}

#[test]
fn r93_nearest_live_zombie_in_range() {
    let zombies = [
        (1, Vec3::new(0.0, 0.0, 10.0), false),
        (2, Vec3::new(0.0, 0.0, 6.0), false),
        (3, Vec3::new(0.0, 0.0, 30.0), false),
    ];
    assert_eq!(nearest_live_zombie(Vec3::ZERO, 20.0, &zombies), Some(Vec3::new(0.0, 0.0, 6.0)));
}

#[test]
fn r93_nearest_live_zombie_ignores_dead_and_far() {
    let zombies = [
        (1, Vec3::new(0.0, 0.0, 4.0), true),   // dead, close: ignored
        (2, Vec3::new(0.0, 0.0, 25.0), false), // alive, out of range
    ];
    assert_eq!(nearest_live_zombie(Vec3::ZERO, 20.0, &zombies), None);
}

#[test]
fn r93_deer_flees_from_zombie_without_player() {
    let c = config();
    let deer = c.species("deer").expect("deer species").clone();
    assert!(deer.flees_zombies, "deer has fleesZombies");
    assert_eq!(deer.zombie_sense_range, 20.0);

    let mut ai = AnimalAI::new(&deer, 7);
    let far = [(9u64, Vec3::new(0.0, 0.0, 30.0), false)];
    assert!(flee_from_zombies(&mut ai, Vec3::ZERO, &deer, &c.behaviour, &far).is_none());
    assert_eq!(ai.state, AnimalState::Calm);

    let near = [(9u64, Vec3::new(0.0, 0.0, 10.0), false)];
    let out = flee_from_zombies(&mut ai, Vec3::ZERO, &deer, &c.behaviour, &near);
    assert!(out.is_some(), "a zombie at 10 m starts the deer fleeing");
    assert!(matches!(ai.state, AnimalState::Alert | AnimalState::Flee));
}

#[test]
fn r93_wolf_pack_charges_together() {
    let c = config();
    let wolf = c.species("wolf").expect("wolf species").clone();
    let mut pack: Vec<AnimalAI> = (0..3).map(|i| AnimalAI::new(&wolf, 100 + i)).collect();

    // One wolf sees the player and charges; its alarm goes to the herd like the step-4 broadcast.
    let player = Vec3::new(0.0, 0.0, 12.0);
    let out = pack[0].react(player, false, &wolf, &c.behaviour).expect("first wolf charges");
    let alarm = out.herd_alarm.expect("a pack wolf alerts its herd");
    for wolf_ai in pack.iter_mut().skip(1) {
        wolf_ai.react(alarm, true, &wolf, &c.behaviour);
    }
    for wolf_ai in &pack {
        assert_ne!(wolf_ai.state, AnimalState::Calm, "every wolf in the pack leaves Calm");
    }
}

#[test]
fn r93_wolf_species_loads() {
    let c = config();
    let w = c.species("wolf").expect("wolf species");
    assert_eq!(w.model, "dog_dark");
    assert!(w.buck_model.is_none());
    assert_eq!(w.health, 70.0);
    assert_eq!(w.body_radius, 0.4);
    assert_eq!(w.body_height, 0.95);
    assert_eq!(w.walk_speed, 1.5);
    assert_eq!(w.run_speed, 9.0);
    assert_eq!(w.detect_range, 30.0);
    assert_eq!(w.herd, vec![3, 4]);
    assert!(w.pack_hunt);
    assert!(w.danger);
    assert_eq!(w.charge_speed, 8.0);
    assert_eq!(w.attack_range, 1.8);
    assert_eq!(w.attack_damage, 12.0);
    assert_eq!(w.attack_cooldown, 1.2);
    assert_eq!(w.attack_knockback, 4.0);
    assert_eq!(w.xp, 40);
    assert_eq!(w.meat, 3);
    assert_eq!(w.hide, 1);
    assert!(w.alert_sound.is_none() && w.attack_sound.is_none(), "wolves have no sounds");
    for biome in ["forest", "mountains"] {
        let list = c.spawn.biomes.get(biome).expect("biome list");
        assert!(list.iter().any(|s| s == "wolf"), "{biome} spawns wolves");
    }
}

/// Clip names stored in the GLB's JSON chunk (the model the wolf uses).
fn dog_dark_clips() -> Vec<String> {
    let path = paths::repo_path("assets/models/animals/dog_dark.glb");
    let bytes = std::fs::read(&path).expect("dog_dark.glb exists");
    let len = u32::from_le_bytes(bytes[12..16].try_into().expect("4 bytes")) as usize;
    let json: serde_json::Value = serde_json::from_slice(&bytes[20..20 + len]).expect("glb json chunk");
    json["animations"]
        .as_array()
        .expect("animations array")
        .iter()
        .filter_map(|a| a["name"].as_str().map(String::from))
        .collect()
}

#[test]
fn r93_wolf_clips_resolve_in_dog_dark() {
    let clips = dog_dark_clips();
    let c = config();
    let wolf = c.species("wolf").expect("wolf species");
    let has = |n: &str| clips.iter().any(|c| c == n);
    for wanted in ["idle", "walk", "run", "charge", "attack", "die", "alert"] {
        let got = resolve_clip(wanted, &wolf.clip_fallbacks, has).expect("a wolf clip resolves");
        assert!(has(got), "{wanted} resolves to {got}, which dog_dark does not have");
    }
    // Charge and attack must move the wolf (run); alert stays still (idle).
    assert_eq!(resolve_clip("charge", &wolf.clip_fallbacks, has), Some("run"));
    assert_eq!(resolve_clip("attack", &wolf.clip_fallbacks, has), Some("run"));
    assert_eq!(resolve_clip("alert", &wolf.clip_fallbacks, has), Some("idle"));
}
