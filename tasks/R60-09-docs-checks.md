# R60-09: docs, pictures, old-save copy, camp FPS, final checks (last, wave 4)

Wave 4 (after waves 1-3 are merged). Read first: `tasks/R60-common.md`, `tasks/R59-06-docs-checks.md` (same kind of task: copy its structure, its "How to see it" and its Worker notes style), `tools/perf_scenes.sh` (set list, `camp` line), `tools/README_TOOLS.md` (camp test flags section), `docs/CODEMAP.md` (job rows), `rotland/src/camp/persist.rs` (the save keys).

Test: job_save

Files: rotland/src/job_save_tests.rs, tools/README_TOOLS.md, docs/CODEMAP.md, tasks/R60-09-docs-checks.md

## Goal
Prove R60: an old save keeps every job; the three tabs, the tracker and the map pins look right; camp FPS average at least 20. Code changes only for a one-line fix a check shows is needed (write it in Worker notes; anything bigger is a FAULT line, not a fix).

## Do
1. Pure test `rotland/src/job_save_tests.rs` (NEW; prefix `job_save_`; lead adds `mod job_save_tests;` in `rotland/src/main.rs`):
   - Build an OLD save JSON in the test (no `distress` key) with: one active bounty (in `extra["bounties"]`), one active guild task and `rescued_ids: ["<id>"]` inside `extra["guild"]`. Load it through the camp load path (`camp/persist.rs` load function; grep its name) and check: the bounty is active, the guild task is active, the rescued id is restored, the distress state is empty, no warnings.
   - Then `job_rows(...)` (R60-03) over that loaded state gives 2 rows (bounty, guild) and the tracker cap is 4.
   - Save again and check `extra["guild"]` still has `rescued_ids` (the trap in `rotland/src/rescue_play.rs:61-69`).
2. Old save COPY (real folders untouched): copy the owner's newest save from `~/.local/share/rotland-rust` (read only) into `/tmp/r60-saves-copy/` and run the game with `--save-dir=/tmp/r60-saves-copy` loading it; check it starts without a warning and the Field and Quick tabs show the jobs. Never write to the real folder. If the owner's folder is empty, say so and skip this line.
3. Pictures (each with `flock /tmp/rotland-heavy.lock target/play/rotland --save-dir=/tmp/r60-saves --shot=/tmp/r60-pics/<name>.png` plus the flags; see `tasks/R59-06-docs-checks.md` "How to see it" for the exact form):
   - `camp_board_quick.png`: `--camp-screen=bounties --job-tab=quick`
   - `camp_board_field.png`: `--camp-screen=bounties --job-tab=field`
   - `camp_board_radio.png`: `--camp-screen=bounties --job-tab=radio --job-demo`
   - `hub_jobs_radio.png`: `--hub=bounties --job-tab=radio --job-demo` (the hub tab uses the same flag; if not, say so)
   - `tracker.png`: a run with `--job-demo` and the HUD visible (a camp with 1+ active guild task if the save has one)
   - `map_pins.png`: `--hub=map --job-demo`
   Look at EVERY picture. List defects in Worker notes. Build one sheet with `tools/pic_sheet.py`.
4. Camp FPS: `tools/perf_scenes.sh --set camp --seconds 30` (under `flock /tmp/rotland-heavy.lock`). Average FPS must be at least 20. Write the number in Worker notes.
5. Docs: `tools/README_TOOLS.md` gets the three new flags (`--job-tab`, `--job-demo`, `--camp-screen=jobs`); `docs/CODEMAP.md` gets the new modules (`game_camp/src/distress`, `game_camp/src/jobs`, `rotland_ui/src/camp_ui/jobs`, `rotland/src/distress_play.rs`, `rotland/src/app/frame_ui/job_view.rs`, `data/jobs.json`). Do NOT edit STATUS.md or DECISIONS.md (the lead does).
6. Final checks (the lead runs them too, record the numbers): `tools/gate.sh --task tasks/R60-09-docs-checks.md` (full gate, `GATE: PASS`), clippy 0 warnings, `cargo test` 0 failed, `cargo build --profile play`.

## Done when (report these in Worker notes)
- All tests pass (number), clippy 0 warnings, play build ok.
- Six pictures + sheet, each looked at; defects listed (or none).
- Camp FPS average (number, at least 20).
- Old save COPY: loads, no warning (or "no owner save found").
- Pure test `job_save_` passes.
- Still open (for the owner's play test): see round file "Owner choices".

## Do not
- No new features. No sounds. Do not run scripted runs over ~3 minutes (owner rule). Do not commit `assets/models.pack`.

## Worker notes
(fill in: numbers above, defects found, shared lines the lead must add: `mod job_save_tests;` in `rotland/src/main.rs`)

## Gate report
(the gate writes this)
