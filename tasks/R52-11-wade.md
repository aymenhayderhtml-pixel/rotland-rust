# R52-11: the ridden horse wades rivers (0.9 m), the run plans its route, real-world checks, the ride run PASS

Owner decision (2026-12-03): the ridden horse WADES rivers. Measured: rivers are 0.80 m deep at every centre, so the old 0.6 m limit blocks every river except at bridges. Read first: `tasks/R52-common.md`, `tasks/R52-07c-ride-run.md`, `rotland/src/horse_ride/run.rs`, `rotland/src/horse_ride/motion.rs`, `data/horse_ride.json`.

Test: ride_play

Files: data/horse_ride.json, game_world/src/horses/ride.rs, game_world/src/horses/ride_run.rs, rotland/src/horse_ride/motion.rs, game/tests/all/horse_ride_tests.rs, rotland/src/horse_ride/run.rs, rotland/src/horse_ride/run_route.rs, rotland/src/horse_ride/run_stats.rs, rotland/src/horse_ride/route_plan.rs, rotland/src/horse_ride/tests.rs, rotland/src/horse_ride/tests_wade.rs, rotland/src/horse_ride/frame.rs, rotland/src/horse_ride/mod.rs, tasks/R52-11-wade.md

File notes: rotland/src/horse_ride/route_plan.rs (new, the scripted run's grid A*), rotland/src/horse_ride/tests_wade.rs (new, real-world wade tests), rotland/src/horse_ride/mod.rs (mod lines only, shared with R52-12), rotland/src/horse_ride/frame.rs (one hook: route planning and the stats depth), others as listed.

## Goal
1. `shallowMaxDepthM` 0.9 (was 0.6). Real-world proof: the ridden horse crosses the river on the camp -> Blackwater line near (2854, 694); the lake still blocks it before 0.9 m; the rider stays dry in 0.8 m water; getting off in the river neither traps nor drowns the player.
2. The scripted run's water verdict counts only frames deeper than `shallowMaxDepthM`.
3. The scripted run (test only) plans its route with a grid A* over the same blocked rules (depth, indoors, metro, slope over 1 m, limit 35 deg), then steers with real script keys to the waypoints. The steer-aside for props stays. If the horse cannot climb out of a river near a natural crossing, that is a game bug: report numbers.
4. `--horse=ride` in the play build prints `horse ride: PASS` (the run is long: >10 min).

## Do
1. `data/horse_ride.json`: `shallowMaxDepthM` 0.9; update `_why.water` (wade up to 0.9 m, the rider is dry, the lake blocks beyond). `game_world/src/horses/ride.rs` Default: 0.9 with the same `// data:` tag.
2. Tests: `game/tests/all/horse_ride_tests.rs` water cases (0.9 Some(0.6), 0.91 None). `rotland/src/horse_ride/tests.rs` water test comment (0.9, not 0.6). Show one failing assertion first (a test that would fail at 0.6).
3. `run_route.rs` `wet_state` takes the wade limit: water counts only deeper than it. `frame.rs` passes `cfg.shallow_max_depth_m`.
4. `route_plan.rs` (pure, closures for depth/indoors/metro/ground): grid A* (cell 10 m, edges sampled every 1 m; an edge is blocked when a sample is blocked or the uphill grade over a 1 m step is above tan 35 deg), bounded box with margin, string-pulled with line-of-sight checks. Returns waypoints or None. The run plans once, lazily, on the first frame (`RideRun::ensure_route`); no route = FAIL with a clear reason.
5. `run.rs`: `ride_keys` steers to the current waypoint (advance within 5 m), not straight at the town. Stall/steer-aside unchanged.
6. `tests_wade.rs` (names contain `ride_play`), real world `WorldGenerator::from_data_dir(42, paths::repo_path("data"))`:
   a. the horse crosses the river on the camp -> Blackwater line near (2854, 694): max depth reached is 0.7-0.9 m, speed factor 0.6 in the water, and the far bank is reached;
   b. walking into the lake stops at depth <= 0.9 m (+0.05 m tolerance);
   c. the seated rider is dry in 0.8 m water (`swim_zone_for_seated` and `water_for_player` with seated true: zone Land, no drowning); on foot the same spot is Shallow, not Deep (chest height 1.2 m);
   d. the landing 1 m left of the horse in 0.8 m water: zone Shallow, drowning 0, not Deep;
   e. the planner finds a route camp -> Blackwater; record its max uphill grade in deg and the points where it leaves the river bank (the 530-538 m town-side bank).
7. Run the gate: `tools/gate.sh --task tasks/R52-11-wade.md --quick` while fixing, then the full gate. Scope may fail only for the new task file (lead's shared-file rule).
8. Ride run: `flock /tmp/rotland-heavy.lock` `cargo build --profile play` (ROTLAND_REPO=$PWD), then `target/play/rotland --horse=ride --save-dir=/tmp/r52w/saves` in the background, log to `/tmp/r52w/ride.log`. Record the exact `horse ride:` lines.

## Do NOT touch
Other helpers' files: `gunsmith_play`, `horse_care_play`, `horse_ride/{drive,picture,fix_tests,solid_scene}.rs`, `frame_horses.rs`, `horse_view/{care_tick,sim}.rs`, `data/horse_care.json`. `docs/*`, `tasks/LEAD.md`, `AGENTS.md`, `CLAUDE.md`. Never write to a real save folder. No sounds. No subagents.

## Worker notes
(fill in: the numbers for 1-8, the shared lines added for the gate and reverted, the exact ride stats line, DECISIONS row text)

## Gate report
- date: 2026-12-03
- base: main
- files changed (13): data/horse_ride.json, game/tests/all/horse_ride_tests.rs, game_world/src/horses/ride.rs, game_world/src/horses/ride_run.rs, rotland/src/horse_ride/frame.rs, rotland/src/horse_ride/mod.rs, rotland/src/horse_ride/motion.rs, rotland/src/horse_ride/route_plan.rs, rotland/src/horse_ride/run_route.rs, rotland/src/horse_ride/run.rs, rotland/src/horse_ride/tests.rs, rotland/src/horse_ride/tests_wade.rs, tasks/R52-11-wade.md
- tests passed: 2266
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
