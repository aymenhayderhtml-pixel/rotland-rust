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
Build: `cargo build --profile play` and `cargo build --release` both OK (no errors). Binaries used: `target/release/rotland` for all pictures and FPS.
Pictures (folder `/tmp/r56-pics/`, every run `--save-dir=/tmp/r56-saves`, each under 1 minute):
- `cars_gas.png` (`--broken-loops=cars --hour=12 --shot-frame=60`): a blue 4x4 car with a roof rack sits on the grass right of the gas station, wheels on the ground, not in a wall, not in water. Blue is one of the `colours`. The pose is 12 m east of the station, so this is the station's parked car (not the camp car, which is 168 m away). Prompt "Melee is quiet" HUD shows; no problem seen.
- `map_pins.png` (`--broken-loops=pins --map`): the big map is open, "Camp" house pin, "Death" marker at the arrow, and a grey car icon just below it. Zoomed in: the cream skull is partly under the player arrow, but it is there. Car pin visible. OK.
- `bounty_board.png` (`--broken-loops=bounty`): the shot is the camp view only; the board is not open, so no progress 2/4 and no Claim state can be seen. Not a pass; see the next picture.
- `bounty_board_hub.png` (`--broken-loops=bounty --hub=bounties`, extra picture): FAULT. The Bounties tab says "Taken (0/2) - No bounties taken yet." The test bounty "Deliver 4 wood" is NOT listed as taken and shows no progress (the pose adds it with `add_active_for_test` and 2 wood). Offered list shows 4 other bounties. So the test bounty is not shown in the taken list. Needs a look (UI or the pose's add not reaching the list). Not fixed here (no Rust changes).
- `water_fill.png` (`--broken-loops=water`): the river in the snow valley, the player at the bank. Prompt "[E] Fill dirty water" is visible. OK. Water depth at the pose is only 0.07 m (the pose is at the bank edge); the picture shows the water in front.
- `ammo.png` (`--broken-loops=ammo`): HUD shows "12 / 36" (magazine 12, spare 36), pistol in slot 2. The HUD reads magazine / spare (see `rotland_ui/src/hud/ammo.rs`), so full magazine with 36 spare. OK.

FPS (changed scene only, `--set cars --seconds 30`, release, 1080p window): Avg 66.2, 1% low 23.6, worst frame 197.6 ms, p95 22.4 ms, draws 79 (shadow 28). Average >= 20: PASS. Note the 1% low is a spike figure (info only).
Note: `tools/perf_scenes.sh` hardcodes `--save-dir=/tmp/r30.5-saves`. This run used a scratch copy of the script with `/tmp/r56-saves` (no change to the tool).

Magazine save/load (scripted, muted):
- Save run: `--broken-loops=ammo --autoattack --spawn-zombie=walker --save-at=6 --seconds=9` (3 shots fired). Saved file: `"weapons": {"equipped": "pistol", "magazines": {"pistol": 9}}`.
- Load run: `--load=1 --frames=30`: stats `ammoMag` 9, `ammoBag` 24. Saved rounds 9 = loaded 9 (not the full 12 default). PASS.

Old save copy check:
- sha256 real `~/.local/share/rotland-rust/saves/slot1.json` before: fd59a45a82a8f1372833407bdcf0f37647f9abca47ee60087aa98986179ff7ea
- copied to `/tmp/r56-saves/slot1.json`, `--load=1 --frames=30`: loaded cleanly, no warnings (no parkedCars, magazines, bounty warnings). Stats `ammoMag` 9, `ammoBag` 36.
- sha256 after: fd59a45a82a8f1372833407bdcf0f37647f9abca47ee60087aa98986179ff7ea (unchanged).

Faults (for the lead):
1. Bounty board: the test bounty "Deliver 4 wood" is not shown under "Taken" in the Bounties tab (shows "Taken (0/2)"), so no 2/4 progress can be seen in the picture. See `bounty_board_hub.png`.

Doc lines added:
- `tools/README_TOOLS.md`: `--broken-loops=bounty|water|cars|ammo|pins` (one bullet under the hit-feel section), and `cars` in the perf_scenes set list.
- `docs/CODEMAP.md`: `poi_cars.rs` (vehicles row), `parkedCars` save key (map row), `tests_magazine.rs` (shooting row), `water_fill.rs` (camp/app row), `turn_in.rs` (bounties row), `broken_loops.rs` (test flags line 11).
- `tools/perf_scenes.sh`: `cars` set added (usage text, error text, case lines) in the horde20 style.

Open questions: none for the code; the bounty fault above is the only one.

## Gate report
- date: 2026-12-04
- base: main
- files changed (4): docs/CODEMAP.md, tasks/R56-07-docs-checks.md, tools/perf_scenes.sh, tools/README_TOOLS.md
- tests passed: 2478
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
