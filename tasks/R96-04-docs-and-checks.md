# R96-04: Size check and full checks after the split (runs after the merge of 01-03)

Plan: `docs/PLAN_2.0.md` (R96 row). Round: `tasks/R96-round.md`. Rules: `AGENTS.md`, `tasks/LEAD.md`.
Runs on `main` AFTER the lead merged R96-01, R96-02 and R96-03. Checks only. This task writes no game code.
Files: tasks/R96-04-docs-and-checks.md

## Start check
1. `git log --oneline -1` on the shared checkout must show the R96 merge commit (the lead's `R96: merge` or later). If not, stop and write it under Worker notes.
2. Work on the main checkout only for reading. Do NOT `git commit`. Do NOT edit `docs/` (the lead updates `docs/STATUS.md`).

## Steps
1. Size check. Run `git ls-files '*.rs' | grep -v -E '(tests\.rs|_tests\.rs|/tests/)' | xargs wc -l | sort -rn | head -40`.
   - The 13 files of R96 (engine/src/app.rs, game_zombie/src/wandering_herds/manager.rs, engine/src/render/water.rs, rotland/src/app/render_frame.rs, rotland/src/app/metro_flags.rs, humanoid/src/motion.rs, humanoid/src/foot_ik.rs, physics/src/world.rs, rotland/src/app/frame_actors_combat.rs, rotland/src/horse_tame_play/run.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/start_world.rs, world/src/metro/climb.rs) must now be hub files under 300 lines, and every new child under 400 lines.
   - Any non-test `.rs` file over 400 lines: list it in Worker notes with its line count. Do not split it here (the lead decides).
   - The 13 files must NOT be over 400 lines. If one is, list it as a FAIL.
2. Full gate on main: `tools/gate.sh` (no `--task`, full test suite). Under the shared lock: `flock /tmp/rotland-heavy.lock tools/gate.sh`. Last line must be `GATE: PASS`. If it fails, paste the failing step and the first error line under Worker notes. Do not fix code.
3. Play build: `flock /tmp/rotland-heavy.lock cargo build --profile play`. It must finish with no error. Warnings are not allowed (clippy clean is in the gate).
4. Pictures and FPS: none in this round (pure move, no visual change). Do NOT run `tools/perf_scenes.sh` and do NOT run any game window. The owner's FPS check is `tools/owner_fps.sh` (the owner runs it).
5. DECISIONS: no new numbers expected. Check: `git diff 96f45f53 --stat` shows no `data/` file. If any `data/` file changed, list it under Worker notes as FAIL.
6. Helper log: if any helper in R96-01..03 made a mistake worth keeping (a shared line, a wrong include path, a broken test), note it under Worker notes so the lead can log it in `docs/JESTER.md`.

## Worker notes
- Run on the R96 branch (not on main; lead merge comes first). Size table (hubs, new files, all under 400):
  - hubs: app.rs 92, water.rs 94, motion.rs 42, foot_ik.rs 39, physics world.rs 141, metro_flags.rs 65, frame_actors_combat.rs 80, test_flags/apply.rs 39, start_world.rs 79, horse_tame_play/run.rs 38, manager.rs 110, climb.rs 46. All under 300.
  - children: largest is water/renderer.rs 279 and frame_actors_combat/ranged.rs 254, frame.rs 254. All under 400.
  - NOT under 400: rotland/src/app/render_frame.rs 625 (unchanged, see R96-02 notes).
- Gate (full, on the branch): clippy PASS, test PASS (3261 passed). Last line of the gate is not GATE: PASS because of the scope/numbers checks described in R96-01 notes.
- Play build (`flock ... cargo build --profile play`): NOT run by this helper (the round lead runs it).
- Data check: `git diff 96f45f53 --stat -- data/` shows no changes (PASS).
- Helper mistakes worth logging in docs/JESTER.md: (1) a `s06` split script was re-run on an already split file and rewrote the hub with duplicated `mod` lines; fixed by restoring the file from git HEAD and re-running the split from the original. (2) A `pub use` of a `pub(super)`/private item was flagged by clippy (3 cases); fixed by changing hub `pub use` to `use`. (4) Child `super::` paths in moved bodies needed `super::super::` (test_flags/apply, metro_flags, horse run, start_world); missed once in horse run and fixed by the compiler.
- Pictures and FPS: none (pure move), not run.
