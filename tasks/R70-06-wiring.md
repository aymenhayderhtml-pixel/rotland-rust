# R70-06: wiring (panic hook, log ring, git hash, --crash-test, backup config)

Wave 2 (after 01 and 02 are merged). Read first: `tasks/R70-common.md` (Verified facts: Saves, Logging and panics, Profiles; Shared names 01, 02, 06), `tasks/R70-round.md` (Decisions for the lead), `rotland/src/main.rs:300-322` (the current `main`), `rotland/src/app/startup.rs:85-135` (save slots, `--load`), `rotland/src/app/frame_sim.rs` (the per-frame sim entry; find the first frame with `rg "fn update\|frame_sim" rotland/src/app`), `rotland/src/app/test_flags/mod.rs` (flag modules and how `apply.rs` is called), `rotland/src/app/test_flags/storage_flags.rs` (parse-only flag pattern from R61-07), `engine/src/cli.rs` `:18-90` (`EngineArgs`, `value`, `flag`).

Test: crash_flag_

Files: rotland/build.rs (NEW), rotland/src/crash_hook.rs (NEW), rotland/src/crash_log.rs (NEW), rotland/src/app/test_flags/crash_flags.rs (NEW, inline tests), rotland/src/app/test_flags/mod.rs, rotland/src/app/startup.rs, rotland/src/app/save_load.rs, rotland/src/app/frame_sim.rs, tasks/R70-06-wiring.md

Lead-only lines (write them in Worker notes; the lead applies them to `rotland/src/main.rs`): `mod crash_hook;`, `mod crash_log;`, and the new `main()` body (see Do 3). Add them only to run the gate, then revert.

## Goal
When the game panics, a `crashes/<stamp>/` folder is written in the save folder (never the real one in tests). Log lines reach a ring for the crash folder. Backups and the load fallback are switched on from `data/save_backup.json`. `--crash-test` forces a panic for the checks in 07.

## Do
1. `rotland/build.rs` (NEW, under 40 lines): `git rev-parse --short HEAD` in the workspace root (`../`), falling back to `unknown` when git is missing or fails. Print `cargo:rustc-env=ROTLAND_GIT_HASH=<hash>` and `cargo:rerun-if-changed=../.git/HEAD` and `cargo:rerun-if-changed=../.git/refs`. No dependencies. Cargo finds `build.rs` automatically (no `Cargo.toml` line needed).
2. `rotland/src/crash_log.rs` (NEW, under 120 lines): `pub struct RingLogger { inner: env_logger::Logger, ring: Arc<crash_report::SharedLogRing> }` implementing `log::Log`:
   - `enabled` and `log` delegate to `inner` for filtering, and every line that `inner` would print is ALSO pushed to the ring as `"<HH:MM:SS> <LEVEL> <target>: <message>"` (use `record.args().to_string()`). Keep the time simple (seconds since start is fine, say so in a comment).
   - `pub fn install(ring: Arc<SharedLogRing>) -> Result<(), log::SetLoggerError>`: builds the env_logger with the SAME filter text as `main.rs:313` (`default_filter_or("info,wgpu_core=warn,wgpu_hal=warn")`) via `env_logger::Builder::from_env(...).build()`, sets `log::set_max_level(inner.filter())`, then `log::set_boxed_logger`.
   - Keep the ring size from `data/crash.json` (`CrashConfig::from_json`, `logLines`).
3. `rotland/src/crash_hook.rs` (NEW, under 150 lines): `pub fn install(save_dir: PathBuf, ring: Arc<SharedLogRing>)`:
   - Keeps the old hook (`std::panic::take_hook()`) and calls it first, so the message still prints.
   - The new hook: message via `crash_report::panic_message`, location (`info.location()` as `file:line`), `std::backtrace::Backtrace::force_capture().to_string()`, `env!("ROTLAND_GIT_HASH")`, `SystemTime::now()` as seconds, `ring.snapshot()`. Calls `crash_report::write_crash_folder(&save_dir, &info)`. On success prints `crash report written to <folder>` to stderr. On error prints the error to stderr. NEVER unwraps, NEVER panics, NEVER waits for a lock.
   - Writes nothing to the GPU, the window or the screen.
4. `rotland/src/main.rs` (lead applies): the new `main` body is:
   ```
   let args = engine::EngineArgs::from_env();
   let ring = Arc::new(crash_report::SharedLogRing::new(log_lines));   // log_lines from data/crash.json
   crash_log::install(ring.clone()).ok();
   crash_hook::install(save_dir, ring.clone());   // save_dir: same rule as startup.rs:92-96 (--save-dir or default_base_dir)
   engine::run(R0::default(), "Rotland (Rust)", args);
   ```
   Write the exact final `main` in Worker notes, plus the `use` lines. Today `main` passes `EngineArgs::from_env()` straight to `engine::run` (`engine/src/app.rs:132`); keep that, and read the args once into a variable so the hook can use the save folder. `log_lines` is read from `data/crash.json` with `paths::repo_path` and `CrashConfig::from_json` (on error use 0 lines, which means no log tail, with a `log::warn!`; say so in Worker notes).
5. `rotland/src/app/test_flags/crash_flags.rs` (NEW, under 100 lines): `pub fn crash_test_requested(args: &EngineArgs) -> bool` (`args.flag("--crash-test")`). Inline `#[cfg(test)] mod tests` with names starting `crash_flag_`. Add `mod crash_flags;` in `test_flags/mod.rs` (one line) and `pub use crash_flags::crash_test_requested;`.
6. `rotland/src/app/frame_sim.rs` (small edit): on the first sim frame, if `crash_test_requested` (store the bool on the state that frame_sim already reads, or re-read the args; pick the smallest change), call `panic!("--crash-test: forced crash for the R70 checks")`. Only that line plus the check. The panic goes through the hook.
7. `rotland/src/app/startup.rs` (small edit): read `data/save_backup.json` with `save::backup::BackupConfig::from_json(&std::fs::read_to_string(paths::repo_path("data/save_backup.json"))?)` (on error: log a warning and use keep 0). Build the slots with `.with_backups(cfg.keep_count)`. For `--load=N` use `read_with_source`; when `from_backup` is `Some(n)`, log `log::warn!("slot {n}: main save broken or missing, loaded backup .bak{n}")`.
8. Config numbers: none new in Rust. The ring size comes from `data/crash.json`, the keep count from `data/save_backup.json`.

9. Lead additions (checked on main after wave 1):
   - `rotland/src/app/save_load.rs`, `MenuAction::Continue`: use `read_with_source` and log the same backup warning as `--load` (one shared helper fn). `session.slots` is the one instance used for writing, so `.with_backups` in `startup.rs` covers saves.
   - `--crash-test` must do nothing (log a warning) unless `--save-dir` is also given, so it can never write into the real save folder. Test it: `crash_flag_needs_save_dir`.
   - `rotland/Cargo.toml` already has the `crash_report` dependency (lead added it).

## Tests (inline, `crash_flag_` prefix; add the hook tests only if they can run without installing a global hook)
- `crash_flag_on_when_flag_present`: an `EngineArgs` parsed from `["rotland", "--crash-test"]` gives true; without the flag, false. (Use `EngineArgs::parse(vec![...])`, as `storage_flags.rs` does.)
- `crash_flag_does_not_fire_without_flag`: same args without the flag give false.

## Checks you run before you finish (gate + one run)
- Full gate ends `GATE: PASS`.
- Do NOT run the game for the crash here. Task 07 does the forced-crash run.

## Do not
- No change to save file format, no change to `save/` (01 owns it), no change to `crash_report/` (02 owns it).
- No hook in tests that replaces the global hook for other tests (keep the hook install out of the test binary; only `rotland` main installs it).
- No `unwrap` / `expect` in the hook or the logger.
- Do not use `env!("CARGO_MANIFEST_DIR")` for data paths: use `paths::repo_path`. (`env!("ROTLAND_GIT_HASH")` is allowed: it is the git hash, not a path.)
- No sounds. No change to the look or FPS.

## Worker notes
- (fill: the exact `main.rs` lines and `use` lines for the lead; the `frame_sim.rs` change; any change to `engine::run`; `Cargo.lock` reverted?; the tests passing)

## Gate report
