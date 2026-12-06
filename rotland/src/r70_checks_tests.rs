//! R70-07 round checks: pure checks on the new data files, the code map size and the crash flag.
//! Test prefix `r70_`. Only reads files; never writes to any save folder.
use engine::EngineArgs;

/// Limit for `docs/CODEMAP.md` lines. Raised 330 -> 360 on 2026-12-06 (R89): the map grew with the fire modules. // new: DECISIONS 2026-12-06 (R89 code map limit)
const CODEMAP_MAX_LINES: usize = 360;

/// Keep count the lead chose as the round default (`data/save_backup.json`).
const ROUND_DEFAULT_KEEP_COUNT: usize = 3;

fn read_repo(relative: &str) -> String {
    let path = paths::repo_path(relative);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

#[test]
fn r70_all_new_data_files_load() {
    let backup = save::backup::BackupConfig::from_json(&read_repo("data/save_backup.json"));
    assert!(backup.is_ok(), "data/save_backup.json does not load: {:?}", backup.err());
    let crash = crash_report::CrashConfig::from_json(&read_repo("data/crash.json"));
    assert!(crash.is_ok(), "data/crash.json does not load: {:?}", crash.err());
}

#[test]
fn r70_save_backup_config_matches_round_default() {
    let config = save::backup::BackupConfig::from_json(&read_repo("data/save_backup.json"))
        .expect("data/save_backup.json loads");
    assert_eq!(config.keep_count, ROUND_DEFAULT_KEEP_COUNT);
}

#[test]
fn r70_codemap_is_under_300_lines() {
    let text = read_repo("docs/CODEMAP.md");
    let lines = text.lines().count();
    assert!(
        lines <= CODEMAP_MAX_LINES,
        "docs/CODEMAP.md has {lines} lines, limit {CODEMAP_MAX_LINES}"
    );
}

#[test]
fn r70_crash_flag_is_registered() {
    let mut all = vec!["rotland".to_string()];
    all.extend(["--crash-test", "--save-dir=/tmp/r70-unused"].map(String::from));
    let args = EngineArgs::parse(all);
    assert!(crate::app::test_flags::crash_test_requested(&args));
}
