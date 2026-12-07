use save::{DeathRule, SaveFile, SavedSlot, Slots, Vec3Data, FORMAT_VERSION};

use super::{TempDirGuard, PRE_R46A_SAVE};

#[test]
fn fixture_parses_and_preserves_unknown_systems() {
    let repo_fixture = paths::repo_path("save/tests/fixtures/godot_save.json");
    let content = std::fs::read_to_string(&repo_fixture).expect("read fixture via repo_path");

    let save = SaveFile::from_json_str(&content).expect("parse fixture");

    let mut compared = 0;

    assert_eq!(save.version, 1);
    compared += 1;
    assert_eq!(save.saved_at_utc, "2026-11-16T12:34:56Z");
    compared += 1;

    let p = save.systems.player.as_ref().expect("player missing");
    assert_eq!(p.position, Vec3Data::new(12.5, 1.8, -45.0));
    compared += 1;
    assert_eq!(p.body_yaw, 1.57);
    compared += 1;
    assert_eq!(p.camera_yaw, 2.5);
    compared += 1;
    assert_eq!(p.camera_pitch, -0.25);
    compared += 1;
    assert_eq!(p.health, 85.0);
    compared += 1;
    assert_eq!(p.spawn, Vec3Data::new(0.0, 1.0, 0.0));
    compared += 1;

    let s = save.systems.stats.as_ref().expect("stats missing");
    assert_eq!(s.kills.get("walker").copied(), Some(12));
    compared += 1;
    assert_eq!(s.kills.get("runner").copied(), Some(3));
    compared += 1;
    assert_eq!(s.headshots, 7);
    compared += 1;
    assert_eq!(s.deaths, 1);
    compared += 1;
    assert_eq!(s.highest_day, 4);
    compared += 1;
    assert_eq!(s.play_time, 3600.5);
    compared += 1;
    assert_eq!(s.distance, 2450.0);
    compared += 1;

    let inv = save.systems.inventory.as_ref().expect("inventory missing");
    assert_eq!(inv.stacks.len(), 5);
    compared += 1;
    assert_eq!(inv.stacks[0], SavedSlot::new(0, "baseball_bat", 1));
    compared += 1;
    assert_eq!(inv.stacks[1], SavedSlot::new(1, "pistol", 1));
    compared += 1;
    assert_eq!(inv.stacks[2], SavedSlot::new(2, "canned_beans", 3));
    compared += 1;
    assert_eq!(inv.stacks[3], SavedSlot::new(5, "flashlight", 1));
    compared += 1;
    assert_eq!(inv.stacks[4], SavedSlot::new(8, "bandage", 2));
    compared += 1;

    let t = save.systems.time.as_ref().expect("time missing");
    assert_eq!(t.hour, 14.5);
    compared += 1;
    assert_eq!(t.day, 4);
    compared += 1;

    let w = save.systems.world.as_ref().expect("world missing");
    assert_eq!(w.seed, 123456789);
    compared += 1;

    let ws = save.systems.worldstate.as_ref().expect("worldstate missing");
    assert_eq!(ws.looted, vec!["crate_0_0_1", "crate_1_0_0"]);
    compared += 1;
    assert_eq!(ws.dropped.get("0_0").unwrap().len(), 1);
    compared += 1;
    assert_eq!(ws.dropped["0_0"][0].id, "canned_beans");
    compared += 1;
    assert_eq!(ws.dropped["0_0"][0].count, 1);
    compared += 1;
    assert_eq!(ws.dropped["0_0"][0].x, 10.0);
    compared += 1;
    assert_eq!(ws.fallen_trees, vec!["0_0_3"]);
    compared += 1;
    assert_eq!(ws.campfires.get("0_0").unwrap().len(), 1);
    compared += 1;
    assert_eq!(ws.campfires["0_0"][0].hours, 3.5);
    compared += 1;
    assert_eq!(ws.visited_pois, vec!["cabin_0_0"]);
    compared += 1;

    let diff = save.systems.difficulty.as_ref().expect("difficulty missing");
    assert_eq!(diff.zombies, 1.0);
    compared += 1;
    assert_eq!(diff.loot, 1.0);
    compared += 1;
    assert_eq!(diff.damage, 1.0);
    compared += 1;
    assert_eq!(diff.death, DeathRule::LoseAll);
    compared += 1;
    assert_eq!(diff.label(), "Normal");
    compared += 1;

    let wal = save.systems.wallet.as_ref().expect("wallet missing");
    assert_eq!(wal.dollars, 150);
    compared += 1;

    // Unknown systems must be captured in extra
    let dogs = save.systems.extra.get("dogs").expect("dogs in extra");
    assert_eq!(dogs["level"], 2);
    compared += 1;
    let farm = save.systems.extra.get("farm").expect("farm in extra");
    assert_eq!(farm["plots"][0]["crop"], "potato");
    compared += 1;

    // Round-trip through a temp folder slot
    let temp = TempDirGuard::new("fixture_roundtrip");
    let slots = Slots::new(temp.path());
    slots.write(1, &save).expect("write fixture save to slot 1");
    let loaded = slots.read(1).expect("read fixture save from slot 1");

    assert_eq!(loaded.systems.extra.get("dogs"), Some(dogs));
    compared += 1;
    assert_eq!(loaded.systems.extra.get("farm"), Some(farm));
    compared += 1;

    assert!(compared > 0, "comparison test compared 0 items");
    assert_eq!(compared, 43);
}

#[test]
fn old_save_loads_default_camp_upgrades() {
    let json = r#"{
        "version": 1,
        "savedAtUtc": "2026-11-21T00:00:00Z",
        "systems": {
            "settlements": {
                "visited": ["camp_main"],
                "respawn": "camp_main"
            }
        }
    }"#;

    let save: SaveFile = serde_json::from_str(json).expect("deserialize old save");
    let s = save.systems.settlements.expect("settlements missing");
    assert_eq!(s.camp_upgrades.walls_level, 0);
    assert_eq!(s.camp_upgrades.guards_level, 0);
    assert_eq!(s.camp_upgrades.workshop_level, 0);
    assert_eq!(s.camp_upgrades.traders_level, 0);
    assert!(s.camp_upgrades.in_progress.is_none());
    assert_eq!(s.camp_upgrades.wall_hp, 0.0);
}

#[test]
fn old_save_loads_without_base_parts() {
    let json = r#"{
        "version": 1,
        "savedAtUtc": "2026-11-21T00:00:00Z",
        "systems": {
            "player": {
                "health": 100.0
            }
        }
    }"#;

    let save: SaveFile = serde_json::from_str(json).expect("deserialize old save");
    assert!(save.systems.base.is_none() || save.systems.base.unwrap().parts.is_empty());
}

#[test]
fn pre_r46a_save_loads() {
    assert_eq!(FORMAT_VERSION, 1, "R46a adds no save key, so the format stays at 1");
    let save = SaveFile::from_json_str(PRE_R46A_SAVE).expect("pre-R46a save must load");
    assert_eq!(save.version, 1);
    let ws = save.systems.worldstate.as_ref().expect("worldstate present");
    assert!(ws.looted.iter().any(|c| c == "crate_0_0_1"));
    assert_eq!(
        save.systems.extra.get("metro_radio"),
        Some(&serde_json::json!({ "used": true }))
    );
    assert!(save.systems.extra.contains_key("metro_safehouse"));
}

#[test]
fn pre_r46a_save_round_trips() {
    let first = SaveFile::from_json_str(PRE_R46A_SAVE).expect("load");
    let text = first.to_json_pretty().expect("write");
    let second = SaveFile::from_json_str(&text).expect("reload");
    assert_eq!(
        first.systems.worldstate.as_ref().map(|w| &w.looted),
        second.systems.worldstate.as_ref().map(|w| &w.looted)
    );
    assert_eq!(first.systems.extra, second.systems.extra);
    assert!(!second.systems.extra.keys().any(|k| k.contains("subway")));
}

#[test]
fn subway_looted_crates_survive_a_save() {
    let mut save = SaveFile::from_json_str(PRE_R46A_SAVE).expect("load");
    save.systems
        .worldstate
        .as_mut()
        .expect("worldstate present")
        .looted
        .push("subway_centre_hall_1".to_string());
    let text = save.to_json_pretty().expect("write");
    let back = SaveFile::from_json_str(&text).expect("reload");
    let looted = &back.systems.worldstate.expect("worldstate present").looted;
    assert!(looted.iter().any(|c| c == "subway_centre_hall_1"));
}
