use save::{
    godot_save_dir, import_godot_from, CampfireData, DeathRule, DifficultySaveData, PlayerSaveData,
    SaveError, SaveFile, SlotState, Slots, StatsSaveData, TimeSaveData, WalletSaveData,
    WorldSaveData,
};

use super::TempDirGuard;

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
