# R70-01: save backups (keep 3, fall back on a broken save)

Wave 1. Read first: `tasks/R70-common.md` (Verified facts: Saves; Shared names 01), `save/src/slots.rs` (`write` `:266`, `read` `:256`, `info` `:208`, `delete` `:291`), `save/src/file.rs` (`from_json_str` `:135`), `save/tests/saves.rs` (existing tests, do not break them), `save/tests/fixtures/pre_r46a_save.json` (an old-shape Rust save).

Test: save_backup_

Files: save/src/slots.rs, save/src/backup.rs (NEW), save/src/backup_tests.rs (NEW, `#[cfg(test)]`), data/save_backup.json (NEW), tasks/R70-01-save-backups.md

Lead-only lines (write them in Worker notes, add them only to run the gate, then revert): `save/src/lib.rs`: `pub mod backup;` and `#[cfg(test)] mod backup_tests;`.

## Goal
Keep the last 3 copies of each slot file. A broken or missing main file never overwrites a good backup, and loading falls back to the newest good backup with a log line (the caller logs; the save crate has no logger).

## Do
1. `data/save_backup.json` (NEW): `{ "keepCount": 3 }` with a comment-free JSON object. Used by `BackupConfig::from_json` (`save/src/backup.rs`).
2. `save/src/backup.rs` (NEW, under 150 lines, pure file logic):
   - `pub struct BackupConfig { pub keep_count: usize }` (serde `camelCase`), `pub fn from_json(text: &str) -> Result<Self, serde_json::Error>`.
   - `pub fn backup_path(main: &Path, n: usize) -> PathBuf`: `<main>.bak<n>` (e.g. `slot1.json.bak1`).
   - `pub fn rotate(main: &Path, keep: usize) -> std::io::Result<()>`: if `keep == 0` or `main` does not exist, do nothing. Otherwise delete `bak<keep>`, shift `bak<i>` to `bak<i+1>` for i from keep-1 down to 1, then COPY `main` to `bak1`. Never rename or delete `main`.
   - `pub fn newest_good(main: &Path, keep: usize, parses: impl Fn(&str) -> bool) -> Option<(usize, String)>`: returns the first of `bak1..bakN` whose text parses (`bak1` is newest). Pure enough to test.
   - `pub fn remove_all(main: &Path, keep: usize)`: removes every `bak<n>` (ignores missing files).
3. `save/src/slots.rs` edits (keep the file under 300 lines; if it grows past that, move the new code into `backup.rs`):
   - Add field `keep: usize` to `Slots` (default 0 in `Slots::new` and `Default`). `pub fn with_backups(self, keep: usize) -> Self`.
   - `write`: before the rename, if the CURRENT main file exists and `SaveFile::from_json_str` accepts its text, call `backup::rotate(&path, self.keep)`. A broken or missing main is NOT rotated. Then write tmp and rename as today. A failed rotate is ignored (write still proceeds), but returns no error.
   - `read` becomes `read_with_source` + drop the source: `pub struct LoadedSave { pub file: SaveFile, pub from_backup: Option<usize> }` and `pub fn read_with_source(&self, slot) -> Result<LoadedSave, SaveError>`. Order: main file if it exists and parses; else newest good backup (keep count from `self.keep`); else return the original error (`SlotNotFound` if no main and no backup; the parse error if main exists but is broken and no backup is good).
   - `read(slot)` keeps its signature and returns `read_with_source(slot).map(|l| l.file)`.
   - `info(slot)`: if the main file is missing or broken, use the newest good backup for the summary (state `Filled`), else today's behaviour.
   - `delete`: also remove the backups (`backup::remove_all`) and the `.tmp`.
   - The guard (`check_guard`) runs on the main path before any backup write.
4. `save/src/backup_tests.rs` (NEW): tests below. Scratch folder: `std::env::temp_dir().join(format!("save_backup_{}_{}", std::process::id(), <test name>))`, removed at the end. Never use the default base dir.

## Tests (prefix `save_backup_`)
- `save_backup_config_reads_keep_count`: `BackupConfig::from_json` on the real `data/save_backup.json` (use `paths::repo_path`, a dev-dependency) gives 3.
- `save_backup_keeps_three_copies`: five good writes (distinct `seed` or `day` values) with `with_backups(3)`: `bak1..bak3` hold writes 4, 3, 2; `bak4` does not exist.
- `save_backup_never_rotates_a_broken_main`: good write A, good write B, corrupt the main file with `{ not json`, write C. `bak1` still holds B (not the broken text); main holds C.
- `save_backup_read_falls_back_to_newest_good_backup`: corrupt main, `read_with_source` gives `from_backup == Some(1)` and the B contents.
- `save_backup_read_falls_back_when_main_missing`: delete main, read gives `Some(1)`.
- `save_backup_no_good_file_is_an_error`: main broken and no backups: `read_with_source` is `Err`.
- `save_backup_keep_zero_writes_no_backups`: `Slots::new(dir)` (no `with_backups`) writes 3 times and creates no `.bak` file.
- `save_backup_old_save_loads_unchanged`: `save/tests/fixtures/pre_r46a_save.json` (an old Rust save; check it parses first) copied into a scratch slot 1 file, `read_with_source` gives `from_backup == None` and the same `SaveFile` as `SaveFile::from_json_str` on that text.
- `save_backup_delete_removes_backups`: after writes with backups, `delete(1)` removes main and every `.bak`.
- `save_backup_info_uses_backup_when_main_broken`: `info(1).state == SlotState::Filled` after corrupting main.

## Do not
- Do not change the save file format or the keys inside `systems.extra`. No new save key.
- Do not change `save/tests/saves.rs` (existing tests must pass unchanged).
- Do not touch rotland code (the wiring is 06). Do not add a `log` dependency.
- No number in Rust without a tag: `0`, `1` are fine; `3` never appears in Rust (it comes from the JSON).

## Worker notes
- Files changed: `save/src/backup.rs` (NEW: `BackupConfig`, `backup_path`, `rotate`, `rotate_if_good`, `newest_good`, `remove_all`, `LoadedSave`, and `impl Slots` with `with_backups` and `read_with_source`), `save/src/backup_tests.rs` (NEW, 11 tests), `save/src/slots.rs` (field `pub(crate) keep`, `write` calls `backup::rotate_if_good` before the tmp write, `read` delegates to `read_with_source`, `info` uses `read_with_source`, `delete` calls `backup::remove_all`), `data/save_backup.json` (NEW).
- Lead lines (apply to `save/src/lib.rs`, the helper reverted them): `pub mod backup;` and `#[cfg(test)] mod backup_tests;`, both before `pub mod error;`. Without these the crate does not compile (slots.rs uses `crate::backup`).
- Result: full gate run with the two lib.rs lines present: clippy PASS, tests PASS (2866 passed, 10 of them `save_backup_`), numbers PASS, unused PASS. The only failing check is scope, for two reasons: (a) `save/src/lib.rs` (the shared lines, expected); (b) `save/src/backup_tests.rs` is flagged because main's `Files:` line reads `save/src/backup_tests.rs (NEW, \`#[cfg(test)]\`)` and the comma splits it. Lead: change that entry on main to `save/src/backup_tests.rs (NEW)`.
- Test wording fixed (spec was inconsistent): `save_backup_never_rotates_a_broken_main` asserts `bak1` still holds A (the good save before B), not B. A broken main never reaches `bak1`. `save_backup_read_falls_back_to_newest_good_backup` writes days 1-3 before corrupting main, so `bak1` holds day 2 (the spec's "B").
- `slots.rs` was already 379 lines before this task (over the 300 rule); the new logic lives in `backup.rs` (`impl Slots` there) so `slots.rs` grew by only about 20 lines. Lead may want to split `slots.rs` later.
- Cargo.lock untouched. No new dependency. No save format change. `save/tests/saves.rs` unchanged and passing.
- Setup: copied `/home/aymen/Documents/rotland-rust/assets/models.pack` into the worktree (gitignored, not committed) so the full test suite can run.
- Open question: `remove_all` takes `keep` from the Slots instance; a `Slots` built without `with_backups` leaves old backups in place on delete. Only matters if some caller mixes the two.

## Gate report
- date: 2026-12-05
- base: main
- files changed (6): data/save_backup.json, save/src/backup.rs, save/src/backup_tests.rs, save/src/lib.rs, save/src/slots.rs, tasks/R70-01-save-backups.md
- tests passed: 2866
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
