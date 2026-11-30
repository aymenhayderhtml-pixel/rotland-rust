# R50-07: old-save test, every picture, trip run, FPS, and the docs

Wave 5 (last, after R50-08 or, if there is no river task, after R50-06b). Read first: `tasks/R50-common.md`, `tasks/R49-07-docs-checks.md` (the same checks for the rowing boat), `tools/README_TOOLS.md`, `docs/CODEMAP.md`.

Test: motor_save

Files: game/tests/all/motor_save_tests.rs, rotland/src/boat_world.rs, rotland/src/boat_world/goal_tests.rs, rotland/src/dev_panel/boat_spots.rs, rotland/src/app/test_flags/boat.rs, rotland/src/app/test_flags/boat_tests.rs, rotland/src/app/test_flags/river_flags.rs, tools/perf_scenes.sh, tools/README_TOOLS.md, docs/CODEMAP.md, tasks/R50-07-docs-checks.md, rotland/src/app/test_flags/motor_flags_tests.rs, rotland/src/dev_panel/actions.rs, rotland/src/dev_panel/mod.rs

## LEAD FIXES (these win over everything below)
- **Whole-goal test (the most important one)**, in `rotland` (new file `rotland/src/boat_world/goal_tests.rs` plus its one `mod` line): through the real game functions, with a real inventory and one `BoatWorld`: new game -> wreck, no marker -> walk within 25 m -> found, marker shown -> E without items changes nothing -> with exactly the needed items it is repaired, the items are used once, and the boat is in the water at the float spot -> get in with no fuel and paddle -> get out -> refuel with one can -> get in, drive, fuel goes down and the engine makes noise -> engine broken by damage, paddle, get out, repair again -> save to JSON, load, and everything is the same. If any step can't be reached through the real functions, say which one and why.
- **F1 buttons** for the river (R50-08 left them out): "River boat" (bank) and "River rowing", in `rotland/src/dev_panel/boat_spots.rs`, using the river pose from `test_flags/river_flags.rs`; add the files you need to Files. The `BOAT_FLAG_NAMES` list and its warning text must also name `river` and `riverrow`: the test that pins twelve names may become fourteen names (nothing else in it changes).
- Places nobody has seen in a picture yet: the cutter on the far shore and its crate, the rowboat and its crate on the island beach, and the inside of the cabin with its 3 crates. Use an existing position/teleport flag (see `tools/README_TOOLS.md`); if there isn't one, say so. Don't add a new flag just for this. The exact positions are in the R50-05 Worker notes.
- Step 1(c) (the save guard) is dropped. Use a new save folder under `/tmp/r50-saves/07/<name>` for each run, and put all pictures in `/tmp/r50-pics/07/`.
- Report what you find; fix only your own files. If a check shows a game bug, write down exactly how to make it happen and leave the fix to the lead.
- Cover every flag: the six old ones, the six new ones, and `river` and `riverrow`. Run BOTH trips (`trip` and `motortrip`). Drop any check of a "save guard" (it does not exist).
- Old-save test: an R49-shaped boats save keeps the positions of its three rowing boats and gets the wreck and the river boat. A new save round-trips everything. `game/tests/all` can't see `rotland`, so use the library functions there and put any `BoatWorld` test in `rotland`.
- The lead checks a copy of the owner's save. You never touch or copy it.
- FPS: `lake` and `island` scenes, average only.

## Goal
Prove the round works: old saves load with the wreck at the island; every flag makes a picture that looks right; the trip run reaches `out`; the average FPS at the lake and at the island is at least 20; the docs say where the new code is. The owner's own play test is after this (R50-round).

## Do
1. `game/tests/all/motor_save_tests.rs` (new): (a) a save JSON of the R49 shape (only the three rowing boats, no `motor` record) loads: the motor is a wreck at the island spot, the rowing boats are the dock spots; (b) a save with a repaired motor (fuel 5, health 60, found true) round trips through `to_extra` and `restore`; (c) the scratch-dir guard refuses `~/.local/share/rotland-rust` (use the same function as R50-04). The lead adds `mod motor_save_tests;`.
2. Build once: `flock /tmp/rotland-heavy.lock cargo build --profile play`. Then one picture per flag, into `/tmp/r50-pics/` (names = flag names), with `--save-dir=/tmp/r50-saves` and `ROTLAND_REPO=$PWD`:
   `dock rowing shore getout wade motorwreck motor motorout island wreck motortrip(no shot: run it, see 3) river(if R50-08 made it)`.
   Example: `flock /tmp/rotland-heavy.lock target/play/rotland --save-dir=/tmp/r50-saves --boat=island --shot=/tmp/r50-pics/island.png`.
   Then `python3 tools/pic_sheet.py /tmp/r50-pics/sheet.jpg /tmp/r50-pics`. LOOK at every picture and write one line per picture in Worker notes: right or wrong, and why.
3. Trip: `flock /tmp/rotland-heavy.lock target/play/rotland --save-dir=/tmp/r50-saves --boat=motortrip --seconds=150`. Must print `boat trip: out`. Write the time it took and the fuel left in Worker notes. If it does not reach `out`, say where it stopped (do not fix code).
4. FPS: add a `lake` scene to `tools/perf_scenes.sh` (`case "$scene"` at its scene args, sets near line 71-77, 136-144) that stands at the island beach and looks at the lake; add the `island` set. Run `tools/perf_scenes.sh --set island --seconds 20 --bin target/play/rotland --out /tmp/r50/perf_island.txt` and the metro set as the comparison. Pass = average FPS at least 20 (the 1% low is information only). Write the numbers in Worker notes.
5. `docs/CODEMAP.md`: add one short section for the motor boat, island, river boat: file names only (no code). `tools/README_TOOLS.md`: the new scene and set names only.
6. Do NOT edit `docs/STATUS.md`, `docs/DECISIONS.md`, `docs/PLAN_1.2.md`: the lead does them.

## Tests (names contain `motor_save`)
- The three in step 1 (in `motor_save_tests.rs`).

## Numbers
None new. Use the flags' pictures and FPS as the numbers. The gate's number check applies to any new Rust number (none expected here).

## Done when
- `tools/gate.sh --task tasks/R50-07-docs-checks.md` ends `GATE: PASS`.
- Pictures: every flag listed in step 2 exists in `/tmp/r50-pics/` and the sheet looks right (Worker notes list one line each).
- Trip run: `boat trip: out` printed.
- FPS: the average at the island is at least 20 (Worker notes).
- CODEMAP and README_TOOLS updated.

## Worker notes

## Gate report
- date: 2026-11-30
- base: r50
- files changed (12): docs/CODEMAP.md, game/tests/all/motor_save_tests.rs, rotland/src/app/test_flags/boat.rs, rotland/src/app/test_flags/motor_flags_tests.rs, rotland/src/boat_world/goal_tests.rs, rotland/src/boat_world.rs, rotland/src/dev_panel/actions.rs, rotland/src/dev_panel/boat_spots.rs, rotland/src/dev_panel/mod.rs, tasks/R50-07-docs-checks.md, tools/perf_scenes.sh, tools/README_TOOLS.md
- tests passed: 2000
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
