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
- Shared line for the lead (reverted in my branch, so it is NOT in my commit): in `rotland/src/main.rs` add, after the line `mod distress_play_tests;` (which has `#[cfg(test)]` above it):
  `#[cfg(test)]`
  `mod job_save_tests;`
  Without `#[cfg(test)]` clippy fails with 4 unused-function warnings (checked).
- Gate run (with that line in place, then reverted): clippy PASS (0 warnings); test PASS, 2736 passed (includes the 3 `job_save_` tests); unused PASS; numbers PASS. The only FAIL is `scope`: `rotland/src/main.rs` is outside my Files list. That is the shared line above, so the lead's merge clears it. Full gate: `GATE: FAIL (checks)`, for that reason only.
- Pure test (`rotland/src/job_save_tests.rs`, 3 tests): `job_save_old_save_keeps_bounty_guild_and_rescued` (old save made by the camp save code with the `distress` key removed, `rescued_ids` in `guild`, written to JSON and read back: no warnings, bounty and guild task still active, rescued spot 1 restored, distress empty); `job_save_tracker_shows_two_rows_under_the_cap` (`job_rows` gives 2 rows, Bounty then Guild; cap 4 from `data/jobs.json` `trackerMaxRows`); `job_save_resave_keeps_rescued_ids_in_guild_entry`. Note: the old save is built by the new code with the key removed, not a real pre-R60 file; the real old file has no active jobs (see below).
- Docs: `tools/README_TOOLS.md` (new section "Job board test flags (R60)"), `docs/CODEMAP.md` (new section 3b "Job board (R60)"). STATUS and DECISIONS not touched.
- Play build: `cargo build --profile play` OK (1m 34s).
- Camp FPS, average: 103.6 (1% low 63.8, p95 12.0 ms), `tools/perf_scenes.sh --set camp --seconds 30 --bin target/play/rotland` (the play build, not release; the GPU reported is Intel UHD Graphics CML GT2). Output: `/tmp/claude-1000/-home-aymen--t3-worktrees-rotland-rust-t3-11d5499b-52d7dbf154c3b05e/d201cbe9-c729-47c0-8f17-028c669a5ec3/scratchpad/fps_camp.md`.
- Old save COPY: copied `~/.local/share/rotland-rust/saves/slot1.json` (Nov 26, md5 32ac1162...) to `/tmp/r60-saves-copy/`; ran `--load=1 --camp-screen=bounties --job-tab=field`. No warning in the log; the Field tab lists 4 offered tasks. The real file has NO active bounties and NO active guild tasks, and no `distress` key, so the "keeps active jobs" part is covered only by the pure test. Real folder unchanged (same md5 after the runs).
- Pictures, folder `/tmp/r60-pics/`, sheet `/tmp/r60-pics/r60_sheet.jpg` (all looked at):
  - `camp_board_quick.png`: fine. Two columns, Taken (0/2), "No active bounties."
  - `camp_board_field.png`: defect (see below).
  - `camp_board_radio.png`: fine. "Accepted 1 of 3", Sarah Jenkins and Elena Rostova Offered, Mark Vance Accepted with Abandon.
  - `hub_jobs_radio.png`: DEFECT: opened on Quick Bounties, not Radio. `--job-tab` only sets the camp board (`rotland/src/app/startup.rs:168-178`), not the hub.
  - `tracker.png`: HUD row "Rescue Mark Vance 0/1" at top right. Fine. No guild or bounty row (none active).
  - `map_pins.png` (`--hub=map --job-demo`, camp): no job pin visible; the radio pin is probably off the picture (thin line from camp points south). No "No known ..." note.
  - `map_pins_at_survivor.png` (`--tp-rescue --job-demo --hub=map`): shows Blackwater with several gold "?" discs; not explained by the legend; cannot confirm they are the job pins (job pins draw as red rings per `rotland_ui/src/map_ui/draw.rs:179`, none seen).
  - `old_save_field.png` (old save copy): loads and shows the Field tab; 0/3 active.
- Defects and oddities (not fixed, no new features):
  1. `--job-tab` is ignored with `--hub=...` (hub Jobs tab always opens on Quick). So the hub Radio tab is NOT verified by any picture.
  2. Field tab: the last card ("Explore Blackwater") has its Accept button cut off at the bottom of the list; no visible scroll cue.
  3. Field tab: two different tasks both titled "Guild Timber Reserve" (Deliver 5 wood, Deliver 8 wood). Maybe old data naming; check.
  4. Map screen (hub): the top tab row and the bottom "Close (Esc)" button are cut off at the window edge in both map pictures.
  5. Map legend text (bottom of the map) has no line for the job pin or for the gold "?" discs.
  6. Not verified in any picture: a Clear pin, a "No known house on the map yet" note, an Explore pin, a hub Radio tab. There is no flag that accepts a guild task; `--job-demo` takes the first radio call only.
  7. Hub "Quick Bounties" subtitle still says "Take and claim bounties at the bounty board" (old wording).
  8. Stale comment: `rotland/src/app/test_flags/mod.rs:160` says `--job-demo` adds one job of each kind; the code accepts one radio call only (`job_apply.rs`).
- Still open for the owner's play test: the Radio tab in the hub, the Clear and Explore pins, the "No known" note, the Field list scroll (defect 2).

## Gate report
- date: 2026-12-05
- base: main
- files changed (5): docs/CODEMAP.md, rotland/src/job_save_tests.rs, rotland/src/main.rs, tasks/R60-09-docs-checks.md, tools/README_TOOLS.md
- tests passed: 2736
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
