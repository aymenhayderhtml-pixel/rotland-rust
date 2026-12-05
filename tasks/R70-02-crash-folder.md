# R70-02: crash folder crate (pure logic, no game wiring)

Wave 1. Read first: `tasks/R70-common.md` (Verified facts: Logging and panics; Shared names 02), `save/src/file.rs` `:14-45` (UTC helpers; reuse `format_utc_timestamp` only if you can call it without a new dependency, else write the small civil-date maths yourself), `Cargo.toml` (workspace members list, `[workspace.dependencies]` has `serde_json`).

Test: crash_

Files: crash_report/Cargo.toml (NEW), crash_report/src/lib.rs (NEW), crash_report/src/folder.rs (NEW), crash_report/src/ring.rs (NEW), crash_report/src/config.rs (NEW), crash_report/src/panic.rs (NEW), data/crash.json (NEW), tasks/R70-02-crash-folder.md

Lead-only lines (write them in Worker notes; add them only to run the gate, then revert, and revert `Cargo.lock` too): root `Cargo.toml` `[workspace] members` gets `"crash_report"`.

## Goal
A small library crate that, given a panic and the last log lines, writes one folder with the evidence. No window, no GPU, no game types. The panic hook that calls it is task 06.

## Do
1. `data/crash.json` (NEW): `{ "logLines": 100 }`. Used by `CrashConfig::from_json` (`config.rs`). This number has a source here: the owner asked for the last 100 log lines (`docs/LOCKED_AFTER_R61.md`, Dev tools 3).
2. `crash_report/Cargo.toml`: `name = "crash_report"`, `edition.workspace = true`, `version.workspace = true`; dependencies `serde`, `serde_json` (workspace). No other crates.
3. `ring.rs`: `pub struct SharedLogRing` wrapping `std::sync::Mutex<VecDeque<String>>` plus capacity.
   - `new(cap)`, `push(&self, line: String)`: keeps only the last `cap` lines (oldest dropped). Lock with `lock()` and a poisoned lock is still used (`unwrap_or_else(|e| e.into_inner())`), so a poisoned lock never panics.
   - `snapshot(&self) -> Vec<String>`: uses `try_lock()`; if the lock is busy (the panicking thread may hold it), returns a one-line `"<log unavailable: lock busy>"` instead of waiting.
4. `config.rs`: `CrashConfig { log_lines: usize }`, `from_json(&str) -> Result<Self, serde_json::Error>` (serde `camelCase`).
5. `folder.rs`:
   - `pub struct CrashInfo { pub message, pub location, pub backtrace, pub git_hash: String, pub unix_secs: u64, pub log_lines: Vec<String> }`.
   - `pub fn crash_folder_name(unix_secs: u64) -> String`: UTC stamp like `2026-12-05_16-04-33` (pure; test with known values, e.g. 0 gives `1970-01-01_00-00-00`).
   - `pub fn write_crash_folder(save_dir: &Path, info: &CrashInfo) -> std::io::Result<PathBuf>`:
     - Folder: `<save_dir>/crashes/<stamp>/`. If it exists, add `_2`, `_3` ... (never overwrite).
     - Files: `crash.txt` (panic message, location, git hash, time, one line each), `backtrace.txt` (the backtrace text as given), `log_tail.txt` (the log lines, one per line).
     - Save copy: find the most recently modified `slot<N>.json` directly in `<save_dir>` (N 1-3, skip `.tmp` and `.bak` files). Copy it to `<folder>/save_copy/slot<N>.json`. No save file: write `save_copy.txt` saying so. Never fail the whole write because of the copy: a copy error goes into `crash.txt`.
     - Create the folder with `create_dir_all`. Return the folder path. Errors are returned, never panicked.
6. `panic.rs`: `pub fn panic_message(payload: &(dyn std::any::Any + Send)) -> String`: `&str`, then `String`, else `"(non-text panic payload)"`.
7. `lib.rs`: `pub mod config; pub mod folder; pub mod panic; pub mod ring;` and re-export the public items above. Keep each file under ~150 lines.

## Tests (prefix `crash_`, inline `#[cfg(test)] mod tests` in each file, or `crash_report/src/tests.rs`)
- `crash_ring_keeps_last_cap_lines`: push 150 lines with cap 100, snapshot has lines 51..150 in order.
- `crash_ring_busy_lock_does_not_block`: hold the lock in one thread and call `snapshot` from another (or the same, via a guard): returns the "lock busy" line and does not hang.
- `crash_ring_poisoned_lock_still_works`: poison the mutex on a thread that panics while holding it, then push and snapshot work.
- `crash_config_reads_log_lines`: `CrashConfig::from_json(include_str!("../../data/crash.json"))` gives 100 (`include_str!` is compile-time and test-only; no `paths` dependency here).
- `crash_folder_name_is_utc_stamp`: 0 gives `1970-01-01_00-00-00`; a known second value gives the expected stamp.
- `crash_writes_three_files_and_save_copy`: scratch `save_dir` with a fake `slot1.json` (text `{}`), `write_crash_folder` makes `crash.txt` (contains the message and the git hash), `backtrace.txt`, `log_tail.txt`, and `save_copy/slot1.json`.
- `crash_no_save_writes_note_not_error`: no slot file: folder written, `save_copy.txt` present, result `Ok`.
- `crash_never_overwrites_existing_folder`: two writes with the same `unix_secs` give two folders (`_2` suffix).
- `crash_unwritable_dir_returns_error`: `save_dir` that is a FILE (not a folder): returns `Err`, does not panic.
- `crash_panic_message_reads_str_string_and_other`: the three payload kinds.
- Scratch folders: `std::env::temp_dir().join(format!("crash_{}_{}", std::process::id(), name))`, removed at the end of each test.

## Do not
- No call to any game crate, no logging, no GPU, no screen. Do not read the save file contents (copy bytes only).
- No hook installation here (that is 06).
- Numbers: only `0`, `1` and calendar maths in Rust. Calendar constants get `// new: DECISIONS 2026-12-05 (UTC calendar maths)`. The save-slot search (slot1..slot3) uses the tag `// new: DECISIONS 2026-12-05 (slot files are slot1..slot3, save::Slots::COUNT)`.

## Worker notes
- Files written: `crash_report/Cargo.toml`, `crash_report/src/{lib,ring,config,folder,panic}.rs` (inline tests, prefix `crash_`), `data/crash.json` (`{"logLines": 100}`), this task file.
- Pure logic only. No game crate, no logging, no GPU. Calendar maths is written in `folder.rs` (no `save` dependency), tagged `// new: DECISIONS 2026-12-05`. Save copy copies bytes only.
- Public names (crate root): `CrashConfig`, `CrashInfo`, `crash_folder_name`, `write_crash_folder`, `panic_message`, `SharedLogRing`. Exact `pub use` lines are in `crash_report/src/lib.rs`.
- Lead-only lines (NOT committed by me; reverted in my worktree):
  - Root `Cargo.toml`, in `[workspace] members`, after `"audio",` add: `    "crash_report",`
  - `Cargo.lock`: add this package entry (cargo writes it itself on the first build; it goes between `windows-core` and `crc32fast`):
    ```
    [[package]]
    name = "crash_report"
    version = "0.1.0"
    dependencies = [
     "serde",
     "serde_json",
    ]
    ```
- Gate: `--quick` PASS (clippy, 11 tests `crash_`). Full gate: clippy PASS, test PASS (2866 passed). Only `scope` FAILS, and only because of the two lead-only files (`Cargo.toml`, `Cargo.lock`) while the lead lines were in place. Nothing else.
- To see it working: `cargo test crash_` after the lead applies the lines. Nothing in the game uses it yet (task 06 wires the hook).
- Worktree note: `assets/models.pack` was copied in for the full gate (gitignored, not committed). Tests in `rotland` need it.
- Open questions: none.

## Gate report
- date: 2026-12-05
- base: main
- files changed (10): Cargo.lock, Cargo.toml, crash_report/Cargo.toml, crash_report/src/config.rs, crash_report/src/folder.rs, crash_report/src/lib.rs, crash_report/src/panic.rs, crash_report/src/ring.rs, data/crash.json, tasks/R70-02-crash-folder.md
- tests passed: 2866
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
