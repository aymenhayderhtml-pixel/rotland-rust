# R55-07: round pictures, 20-zombie fight FPS, old save check, docs

Wave 3 (runs after Wave 2 is merged). Read first: `tasks/R55-common.md`, `tasks/R55-round.md`, `tools/perf_scenes.sh`, `tools/README_TOOLS.md`, `docs/CODEMAP.md`.

Test: r55_checks

Files: tools/perf_scenes.sh, tools/README_TOOLS.md, docs/CODEMAP.md, tasks/R55-07-docs-checks.md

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
