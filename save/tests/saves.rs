#![allow(clippy::field_reassign_with_default)]
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use save::{
    godot_save_dir, import_godot_from, BasePartSaveData, BaseSaveData, CampUpgradesSaveData,
    CampfireData, DeathRule, DifficultySaveData, DroppedItemData, InventorySaveData, PlayerSaveData,
    SaveError, SaveFile, SavedSlot, SettlementsSaveData, SlotState, Slots, StatsSaveData,
    TimeSaveData, UpgradeInProgressSaveData, Vec3Data, WalletSaveData, WeaponsSaveData,
    WorldSaveData, WorldStateSaveData, FORMAT_VERSION,
};

static TEST_DIR_COUNTER: AtomicU64 = AtomicU64::new(1);

struct TempDirGuard {
    path: PathBuf,
}

impl TempDirGuard {
    fn new(name: &str) -> Self {
        let count = TEST_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path = std::env::temp_dir().join(format!("rotland_save_test_{name}_{stamp}_{count}"));
        std::fs::create_dir_all(&path).expect("failed to create temp test directory");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[test]
fn round_trip_save_file() {
    let temp = TempDirGuard::new("roundtrip");
    let slots = Slots::new(temp.path());

    let mut save = SaveFile::new_populated(42);
    save.saved_at_utc = "2026-11-16T10:00:00Z".to_string();

    let mut player = PlayerSaveData::default();
    player.position = Vec3Data::new(10.0, 1.5, -20.0);
    player.body_yaw = 1.25;
    player.camera_yaw = 2.5;
    player.camera_pitch = -0.15;
    player.health = 75.0;
    player.spawn = Vec3Data::new(0.0, 1.0, 0.0);
    save.systems.player = Some(player);

    let mut stats = StatsSaveData::default();
    stats.kills.insert("walker".to_string(), 5);
    stats.headshots = 3;
    stats.deaths = 1;
    stats.highest_day = 2;
    stats.play_time = 450.0;
    stats.distance = 800.0;
    save.systems.stats = Some(stats);

    let mut inventory = InventorySaveData::default();
    inventory.stacks.push(SavedSlot::new(0, "baseball_bat", 1));
    inventory.stacks.push(SavedSlot::new(1, "canned_beans", 4));
    save.systems.inventory = Some(inventory);

    save.systems.time = Some(TimeSaveData::new(14.0, 2));
    save.systems.world = Some(WorldSaveData::new(42));

    let mut worldstate = WorldStateSaveData::default();
    worldstate.looted.push("crate_0_0".to_string());
    worldstate.dropped.insert(
        "0_0".to_string(),
        vec![DroppedItemData::new("apple", 2, 1.0, 0.5, 2.0)],
    );
    worldstate.fallen_trees.push("tree_0_0_1".to_string());
    worldstate
        .campfires
        .insert("0_0".to_string(), vec![CampfireData::new(5.0, 0.5, 5.0, 4.0)]);
    worldstate.visited_pois.push("cabin_1".to_string());
    save.systems.worldstate = Some(worldstate);

    save.systems.difficulty = Some(DifficultySaveData::new(1.0, 1.0, 1.0, DeathRule::LoseAll));
    save.systems.wallet = Some(WalletSaveData::new(80));

    // Add extra system (like Godot's dogs or camp)
    save.systems.extra.insert(
        "camp".to_string(),
        serde_json::json!({ "level": 2, "tents": 3 }),
    );

    // Write to slot 1
    slots.write(1, &save).expect("failed to write slot 1");

    // Read back
    let loaded = slots.read(1).expect("failed to read slot 1 back");

    let mut compared = 0;

    assert_eq!(loaded.version, FORMAT_VERSION);
    compared += 1;
    assert_eq!(loaded.saved_at_utc, "2026-11-16T10:00:00Z");
    compared += 1;

    let p = loaded.systems.player.as_ref().expect("player missing");
    assert_eq!(p.position, Vec3Data::new(10.0, 1.5, -20.0));
    compared += 1;
    assert_eq!(p.body_yaw, 1.25);
    compared += 1;
    assert_eq!(p.camera_yaw, 2.5);
    compared += 1;
    assert_eq!(p.camera_pitch, -0.15);
    compared += 1;
    assert_eq!(p.health, 75.0);
    compared += 1;
    assert_eq!(p.spawn, Vec3Data::new(0.0, 1.0, 0.0));
    compared += 1;

    let s = loaded.systems.stats.as_ref().expect("stats missing");
    assert_eq!(s.kills.get("walker").copied(), Some(5));
    compared += 1;
    assert_eq!(s.headshots, 3);
    compared += 1;
    assert_eq!(s.deaths, 1);
    compared += 1;
    assert_eq!(s.highest_day, 2);
    compared += 1;
    assert_eq!(s.play_time, 450.0);
    compared += 1;
    assert_eq!(s.distance, 800.0);
    compared += 1;

    let inv = loaded.systems.inventory.as_ref().expect("inventory missing");
    assert_eq!(inv.stacks.len(), 2);
    compared += 1;
    assert_eq!(inv.stacks[0], SavedSlot::new(0, "baseball_bat", 1));
    compared += 1;
    assert_eq!(inv.stacks[1], SavedSlot::new(1, "canned_beans", 4));
    compared += 1;

    let t = loaded.systems.time.as_ref().expect("time missing");
    assert_eq!(t.hour, 14.0);
    compared += 1;
    assert_eq!(t.day, 2);
    compared += 1;

    let w = loaded.systems.world.as_ref().expect("world missing");
    assert_eq!(w.seed, 42);
    compared += 1;

    let ws = loaded.systems.worldstate.as_ref().expect("worldstate missing");
    assert_eq!(ws.looted, vec!["crate_0_0".to_string()]);
    compared += 1;
    assert_eq!(ws.dropped.get("0_0").unwrap().len(), 1);
    compared += 1;
    assert_eq!(ws.fallen_trees, vec!["tree_0_0_1".to_string()]);
    compared += 1;
    assert_eq!(ws.campfires.get("0_0").unwrap().len(), 1);
    compared += 1;
    assert_eq!(ws.visited_pois, vec!["cabin_1".to_string()]);
    compared += 1;

    let diff = loaded.systems.difficulty.as_ref().expect("difficulty missing");
    assert_eq!(diff.label(), "Normal");
    compared += 1;

    let wal = loaded.systems.wallet.as_ref().expect("wallet missing");
    assert_eq!(wal.dollars, 80);
    compared += 1;

    let extra_camp = loaded.systems.extra.get("camp").expect("extra camp missing");
    assert_eq!(extra_camp["level"], 2);
    compared += 1;
    assert_eq!(extra_camp["tents"], 3);
    compared += 1;

    assert!(compared > 0, "comparison test compared 0 items");
    assert_eq!(compared, 29);
}

#[test]
fn slot_info_empty_damaged_filled() {
    let temp = TempDirGuard::new("slot_info");
    let slots = Slots::new(temp.path());

    let mut compared = 0;

    // Slot 1: does not exist -> Empty
    let info1 = slots.info(1);
    assert_eq!(info1.slot, 1);
    compared += 1;
    assert_eq!(info1.state, SlotState::Empty);
    compared += 1;
    assert_eq!(info1.seed, 0);
    compared += 1;
    assert_eq!(info1.day, 0);
    compared += 1;
    assert_eq!(info1.play_time_s, 0.0);
    compared += 1;
    assert_eq!(info1.difficulty, "");
    compared += 1;
    assert_eq!(info1.saved_at, "");
    compared += 1;

    // Slot 2: invalid JSON -> Damaged
    std::fs::write(slots.path_for(2).unwrap(), "not a json file").unwrap();
    let info2 = slots.info(2);
    assert_eq!(info2.slot, 2);
    compared += 1;
    assert_eq!(info2.state, SlotState::Damaged);
    compared += 1;
    assert_eq!(info2.seed, 0);
    compared += 1;
    assert_eq!(info2.day, 0);
    compared += 1;
    assert_eq!(info2.play_time_s, 0.0);
    compared += 1;
    assert_eq!(info2.difficulty, "");
    compared += 1;
    assert_eq!(info2.saved_at, "");
    compared += 1;

    // Slot 3: valid save file -> Filled
    let mut save3 = SaveFile::new();
    save3.saved_at_utc = "2026-11-16T09:30:00Z".to_string();
    save3.systems.world = Some(WorldSaveData::new(777));
    let mut stats3 = StatsSaveData::default();
    stats3.highest_day = 5;
    stats3.play_time = 1800.5;
    save3.systems.stats = Some(stats3);
    save3.systems.difficulty = Some(DifficultySaveData::new(0.5, 1.5, 0.5, DeathRule::KeepAll));
    slots.write(3, &save3).unwrap();

    let info3 = slots.info(3);
    assert_eq!(info3.slot, 3);
    compared += 1;
    assert_eq!(info3.state, SlotState::Filled);
    compared += 1;
    assert_eq!(info3.seed, 777);
    compared += 1;
    assert_eq!(info3.day, 5);
    compared += 1;
    assert_eq!(info3.play_time_s, 1800.5);
    compared += 1;
    assert_eq!(info3.difficulty, "Relaxed");
    compared += 1;
    assert_eq!(info3.saved_at, "2026-11-16T09:30:00Z");
    compared += 1;

    // Slot 4: out of bounds -> rejected
    assert!(matches!(slots.path_for(4), Err(SaveError::InvalidSlot(4))));
    let info4 = slots.info(4);
    assert_eq!(info4.state, SlotState::Damaged);
    compared += 1;

    assert!(compared > 0, "comparison test compared 0 items");
    assert_eq!(compared, 22);
}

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
fn guard_refuses_godot_and_default_folders() {
    let mut compared = 0;

    // Refuses godot_save_dir
    let godot_slots = Slots::new(godot_save_dir());
    let write_err = godot_slots.write(1, &SaveFile::default());
    assert!(matches!(write_err, Err(SaveError::ProtectedPath(_))));
    compared += 1;

    let delete_err = godot_slots.delete(1);
    assert!(matches!(delete_err, Err(SaveError::ProtectedPath(_))));
    compared += 1;

    // The real Rust folder guard is a unit test in src/slots.rs (cfg(test) does not reach integration tests)

    assert!(compared > 0, "comparison test compared 0 items");
    assert_eq!(compared, 2);
}

#[test]
fn import_godot_copies_by_reading_only() {
    let src_guard = TempDirGuard::new("sim_godot");
    let dest_guard = TempDirGuard::new("sim_rust");

    let src_slots = Slots::new(src_guard.path());
    let dest_slots = Slots::new(dest_guard.path());

    let mut original_save = SaveFile::new_populated(1001);
    original_save.saved_at_utc = "2026-11-16T15:00:00Z".to_string();
    original_save.systems.wallet = Some(WalletSaveData::new(350));

    // Write to simulated godot source directory
    src_slots.write(1, &original_save).unwrap();
    let src_bytes_before = std::fs::read(src_slots.path_for(1).unwrap()).unwrap();

    // Import into destination
    let imported = import_godot_from(1, src_guard.path(), &dest_slots).expect("import slot 1");

    let mut compared = 0;

    assert_eq!(imported.systems.world.unwrap().seed, 1001);
    compared += 1;
    assert_eq!(imported.systems.wallet.unwrap().dollars, 350);
    compared += 1;

    // Verify file exists in dest
    assert!(dest_slots.path_for(1).unwrap().is_file());
    compared += 1;

    let dest_loaded = dest_slots.read(1).expect("read dest slot 1");
    assert_eq!(dest_loaded.systems.world.unwrap().seed, 1001);
    compared += 1;
    assert_eq!(dest_loaded.systems.wallet.unwrap().dollars, 350);
    compared += 1;

    // Source was ONLY read: exactly identical bytes, still exists
    let src_bytes_after = std::fs::read(src_slots.path_for(1).unwrap()).unwrap();
    assert_eq!(src_bytes_before, src_bytes_after);
    compared += 1;

    assert!(compared > 0, "comparison test compared 0 items");
    assert_eq!(compared, 6);
}

#[test]
fn default_constructors_have_real_defaults() {
    let mut compared = 0;

    let player = PlayerSaveData::default();
    assert_eq!(player.health, 100.0);
    compared += 1;

    let time = TimeSaveData::default();
    assert_eq!(time.hour, 8.0);
    compared += 1;
    assert_eq!(time.day, 1);
    compared += 1;

    let stats = StatsSaveData::default();
    assert_eq!(stats.highest_day, 1);
    compared += 1;

    let diff = DifficultySaveData::default();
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

    let wallet = WalletSaveData::default();
    assert_eq!(wallet.dollars, 20);
    compared += 1;

    let campfire = CampfireData::new(0.0, 0.0, 0.0, 5.0);
    assert_eq!(campfire.hours, 5.0);
    compared += 1;

    let save = SaveFile::default();
    assert_eq!(save.version, 1);
    compared += 1;

    assert!(compared > 0, "comparison test compared 0 items");
    assert_eq!(compared, 12);
}

#[test]
fn roundtrip_dropped_items_across_chunks() {
    let temp = TempDirGuard::new("dropped_items");
    let slots = Slots::new(temp.path());

    let mut save = SaveFile::new_populated(123);
    let mut ws = WorldStateSaveData::default();
    ws.dropped.insert(
        "0_0".to_string(),
        vec![
            DroppedItemData::new("apple", 3, 5.0, 0.5, 12.0),
            DroppedItemData::new("canned_beans", 1, 10.0, 0.0, 20.0),
        ],
    );
    ws.dropped.insert(
        "1_2".to_string(),
        vec![DroppedItemData::new("bandage", 2, 70.0, 1.2, 135.0)],
    );
    save.systems.worldstate = Some(ws);

    slots.write(1, &save).expect("write slot 1 with dropped items");
    let loaded = slots.read(1).expect("read slot 1 back");

    let loaded_ws = loaded.systems.worldstate.expect("worldstate missing");
    let mut compared = 0;

    let chunk00 = loaded_ws.dropped.get("0_0").expect("chunk 0_0 missing");
    assert_eq!(chunk00.len(), 2);
    compared += 1;
    assert_eq!(chunk00[0].id, "apple");
    compared += 1;
    assert_eq!(chunk00[0].count, 3);
    compared += 1;
    assert_eq!(chunk00[0].x, 5.0);
    compared += 1;
    assert_eq!(chunk00[0].y, 0.5);
    compared += 1;
    assert_eq!(chunk00[0].z, 12.0);
    compared += 1;
    assert_eq!(chunk00[1].id, "canned_beans");
    compared += 1;
    assert_eq!(chunk00[1].count, 1);
    compared += 1;

    let chunk12 = loaded_ws.dropped.get("1_2").expect("chunk 1_2 missing");
    assert_eq!(chunk12.len(), 1);
    compared += 1;
    assert_eq!(chunk12[0].id, "bandage");
    compared += 1;
    assert_eq!(chunk12[0].count, 2);
    compared += 1;
    assert_eq!(chunk12[0].x, 70.0);
    compared += 1;
    assert_eq!(chunk12[0].y, 1.2);
    compared += 1;
    assert_eq!(chunk12[0].z, 135.0);
    compared += 1;

    assert!(compared > 0, "comparison test compared 0 items");
    assert_eq!(compared, 14);
}

#[test]
fn roundtrip_weapons_and_magazines() {
    let temp = TempDirGuard::new("weapons_mag");
    let slots = Slots::new(temp.path());

    let mut save = SaveFile::new_populated(456);
    let mut mags = std::collections::HashMap::new();
    mags.insert("pistol".to_string(), 12);
    mags.insert("shotgun".to_string(), 6);
    mags.insert("rifle".to_string(), 30);
    save.systems.weapons = Some(WeaponsSaveData {
        equipped: "pistol".to_string(),
        magazines: mags,
    });

    slots.write(2, &save).expect("write weapons save");
    let loaded = slots.read(2).expect("read weapons save");

    let mut compared = 0;
    let w = loaded.systems.weapons.expect("weapons system missing");
    assert_eq!(w.equipped, "pistol");
    compared += 1;
    assert_eq!(w.magazines.get("pistol").copied(), Some(12));
    compared += 1;
    assert_eq!(w.magazines.get("shotgun").copied(), Some(6));
    compared += 1;
    assert_eq!(w.magazines.get("rifle").copied(), Some(30));
    compared += 1;
    assert_eq!(w.magazines.get("nonexistent"), None);
    compared += 1;

    assert!(compared > 0, "comparison test compared 0 items");
    assert_eq!(compared, 5);
}

#[test]
fn roundtrip_settlements() {
    let temp = TempDirGuard::new("settlements");
    let slots = Slots::new(temp.path());

    let mut save = SaveFile::new_populated(789);
    save.systems.settlements = Some(SettlementsSaveData {
        visited: vec!["camp_main".to_string(), "north_outpost".to_string()],
        respawn: Some("north_outpost".to_string()),
        ..Default::default()
    });

    slots.write(3, &save).expect("write settlements save");
    let loaded = slots.read(3).expect("read settlements save");

    let mut compared = 0;
    let s = loaded.systems.settlements.expect("settlements system missing");
    assert_eq!(s.visited, vec!["camp_main".to_string(), "north_outpost".to_string()]);
    compared += 1;
    assert_eq!(s.respawn, Some("north_outpost".to_string()));
    compared += 1;

    assert!(compared > 0, "comparison test compared 0 items");
    assert_eq!(compared, 2);
}

#[test]
fn roundtrip_camp_upgrades() {
    let temp = TempDirGuard::new("camp_upgrades");
    let slots = Slots::new(temp.path());

    let mut save = SaveFile::new_populated(789);
    save.systems.settlements = Some(SettlementsSaveData {
        visited: vec!["camp_main".to_string()],
        respawn: Some("camp_main".to_string()),
        camp_upgrades: CampUpgradesSaveData {
            walls_level: 2,
            guards_level: 1,
            workshop_level: 3,
            traders_level: 4,
            gunsmith_level: 2,
            in_progress: Some(UpgradeInProgressSaveData {
                line: "walls".to_string(),
                target_level: 3,
                hours_left: 6.5,
            }),
            wall_hp: 400.0,
        },
    });

    slots.write(2, &save).expect("write camp_upgrades save");
    let loaded = slots.read(2).expect("read camp_upgrades save");

    let s = loaded.systems.settlements.expect("settlements system missing");
    assert_eq!(s.camp_upgrades.walls_level, 2);
    assert_eq!(s.camp_upgrades.guards_level, 1);
    assert_eq!(s.camp_upgrades.workshop_level, 3);
    assert_eq!(s.camp_upgrades.traders_level, 4);
    assert_eq!(s.camp_upgrades.gunsmith_level, 2);
    let prog = s.camp_upgrades.in_progress.expect("in_progress missing");
    assert_eq!(prog.line, "walls");
    assert_eq!(prog.target_level, 3);
    assert_eq!(prog.hours_left, 6.5);
    assert_eq!(s.camp_upgrades.wall_hp, 400.0);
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
fn slot_4_and_out_of_bounds_slots_rejected() {
    let temp = TempDirGuard::new("slot_rejection");
    let slots = Slots::new(temp.path());

    let mut compared = 0;

    for invalid_slot in [0, 4, 5, 99] {
        assert!(matches!(slots.path_for(invalid_slot), Err(SaveError::InvalidSlot(s)) if s == invalid_slot));
        compared += 1;
        assert!(matches!(slots.read(invalid_slot), Err(SaveError::InvalidSlot(s)) if s == invalid_slot));
        compared += 1;
        assert!(matches!(slots.write(invalid_slot, &SaveFile::default()), Err(SaveError::InvalidSlot(s)) if s == invalid_slot));
        compared += 1;
        assert!(matches!(slots.delete(invalid_slot), Err(SaveError::InvalidSlot(s)) if s == invalid_slot));
        compared += 1;
        assert_eq!(slots.info(invalid_slot).state, SlotState::Damaged);
        compared += 1;
    }

    assert!(compared > 0, "comparison test compared 0 items");
    assert_eq!(compared, 20);
}

#[test]
fn roundtrip_base_parts() {
    let temp = TempDirGuard::new("base_parts");
    let slots = Slots::new(temp.path());

    let mut save = SaveFile::new_populated(123);
    save.systems.base = Some(BaseSaveData {
        next_id: 4,
        parts: vec![
            BasePartSaveData {
                id: 1,
                part: "floor".to_string(),
                cell_x: 0,
                cell_z: 0,
                floor: 0,
                rot: 0,
                hp: 100.0,
                door_open: false,
                position: Vec3Data::new(0.0, 0.0, 0.0),
                yaw: 0.0,
                boards: 0,
            },
            BasePartSaveData {
                id: 2,
                part: "wall".to_string(),
                cell_x: 0,
                cell_z: 0,
                floor: 0,
                rot: 1,
                hp: 150.0,
                door_open: false,
                position: Vec3Data::new(1.0, 0.0, 0.0),
                yaw: -std::f32::consts::FRAC_PI_2,
                boards: 0,
            },
            BasePartSaveData {
                id: 3,
                part: "wall_door".to_string(),
                cell_x: 0,
                cell_z: 1,
                floor: 0,
                rot: 0,
                hp: 120.0,
                door_open: true,
                position: Vec3Data::new(0.0, 0.0, 1.0),
                yaw: 0.0,
                boards: 0,
            },
        ],
    });

    slots.write(1, &save).expect("write base save");
    let loaded = slots.read(1).expect("read base save");

    let b = loaded.systems.base.expect("base system missing");
    assert_eq!(b.next_id, 4);
    assert_eq!(b.parts.len(), 3);
    assert_eq!(b.parts[0].part, "floor");
    assert_eq!(b.parts[0].id, 1);
    assert_eq!(b.parts[1].part, "wall");
    assert_eq!(b.parts[1].rot, 1);
    assert_eq!(b.parts[2].part, "wall_door");
    assert!(b.parts[2].door_open);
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

const PRE_R46A_SAVE: &str = include_str!("fixtures/pre_r46a_save.json");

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

