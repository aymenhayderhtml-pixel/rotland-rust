//! Tests for save backups (`save/src/backup.rs`). Scratch folders live under the OS temp dir.

use std::path::{Path, PathBuf};

use crate::backup::{backup_path, BackupConfig};
use crate::file::SaveFile;
use crate::slots::{SlotState, Slots};

/// A fresh scratch folder for one test; removed by `Scratch::drop`.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("save_backup_{}_{}", std::process::id(), name));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create scratch dir");
        Self(dir)
    }
    fn slots(&self, keep: usize) -> Slots {
        Slots::new(&self.0).with_backups(keep)
    }
    fn main(&self) -> PathBuf {
        self.0.join("slot1.json")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A good save whose `day` (from the stats block) identifies the write.
/// A fixed timestamp keeps two builds of the same day equal (`PartialEq`).
fn save_with_day(day: i32) -> SaveFile {
    let mut save = SaveFile::new_populated(day);
    save.saved_at_utc = "2026-12-05T00:00:00Z".to_string();
    if let Some(stats) = save.systems.stats.as_mut() {
        stats.highest_day = day;
    }
    save
}

fn day_of(text: &str) -> Option<i32> {
    let save = SaveFile::from_json_str(text).ok()?;
    Some(save.systems.stats?.highest_day)
}

fn read_text(path: &Path) -> String {
    std::fs::read_to_string(path).expect("read file")
}

#[test]
fn save_backup_config_reads_keep_count() {
    let text = read_text(&paths::repo_path("data/save_backup.json"));
    let config = BackupConfig::from_json(&text).expect("parse data/save_backup.json");
    assert_eq!(config.keep_count, 3);
}

#[test]
fn save_backup_keeps_three_copies() {
    let scratch = Scratch::new("keeps_three");
    let slots = scratch.slots(3);
    for day in 1..=5 {
        slots.write(1, &save_with_day(day)).expect("write");
    }
    assert_eq!(day_of(&read_text(&backup_path(&scratch.main(), 1))), Some(4));
    assert_eq!(day_of(&read_text(&backup_path(&scratch.main(), 2))), Some(3));
    assert_eq!(day_of(&read_text(&backup_path(&scratch.main(), 3))), Some(2));
    assert!(!backup_path(&scratch.main(), 4).exists());
    assert_eq!(day_of(&read_text(&scratch.main())), Some(5));
}

#[test]
fn save_backup_never_rotates_a_broken_main() {
    let scratch = Scratch::new("never_rotates_broken");
    let slots = scratch.slots(3);
    slots.write(1, &save_with_day(1)).expect("write A");
    slots.write(1, &save_with_day(2)).expect("write B");
    // bak1 now holds A (the good save before B).
    let good_bak1 = read_text(&backup_path(&scratch.main(), 1));
    std::fs::write(scratch.main(), "{ not json").expect("corrupt main");
    slots.write(1, &save_with_day(3)).expect("write C");
    assert_eq!(read_text(&backup_path(&scratch.main(), 1)), good_bak1);
    assert_eq!(day_of(&read_text(&backup_path(&scratch.main(), 1))), Some(1));
    assert_eq!(day_of(&read_text(&scratch.main())), Some(3));
}

#[test]
fn save_backup_read_falls_back_to_newest_good_backup() {
    let scratch = Scratch::new("read_fallback");
    let slots = scratch.slots(3);
    for day in 1..=3 {
        slots.write(1, &save_with_day(day)).expect("write");
    }
    std::fs::write(scratch.main(), "{ not json").expect("corrupt main");
    let loaded = slots.read_with_source(1).expect("fallback read");
    assert_eq!(loaded.from_backup, Some(1));
    assert_eq!(loaded.file, save_with_day(2));
}

#[test]
fn save_backup_read_falls_back_when_main_missing() {
    let scratch = Scratch::new("read_missing_main");
    let slots = scratch.slots(3);
    slots.write(1, &save_with_day(1)).expect("write A");
    slots.write(1, &save_with_day(2)).expect("write B");
    std::fs::remove_file(scratch.main()).expect("remove main");
    let loaded = slots.read_with_source(1).expect("fallback read");
    assert_eq!(loaded.from_backup, Some(1));
}

#[test]
fn save_backup_no_good_file_is_an_error() {
    let scratch = Scratch::new("no_good_file");
    let slots = scratch.slots(3);
    std::fs::write(scratch.main(), "{ not json").expect("write broken main");
    assert!(slots.read_with_source(1).is_err());
}

#[test]
fn save_backup_keep_zero_writes_no_backups() {
    let scratch = Scratch::new("keep_zero");
    let slots = Slots::new(&scratch.0);
    for day in 1..=3 {
        slots.write(1, &save_with_day(day)).expect("write");
    }
    assert!(!backup_path(&scratch.main(), 1).exists());
}

#[test]
fn save_backup_old_save_loads_unchanged() {
    let scratch = Scratch::new("old_save");
    let text = read_text(&paths::repo_path("save/tests/fixtures/pre_r46a_save.json"));
    let expected = SaveFile::from_json_str(&text).expect("old fixture parses");
    std::fs::write(scratch.main(), &text).expect("copy fixture");
    let loaded = scratch.slots(3).read_with_source(1).expect("read old save");
    assert_eq!(loaded.from_backup, None);
    assert_eq!(loaded.file, expected);
}

#[test]
fn save_backup_delete_removes_backups() {
    let scratch = Scratch::new("delete");
    let slots = scratch.slots(3);
    for day in 1..=4 {
        slots.write(1, &save_with_day(day)).expect("write");
    }
    assert!(backup_path(&scratch.main(), 1).exists());
    slots.delete(1).expect("delete");
    assert!(!scratch.main().exists());
    for n in 1..=3 {
        assert!(!backup_path(&scratch.main(), n).exists());
    }
}

#[test]
fn save_backup_info_uses_backup_when_main_broken() {
    let scratch = Scratch::new("info_broken");
    let slots = scratch.slots(3);
    slots.write(1, &save_with_day(1)).expect("write A");
    slots.write(1, &save_with_day(2)).expect("write B");
    std::fs::write(scratch.main(), "{ not json").expect("corrupt main");
    assert_eq!(slots.info(1).state, SlotState::Filled);
}
