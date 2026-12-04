# R56-07: round pictures, changed-scene FPS, old-save copy, docs

Wave 3 (runs alone, after Wave 2 is merged). Read first: `tasks/R56-common.md`, `tasks/R56-round.md`, `tasks/R55-07-docs-checks.md` (the pattern), `tools/perf_scenes.sh`, `tools/README_TOOLS.md`, `docs/CODEMAP.md`.

Test: r56_checks

Files: tools/perf_scenes.sh, tools/README_TOOLS.md, docs/CODEMAP.md, tasks/R56-07-docs-checks.md

## Goal
Run ALL R56 pictures, the FPS check of the changed scene, and the old-save copy check. Update the tool and code map docs. No Rust code changes: a picture bug is a FAULT in `## Worker notes`, not a fix here.

## Do
1. `tools/perf_scenes.sh`: add a `cars` set (`--broken-loops=cars --hour=12`) in the same style as the `horde20` set (R55-07). Update usage text. If a `bounty` or `water` FPS scene is needed, do not add it (the changed scene for R56 is the gas-station/house scene: `cars`).
2. Build (under `flock /tmp/rotland-heavy.lock`): `cargo build --profile play` (the owner's binary) and `cargo build --release` for perf. Copy `assets/models.pack` into the worktree if needed (gitignored).
3. **Pictures** (every run `--save-dir=/tmp/r56-saves`, each under 3 minutes; describe EVERY image you open in `## Worker notes`):
   - Cars: `--broken-loops=cars --hour=12 --shot=/tmp/r56-pics/cars_gas.png --shot-frame=60` (a parked car beside the gas station, on the grass or road, not in a wall, not in water; the car must look like it sits on the ground).
   - Car pin: `--broken-loops=pins --shot=/tmp/r56-pics/map_pins.png` with `--map` (the map screen flag, `rotland/src/app/test_flags/mod.rs:241`). Death skull and car icon both visible.
   - Bounty board: `--broken-loops=bounty --shot=/tmp/r56-pics/bounty_board.png` (progress shows `2/4` style from the bag; Claim button state recorded).
   - Water: `--broken-loops=water --shot=/tmp/r56-pics/water_fill.png` (E prompt "Fill dirty water" visible).
   - Ammo: `--broken-loops=ammo --shot=/tmp/r56-pics/ammo.png` (HUD shows the magazine).
4. **Changed-scene FPS** (ONLY the changed scene; not the full suite):
   - `flock /tmp/rotland-heavy.lock tools/perf_scenes.sh --bin target/release/rotland --set cars --seconds 30` (under 3 minutes).
   - Report Avg FPS, 1% Low, worst frame, draw calls. Target: average >= 20 FPS at 1080p. If below 20, report the numbers and stop; do NOT trim detail.
5. **Magazine save/load check** (scripted, muted, short):
   - Run `--broken-loops=ammo --save-dir=/tmp/r56-saves --save-at=<seconds after fire> --frames=<enough>` (`--save-at` is read at `rotland/src/app/frame_actors.rs:389`) with a few shots fired (`--autoattack` is on in the ammo pose only if the helper confirms it; else fire with `--weapon`). Then `--load=1 --save-dir=/tmp/r56-saves --frames=30 --stats=/tmp/r56-saves/ammo_load.json`. Compare the saved rounds and the loaded `ammoMag` (stats key). Report both numbers.
6. **Old save COPY check** (read-only on the real folder):
   - Compute sha256 of `~/.local/share/rotland-rust/saves/slot1.json` (if present), copy it to `/tmp/r56-saves/slot1.json`, run `--save-dir=/tmp/r56-saves --load=1 --frames=30 --stats=/tmp/r56-saves/old_load.json`. Must load cleanly (no warnings about `parkedCars`, `magazines`, bounties). Verify the original sha256 is unchanged afterwards.
   - Never write to `~/.local/share/rotland-rust` or `~/.local/share/godot/...`.
7. **Docs**:
   - `tools/README_TOOLS.md`: document `--broken-loops=bounty|water|cars|ammo|pins` and `perf_scenes.sh --set cars`.
   - `docs/CODEMAP.md`: add `game_player/src/vehicles/poi_cars.rs`, `rotland/src/app/water_fill.rs`, `game_camp/src/bounties/turn_in.rs` (if it exists), `rotland/src/app/test_flags/broken_loops.rs`, `rotland/src/shooting/tests_magazine.rs`, and the `parkedCars` key in the map row. One line each.
8. Run `tools/gate.sh --task tasks/R56-07-docs-checks.md` until `GATE: PASS`. Scope: list every file you changed in `Files:` above (the gate reads it from main; add your own task file, which is already in the list).

## Do not
- Do NOT edit `docs/STATUS.md`, `docs/DECISIONS.md`, `docs/PLAN_1.3.md` (lead does).
- Do NOT edit any Rust code. Report faults in `## Worker notes`.
- No runs over 3 minutes. No sounds.

## Worker notes
(fill in: every picture, one line each (what you see); FPS numbers; sha256 before and after; ammo before and after; faults; doc lines added)

## Gate report
(gate writes this)
