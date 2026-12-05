# R70 common: safety net (save backups, crash folder, shader check, data link check, code map)

Rules: `AGENTS.md`, `tasks/LEAD.md`. Plan: `docs/PLAN_2.0.md` (R70 row), `docs/LOCKED_AFTER_R61.md` (Extra features 2, Dev tools 3, 4, 10, 13). Style and gate rules: `tasks/R61-common.md`.
Round: `tasks/R70-round.md`. Scope rule: a helper edits only the files in its own `Files:` line.

## Verified facts (scout pass on main at fdb00440, 2026-12-05; grep again, line numbers drift)

Saves
- One save file per slot: `save/src/slots.rs` `Slots` (`COUNT` 3), `path_for` `:193` gives `slot{n}.json`. Writer `Slots::write` `:266` (writes `slotN.json.tmp`, then renames). The only caller is `rotland/src/app/save_load.rs:90`.
- Horse, boat, car, dog, metro radio and camp data are keys inside `SaveFile.systems.extra` (`save_load.rs` ~`:30-60`). One file holds everything. There is NO autosave anywhere (grep `auto` in `rotland/src` and `save/src` finds nothing).
- Readers: `Slots::read` `:256`, used by `rotland/src/app/startup.rs:119` (`--load=N`) and `save_load.rs:141`. `Slots::info` `:208` is the slot picker. `Slots::delete` `:291`. `Slots::new` has 16 call sites: keep its signature.
- Path guard: `check_guard` `:200`, `is_protected_path` `:155` (refuses the real Rust and Godot folders). `--save-dir=` picks the base folder (`startup.rs:92-96`).
- `save/src/file.rs`: `SaveFile::from_json_str` `:135`, `to_json_pretty` `:143`, `pub fn format_utc_timestamp` `:23`. Old-save fixtures: `save/tests/fixtures/godot_save.json`, `pre_r46a_save.json`.
- The `save` crate depends only on serde and serde_json (`paths` is a dev-dependency). It has no `log`. `save/tests/saves.rs` is its ONE test program: do not add a second file under `save/tests/`.

Logging and panics
- Logger: `rotland/src/main.rs:313` `env_logger::Builder::from_env(Env::default().default_filter_or("info,wgpu_core=warn,wgpu_hal=warn")).init()`. No other logger. No panic hook (grep `set_hook` = none). `log` 0.4.35, `env_logger` 0.11.11 (Cargo.lock).
- Profiles (root `Cargo.toml`): `release` and `dist` and `play` all have `panic = "abort"` and `debug = "line-tables-only"`. No `strip` anywhere. A panic hook still runs before the abort.
- No `build.rs` anywhere in the repo, so no git hash is compiled in.

Shaders
- Cargo.lock has ONE `naga`: 30.0.2 (wgpu 30.0.2 uses it). naga 30.0.2 default features are `[]`: the test must enable the WGSL input feature (check the exact name in `~/.cargo/registry/src/*/naga-30.0.2/Cargo.toml`).
- Five `.wgsl` files: `engine/src/render/lit.wgsl`, `sky.wgsl`, `water.wgsl`, `weather.wgsl`, `rotland/src/boat_lid.wgsl`. Loaded with `include_str!` (`engine/src/render/lit.rs:152`, `sky.rs:65`, `water.rs:232`, `weather.rs:110`; `rotland/src/boat_lid_pass.rs:11`). No concatenation or templating in Rust today.
- wgpu-core validates with `naga::valid::ValidationFlags::all()` (`wgpu-core-30.0.2/src/device/resource.rs:2450`). The engine requests no optional features (`engine/src/gpu.rs`), so use default capabilities.

Data and models
- 115 entries in `data/` (114 `*.json` at top level plus `data/places/`). Model pack: `assets/models.pack` (about 123 MB, gitignored, built by `cargo run --release -p baker`). `pack::ModelPack::load` `pack/src/model.rs:54`, `find(name)` `:76`. Baker names a model by the glb file stem (`baker/src/main.rs:45`, `:87`; helper confirms). A worktree has NO `models.pack`: copy it from `/home/aymen/Documents/rotland-rust/assets/models.pack` (gitignored, never commit it).
- Model references in data: 503 `"model":` keys, 58 `"models":` arrays, and keys ending `Model` / `Models` (e.g. `zombieModels`, `carModels`).
- Existing checks, do not duplicate: `game/tests/all/data_integrity.rs` `:32` (recipe inputs, bounties, ammo obtainable), `:137` (every referenced item id exists), `:229` (every item has an icon PNG). Loader checks: `game_core/src/items/registry.rs:65` (maxStack, weight, weapon id), `game_core/src/loot/table.rs:134` and `:170`, `game_camp/src/crafting/registry.rs:79` and `:142`.
- Duplicate keys are silent: serde keeps the last value, so a duplicate needs a raw-text scan.

Code map
- `docs/CODEMAP.md`: 172 lines, hand-written, sections 1-6. Workspace members: 17, listed in root `Cargo.toml`. About 1,261 `.rs` files outside `target/`.

Gate
- `tools/gate.sh --task tasks/<file>`. The `Test:` line is a cargo test filter (substring match). A task with no `Test:` line runs the whole suite in the full gate.
- Scope check `tools/gate_checks.py` `path_matches` (`:72`): `Files:` entries accept globs (`data/*.json` works).
- A new workspace member changes `Cargo.lock`. The helper reverts `Cargo.lock` in its worktree and writes the change under Worker notes (the lead commits it).

## Shared names (tasks must match EXACTLY)
- 01 `save::backup` (`save/src/backup.rs`): `pub struct BackupConfig { pub keep_count: usize }` with `pub fn from_json(text: &str) -> Result<Self, serde_json::Error>` (reads key `keepCount` in `data/save_backup.json`); `pub fn backup_path(main: &Path, n: usize) -> PathBuf` (gives `slot1.json.bak1`).
- 01 `save::Slots`: `pub fn with_backups(self, keep: usize) -> Self` (default keep 0 = today's behaviour); `pub fn read_with_source(&self, slot: usize) -> Result<LoadedSave, SaveError>`; `pub struct LoadedSave { pub file: SaveFile, pub from_backup: Option<usize> }` (`None` = main file, `Some(n)` = `.bak<n>`). `read()` keeps its signature and falls back the same way.
- 02 crate `crash_report` (folder `crash_report/`, std + serde_json only): `pub struct CrashConfig { pub log_lines: usize }` with `from_json(&str)` (key `logLines` in `data/crash.json`); `pub struct SharedLogRing` with `new(cap: usize)`, `push(&self, line: String)`, `snapshot(&self) -> Vec<String>` (never blocks, never panics); `pub struct CrashInfo { pub message: String, pub location: String, pub backtrace: String, pub git_hash: String, pub unix_secs: u64, pub log_lines: Vec<String> }`; `pub fn write_crash_folder(save_dir: &Path, info: &CrashInfo) -> std::io::Result<PathBuf>`; `pub fn panic_message(payload: &(dyn std::any::Any + Send)) -> String`.
- 06 `rotland::crash_hook::install(save_dir: PathBuf, ring: Arc<SharedLogRing>)`; `rotland::crash_log` (a `log::Log` that writes to the ring and to env_logger); `rotland/build.rs` sets `ROTLAND_GIT_HASH`; flag `--crash-test` (`rotland/src/app/test_flags/crash_flags.rs`, `pub fn crash_test_requested(args: &EngineArgs) -> bool`).
- 04 test file `game/tests/all/data_link_tests.rs` (prefix `data_link_`).
- 03 test file `rotland/src/shader_check_tests.rs` (prefix `shader_check_`, `#[cfg(test)]` in `rotland/src/main.rs`).
- 05 generator `tools/gen_codemap.py`; hand prose `tools/codemap/header.md`; output `docs/CODEMAP.md`.

## Lead-only lines (each task writes its exact lines in Worker notes; lead applies them)
- `Cargo.toml` workspace members: `"crash_report"` (02). `rotland/Cargo.toml` dev-dependency `naga` (03), `rotland` build-dependency none (build.rs needs none). `save/Cargo.toml`: none expected.
- `save/src/lib.rs`: `pub mod backup;` (01); `#[cfg(test)] mod backup_tests;` if the tests sit in a file (01).
- `game/tests/all/main.rs`: `mod data_link_tests;` (04).
- `rotland/src/main.rs`: `#[cfg(test)] mod shader_check_tests;` (03); `mod crash_hook;` `mod crash_log;` (06); the new `main()` body lines (06).

## Rules for R70 helpers
- Test names start with your task's `Test:` prefix, so the gate filter finds them.
- Files under ~300 lines. Pure logic first, then the thin wiring.
- Every new number: `// data: <file> <key>` (preferred) or `// new: DECISIONS 2026-12-05 (why)`. Trivial 0 and 1 need no tag.
- Config numbers (keep count, log lines, saves) go in `data/*.json`, never hard-coded.
- Never write to the real save folders (`~/.local/share/rotland-rust`, `~/.local/share/godot/...`). Tests use `std::env::temp_dir()` plus a unique folder name, and remove it at the end.
- Pictures and game runs: only 07 runs the game. Other helpers run only `tools/gate.sh`.
- Do not edit `docs/` (only 05 and 07, as their `Files:` say), `AGENTS.md`, `CLAUDE.md`.
- No sounds. No change to the save file format. Old saves must keep loading.
- Log any helper mistake in `docs/JESTER.md` through the lead (in Worker notes), not by editing it yourself.
