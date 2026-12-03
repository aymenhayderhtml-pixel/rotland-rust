# R52-07c: make the camp -> town ride run pass (stall at (381, 0), limit 1200 s, care tick, ride tests)

Wave after R52-07a (commit 3ff1b9b). Read first: `tasks/R52-common.md`, `tasks/R52-07-ride-wiring.md` (Worker notes of 07a), `rotland/src/horse_ride/run.rs`, `rotland/src/horse_ride/motion.rs`, `data/horse_ride.json`.

Test: ride_play

Files: data/horse_ride.json, game_world/src/horses/mod.rs, game_world/src/horses/ride.rs, game_world/src/horses/ride_run.rs, rotland/src/app/frame_horses.rs, rotland/src/horse_ride/drive.rs, rotland/src/horse_ride/mod.rs, rotland/src/horse_ride/motion.rs, rotland/src/horse_ride/run.rs, rotland/src/horse_ride/run_route.rs, rotland/src/horse_ride/run_stats.rs, rotland/src/horse_ride/tests.rs, rotland/src/horse_ride/tests_care.rs, rotland/src/horse_ride/tests_run.rs, rotland/src/horse_ride/tests_solid.rs, rotland/src/horse_tame_play/follow.rs, rotland/src/horse_view.rs, rotland/src/horse_view/care_tick.rs, rotland/src/horse_view/sim.rs, tasks/R52-07c-ride-run.md

## Goal
The scripted camp -> town ride passes (`horse ride: PASS`) with real input, no teleports, a stall fixed if it is a game bug, care hunger ticking in play, and the missing tests added.

## Worker notes
(filled by the helper)
