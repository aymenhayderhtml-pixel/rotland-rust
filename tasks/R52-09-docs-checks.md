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
(one line per item 1-8 with the numbers; the rider verdicts; the tree-check count; what you did not run)

## Gate report
