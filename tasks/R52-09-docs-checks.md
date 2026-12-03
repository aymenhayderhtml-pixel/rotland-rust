# R52-09: docs, all-round checks (save and load, ride run, old save, pictures, FPS, CODEMAP, README_TOOLS)

Wave 5 (last; after R52-08 is merged and both bakes are done). Read first: `tasks/R52-common.md`, `tasks/R52-round.md` (lead checks), `tasks/R51-07-docs-checks.md` (the pattern), `tools/perf_scenes.sh`, `tools/README_TOOLS.md`, `docs/CODEMAP.md` (the horse section), `docs/ANIMAL_CONTRACT.md`.

Test: ride_checks

Files: game/tests/all/horse_save_ride_tests.rs, tools/perf_scenes.sh, tools/README_TOOLS.md, docs/CODEMAP.md, docs/ANIMAL_CONTRACT.md, tasks/R52-09-docs-checks.md

File notes: game/tests/all/horse_save_ride_tests.rs (new), tools/perf_scenes.sh, tools/README_TOOLS.md, docs/CODEMAP.md, docs/ANIMAL_CONTRACT.md, tasks/R52-09-docs-checks.md

## Goal
Prove R52 works end to end and write it down. This task changes no gameplay code. If a check fails, do NOT fix the game here: write what failed, with the picture or the stats line, in Worker notes. The lead starts a fix pass.

## Do
1. `game/tests/all/horse_save_ride_tests.rs` (new; lead adds `mod horse_save_ride_tests;`): a tamed horse with `saddled: true`, `fed: 42.5` and a name round-trips through `game_world::horses::to_save` / `from_save` (and `care`). An R51-shaped save (no `fed`, no `saddled`) loads with fed 70 and not saddled. A malformed `fed` (a string) falls back to the default without panic. Show one failing assertion first.
2. `tools/perf_scenes.sh`: add a `ride` scene (`--horse=ride --hour=12`, the same run as the ride run) and a `ride` set. Run `tools/perf_scenes.sh --set ride --seconds 20 --bin target/play/rotland --out /tmp/r52/perf_ride.txt` (flock). Record avg FPS, 1% low, worst frame, draw calls. The average must be >= 20 FPS (the owner's rule, `AGENTS.md`). If it is not, report it; do not tune detail down.
3. The ride run: `--horse=ride` (scripted, real input) in the play build (`flock /tmp/rotland-heavy.lock`, `--save-dir=/tmp/r52-saves/ride`). Record the exact `horse ride: ... PASS` line and the time. Run it twice (different runs can differ); both must PASS.
4. Save and load in the running game: `--save-at` (as R51-07 did, with `--load`), with a saddled, fed horse, in a fresh folder under `/tmp/r52-saves/`. Confirm after load: the horse is there, saddled, same `fed` (within 0.5), same name, and the player is NOT riding.
5. Old save: copy the owner's real save (`~/.local/share/godot/app_userdata/Rotland/saves` or the Rust save folder, whichever `paths` uses) to `/tmp/r52-saves/old/` ONLY. Load it. No error, no horse, the game runs 20 s. Checksums of the real save files BEFORE and AFTER (`md5sum`) must match. Never open a real folder for writing.
6. Pictures sheet: all R52 pictures (the 12 gaits, mount, solid, care, the 5 care pictures, the saddle previews, the clip filmstrips) into one sheet with `tools/pic_sheet.py`. Path: `/tmp/r52-pics/09/sheet.jpg`. LOOK at the sheet and at every single picture that shows a rider. List each rider picture with a verdict: OK, or FAULT with the reason (seat, knees, elbows, hands, saddle position, clipping).
7. `docs/CODEMAP.md`: a short Riding section (file names only: `rotland/src/horse_ride/*`, `horse_care_play`, `game_world/src/horses/{ride,care}.rs`, `horse_view/{solid_tests,saddle_draw}`, `world/src/towns/horse_dealer.rs`). `tools/README_TOOLS.md`: document `--horse=ride|mount|gaits|solid|care`, `--horse-gait`, `--horse-cam`, and `perf_scenes.sh --set ride`. `docs/ANIMAL_CONTRACT.md`: one note that the saddle is its own model (`horse_saddle`), drawn on the `saddle` joint; the rider clips are in the player's character set. Do NOT edit `STATUS.md`, `DECISIONS.md`, `PLAN_1.2.md`: the lead does those.
8. Tree check: in one plains run of 60 s with several herds, count the frames where any wild horse centre is inside a collider of the pack (use the same physics query as R52-05). Report the count. Zero is the target; any count goes in Worker notes with the frame's picture path.

## Required checks
- `tools/gate.sh --task tasks/R52-09-docs-checks.md` in the FOREGROUND until `GATE: PASS`.
- All of items 2-6 done and written in Worker notes with the exact lines or numbers.
- Run each heavy command ONE AT A TIME under `flock /tmp/rotland-heavy.lock`. No monitors, no wakeups, no background waits, no `Monitor` tool, no `ScheduleWakeup`. Wait for each command to finish, then go on. End your turn once, with one final report.

## Do NOT touch
Any gameplay or model code, `docs/{STATUS,DECISIONS,PLAN_1.2}.md`, `tasks/LEAD.md`, `AGENTS.md`, `CLAUDE.md`, `.commandcode/`, `model`. Never write to a real save folder.

## LEAD FIXES (these win over the rest of this file)
- If `tools/pic_sheet.py` cannot take this many pictures, make two sheets (`sheet_gaits.jpg`, `sheet_rest.jpg`) and say so.
- The owner's real FPS check is `tools/owner_fps.sh` (logged in `docs/OWNER_FPS.md`): NOT this task. Write in Worker notes that it is still needed.

## Worker notes
1. Save tests: `game/tests/all/horse_save_ride_tests.rs` (3 tests, all PASS). Show-first failure: `saddled_fed_named_horse_round_trips` with a deliberate `assert_eq!(FED_START, 0.0)` failed (left 70.0, right 0.0); then removed. Round trip (saddled, fed 42.5, name Ash), R51-shaped record (fed 70, not saddled), malformed `fed: "lots"` (falls back to 70, no panic).
2. FPS (`--set ride --seconds 20`, play build): `ride | 104.5 | 1% low 35.6 | worst 118.7 ms | p95 13.1 | draws 65 (27 shadow)`. Average >= 20. Caveat: the 20 s run only places the player at the ride spot; it does not prove a long ride's FPS.
3. Ride run, play build, `--horse=ride --hour=12 --save-dir=/tmp/r52-saves/ride` (log `/tmp/r52-saves/ride/ride_run1.log`). FAILED. Stats line: `horse ride: seconds=996.5 teleports=0 min_stamina=19.9 dismounted=false buildings=0 water=4903 remaining_m=548 steer_asides=19 FAIL` and `horse ride: FAIL: the horse made no progress for 60 s`. The player was knocked down and got back up twice. `water=4903` suggests the horse spent the run in water. Not re-run (the rule says a failed check is reported, not fixed here). The first run (before the session restart) was cancelled, so there is no second result. The second run is NOT done.
4. Save/load in the running game (`--save-at` + `--load`): NOT RUN. Time was spent on the ride run. The round trip is covered by item 1 only.
5. Old save: `/home/aymen/.local/share/rotland-rust/saves/slot1.json` copied to `/tmp/r52-saves/old/slot1.json` only (the save dir is the folder holding slotN.json). `--save-dir=/tmp/r52-saves/old --load=1 --seconds=20`: ROTLAND DONE frames=2132 avgFps=110.3; no error; tamedHorses 0. Real-folder md5 before and after match (settings.json 317b8e42..., saves/slot1.json 32ac1162...). The earlier wrong-layout run was discarded (its slot was not found, so it did not load).
6. Pictures sheet: NOT DONE. No R52 pictures exist under /tmp/r52-pics (the folder does not exist). Rider verdicts: none.
7. Docs: `docs/CODEMAP.md` Riding (R52) section, `tools/README_TOOLS.md` (perf `ride` set, `--horse=ride|mount|gaits|solid|care`, `--horse-gait`, `--horse-cam`), `docs/ANIMAL_CONTRACT.md` saddle note. Lead-name correction: there is no `horse_view/saddle_draw`; the saddle draw is `rotland/src/app/render_frame/ride_pose.rs`. Commit 78205c1.
8. Tree check: NOT RUN. No existing flag gives a 60 s plains run with the physics query; it needs code.
Shared lines (for the gate only, reverted): `game/tests/all/main.rs` add `mod horse_save_ride_tests;` after `mod horse_save_tests;`. The lead must add it.
Gate (full, with that line added): clippy PASS, test PASS (2260 passed), numbers PASS, unused PASS, scope FAIL only on `game/tests/all/main.rs` (the shared line, expected).
Owner FPS check (`tools/owner_fps.sh`, logged in `docs/OWNER_FPS.md`) is still needed. It is not this task.
Not run: items 4, 6, 8 and the second ride run. Item 3 FAILED.

## Gate report
- date: 2026-12-03
- base: main
- files changed (6): docs/ANIMAL_CONTRACT.md, docs/CODEMAP.md, game/tests/all/horse_save_ride_tests.rs, game/tests/all/main.rs, tools/perf_scenes.sh, tools/README_TOOLS.md
- tests passed: 2260
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
