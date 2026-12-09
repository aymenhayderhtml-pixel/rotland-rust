use save::{
    BasePartSaveData, BaseSaveData, CampUpgradesSaveData, CampfireData, DeathRule,
    DifficultySaveData, DroppedItemData, InventorySaveData, PlayerSaveData, SaveFile, SavedSlot,
    SettlementsSaveData, Slots, StatsSaveData, TimeSaveData, UpgradeInProgressSaveData, Vec3Data,
    WalletSaveData, WeaponsSaveData, WorldSaveData, WorldStateSaveData, FORMAT_VERSION,
};

use super::TempDirGuard;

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
                tier: "scrap_wood".to_string(),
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
                tier: "plank".to_string(),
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
                tier: "scrap_wood".to_string(),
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
    assert_eq!(b.parts[1].tier, "plank");
    assert_eq!(b.parts[2].part, "wall_door");
    assert!(b.parts[2].door_open);
}
