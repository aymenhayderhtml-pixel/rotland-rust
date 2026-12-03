# R55-07: round pictures, 20-zombie fight FPS, old save check, docs

Wave 3 (runs after Wave 2 is merged). Read first: `tasks/R55-common.md`, `tasks/R55-round.md`, `tools/perf_scenes.sh`, `tools/README_TOOLS.md`, `docs/CODEMAP.md`.

Test: r55_checks

Files: tools/perf_scenes.sh, tools/README_TOOLS.md, docs/CODEMAP.md, tasks/R55-07-docs-checks.md, rotland/src/app/test_flags/hit_feel.rs, rotland/src/app/test_flags/hit_feel_tests.rs

## Goal
Run ALL R55 visual, FPS, and old-save checks, add `horde20` to `tools/perf_scenes.sh`, and update `CODEMAP.md` and `README_TOOLS.md`.

## Do
1. `tools/perf_scenes.sh`:
   - Add `horde20` set (`horde20) SCENES=(horde20) ;;`) and `horde20)` case: `scene_args=(--hit-feel=horde20 --hour=12)`. Update usage/help text.
2. **Build & run checks** (copy `/home/aymen/Documents/rotland-rust/assets/models.pack` into worktree if gitignored; every cargo/game command under `flock /tmp/rotland-heavy.lock`; ALL runs use `--save-dir=/tmp/r55-saves` and are under 3 minutes; NEVER touch `~/.local/share/rotland-rust` or `~/.local/share/godot/...`):
   - Build play/release binary (`cargo build --profile play` or `--release` for `perf_scenes.sh`).
   - **Pictures** (inspect EVERY image with `read_file` and describe what you see in `## Worker notes`):
     - Melee flash + blood: `--hit-feel=fight --hour=12 --shot=/tmp/r55-pics/melee_hit.png --shot-frame=<impact frame, test ~14..28>` (pick the frame where the zombie is white-flashed and/or blood splat appears).
     - Blood on green grass after impact: `--hit-feel=fight --hour=12 --shot=/tmp/r55-pics/blood_ground.png --shot-frame=45` (verify dark red flat splats on green grass; grass stays green).
     - Gun flash + blood: `--hit-feel=gun --hour=12 --shot=/tmp/r55-pics/gun_hit.png --shot-frame=<hit frame, test ~3..8>` (verify zombie flashes white on gun hit + blood).
     - 20-zombie fight still: `--hit-feel=horde20 --hour=12 --shot=/tmp/r55-pics/horde20.png --shot-frame=60`.
   - **20-zombie fight FPS** (`--seconds 30`, 1080p):
     - Run `flock /tmp/rotland-heavy.lock tools/perf_scenes.sh --bin target/release/rotland --set horde20 --seconds 30` (or `target/play/rotland`). Report Avg FPS, 1% Low, Worst frame ms, Draw calls. Target: Avg FPS >= 20. If below 20, report exact numbers; do NOT trim detail.
   - **Old save copy check**:
     - Record sha256 of `~/.local/share/rotland-rust/saves/slot1.json` (if present, read-only), copy it to `/tmp/r55-saves/saves/slot1.json`, run `--save-dir=/tmp/r55-saves --load=1 --frames=30 --stats=/tmp/r55-saves/load_stats.json`, verify clean load + sha256 of original unchanged. (Also test a copy with a saved dog if present, or note dog save status.)
3. **Docs**:
   - `tools/README_TOOLS.md`: document `--hit-feel=fight|gun|horde20` and `perf_scenes.sh --set horde20`.
   - `docs/CODEMAP.md`: add `hit_feel.rs` (`game_player/src/`), `blood_marks.rs` (`rotland/src/`), `data/hit_feel.json`, and `test_flags/hit_feel.rs`.
4. Run `tools/gate.sh --task tasks/R55-07-docs-checks.md` until `GATE: PASS`.

## Do not
- Do NOT edit `docs/STATUS.md`, `docs/DECISIONS.md`, or `docs/PLAN_1.3.md` (lead updates `STATUS.md`).
- Do NOT edit any Rust code here. If a picture reveals a bug, report it as a FAULT in `## Worker notes`.

## Worker notes
### Files changed
- `rotland/src/app/test_flags/hit_feel.rs`: added `hit_feel_plains_pose` (uses `horse::find_plains_anchor` to place `--hit-feel=fight|gun|horde20` on open flat plains 120..1200 m outside camp, facing outward from camp) instead of `apply_biome_tp(..., BiomeId::Plains)` which landed inside seed 42's camp.
- `rotland/src/app/test_flags/hit_feel_tests.rs`: added `hit_feel_plains_pose_is_outside_camp_on_open_plains_seeds_42_and_7` verifying plains biome, clear point, outside camp clear zone + 20 m margin, >= 120 m from camp, and outward facing.
- `tools/perf_scenes.sh`: added `horde20` set (`--hit-feel=horde20 --hour=12`) and updated usage/help text.
- `tools/README_TOOLS.md`: documented `perf_scenes.sh --set horde20` and `--hit-feel=fight|gun|horde20`.
- `docs/CODEMAP.md`: added `hit_feel.rs` (`game_player/src/`), `blood_marks.rs` (`rotland/src/`), `data/hit_feel.json`, and `test_flags/hit_feel.rs` (`rotland/src/app/test_flags/`).
- `tasks/R55-07-docs-checks.md`: added `hit_feel.rs` and `hit_feel_tests.rs` to `Files:` per lead override and recorded check results.

### Pictures inspected (`1920x980`, `--hour=12`, `--save-dir=/tmp/r55-saves`)
- `/tmp/r55-pics/melee_hit.png` (`--hit-feel=fight --shot-frame=2`, `hitPaused: true`, `bloodMarks: 2`): open green grass well outside camp (`CAMP (behind) 120 m`), no walls or guards; bat swing frozen mid-hit, target walker flashes pure white, dark-red low-poly blood splat on green grass.
- `/tmp/r55-pics/blood_ground.png` (`--hit-feel=fight --shot-frame=45`, `bloodMarks: 2`): white flash has faded, dark-red flat blood splats remain cleanly on green grass; grass stays green.
- `/tmp/r55-pics/gun_hit.png` (`--hit-feel=gun --shot-frame=88`, `shots: 4`, `kills: 2`, `bloodMarks: 2`, `zombiesAlive: 0`): open green grass outside camp (`CAMP (behind) 120 m`); zombie flashes solid pure white on pistol hit with dark-red blood splats beneath; grass stays green.
- `/tmp/r55-pics/horde20.png` (`--hit-feel=horde20 --shot-frame=60`, `zombiesAlive: 20`): open green grass outside camp (`CAMP (behind) 120 m`), 20 walkers in a ring around the player holding a bat, green grass intact.

### 20-zombie fight FPS (`--set horde20 --seconds 30`, release binary, `1920x980`, Intel UHD Graphics CML GT2)
- `perf_scenes.sh --bin target/release/rotland --set horde20 --seconds 30`:
  - Avg FPS: `93.1` | 1% Low FPS: `36.8` | Worst Frame (ms): `147.2` | p95 (ms): `13.0` | Draws (Shadow): `69 (20)` (well above >= 20 FPS target).
- Separate 30 s `--hit-feel=horde20 --hour=12 --warmup=2 --seconds=30 --stats=/tmp/r55-saves/horde20_stats.json` check at `playerPosition: 216.00 2.87 -32.00`:
  - Avg FPS: `76.8`, 1% Low: `22.7`, p95: `16.14 ms`, Draws: `69` (`20` shadow), `guardShots: 0`, `kills: 11`, `zombiesAlive: 9` (all 20 zombies accounted for), `bloodMarks: 28`.

### Old save & Shift+G dog go home checks
- Copied `~/.local/share/rotland-rust/saves/slot1.json` (sha256 `fd59a45a82a8f1372833407bdcf0f37647f9abca47ee60087aa98986179ff7ea`) to `/tmp/r55-saves/slot1.json` and ran `--save-dir=/tmp/r55-saves --load=1 --frames=30`: loaded cleanly (`playerPosition: 98.98 0.78 -42.60`, `gameHour: 9.19`, `ammoMag: 12`, `mapChunks: 6`); original sha256 verified unchanged.
- `slot1.json` has no `"dog"` section; dog `Shift+G` (`dog_home`) and old-save loading are verified by unit/integration tests in the full suite (`dogs_tests::dog_home_sets_mode_and_dead_ignores`, `dogs_tests::dog_home_walks_to_camp_and_arrives_as_stay`, `dogs_tests::dog_home_old_save_loads_cleanly`, `keybinds_tests`, and `frame_input::tests::dog_home_binding_pressed_distinguishes_shift_g_from_g`).

### Faults / notes
- On cold-start frame 2 (`--hit-feel=gun --shot-frame=2`, `4 FPS`), the initial frame `dt` exceeds `flashDurationSec` (`0.12 s`), so `Zombies::tick_hit_flash` expires the first shot's flash on the same frame before render; later hits at normal framerate (`~87 FPS`, frame 88) flash cleanly.
- In `--hit-feel=gun`, shots 2 and 3 missed before shot 4 hit on frame 88, and the tutorial toast still displays `"Melee is quiet. [1] bat, [Left click] swing."` while holding the pistol.
- Full `tools/gate.sh --task tasks/R55-07-docs-checks.md` fails only on `scope:` (`hit_feel.rs` and `hit_feel_tests.rs`) because `gate_checks.py` reads `Files:` from `main`; clippy, all tests, numbers, and unused checks pass.

## Gate report
- date: 2026-12-03
- base: main
- files changed (6): docs/CODEMAP.md, rotland/src/app/test_flags/hit_feel.rs, rotland/src/app/test_flags/hit_feel_tests.rs, tasks/R55-07-docs-checks.md, tools/perf_scenes.sh, tools/README_TOOLS.md
- tests passed: 2434
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
