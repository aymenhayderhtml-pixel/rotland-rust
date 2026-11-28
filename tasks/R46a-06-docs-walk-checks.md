# R46a-06: Walk test, docs, and the round checks

Wave 3, runs AFTER 05 is merged and the lead has run one build. Read first: `tasks/R46a-common.md` (whole) and the Worker notes of 01-05. Style: `tasks/R45-06-flags-map-docs-checks.md`.

Files: game/tests/all/subway_walk.rs, docs/WORLD.md, tools/README_TOOLS.md, tasks/R46a-06-docs-walk-checks.md

Owns:
- `game/tests/all/subway_walk.rs` (NEW): the headless walk test (below). One test program per crate: this is a file in `game/tests/all/`, wired by the lead (`mod subway_walk;` in `game/tests/all/main.rs`).
- `docs/WORLD.md` (ONLY a short "R46a subway" section, under 30 lines: the three stations, the depths, the dark rule, the loot tables, the zombie groups, the cut, the old-save test).
- `tools/README_TOOLS.md` (ONLY five lines, one per new flag: `--metro=subway`, `subway_hall`, `subway_platform`, `subway_train`, `subway_dark`, like the R44/R45 lines).

Not owned: anything else. Do NOT edit `docs/STATUS.md`, `docs/PLAN_1.1.md`, `docs/DECISIONS.md` (the lead does those).

Read:
- `game/tests/all/` (an existing test that builds a `PhysicsWorld` and a `CharacterMover`, e.g. `flowfield_tests.rs` or `downed.rs`) for the setup style.
- `physics/src/mover.rs` (`CharacterMover::new`, `move_and_slide`, the fields used).
- `world/src/metro/subway_walk.rs`, `subway.rs`, `subway_cut.rs` (03) and `physics/src/world.rs` `add_ground_chunk_with_holes_deferred` (03).
- `rotland/src/app/metro_flags_r46a.rs` (01) for the five poses.

## Part 1: the walk test (`game/tests/all/subway_walk.rs`)
Headless. No window, no models pack. The test does what the game does for a station:
1. Build the metro layout the way the test fixtures do (see `world/src/metro/climb_tests.rs` for the fixture metro), get `subway_stations(layout)`, take the `centre` station.
2. Add the ground chunks around the station to a `PhysicsWorld` with `add_ground_chunk_with_holes_deferred` (heights = flat `ground_y`, holes = `cut_cells`), then `update_broad_phase()`. Add the station colliders with `add_static_tagged` (one per point set, from `station_colliders`).
3. Place the mover at the kiosk top (street level, 2 m from the kiosk edge, on the street side) and walk toward the stairs with `move_and_slide` (a horizontal wanted velocity of 2.5 m/s and gravity), `dt` = 1/60.
4. Pass when the mover reaches the hall floor (y within 0.3 m of `hall_floor_y`) and then the platform floor (y within 0.3 m of `platform_floor_y`), within 60 simulated seconds, with `on_floor` true at the end. Fail with the step where it stopped (x, y, z) so the report says where the walk got stuck.
5. Second test: the mover does not reach a point above the street (y never above `ground_y + 0.2` while underground) and never falls below `platform_floor_y - 0.5` (no fall through).
6. Third test: the same walk for `east` and `west` (both entrances: the second kiosk) reaches the platform.

Put the whole walk in one helper function (`walk_to_platform(station, from_kiosk_index) -> Result<WalkLog, String>`) so the test code stays short. Numbers from the data only (`data/subway.json` through the 03 API); the test may use `// new: DECISIONS 2026-11-28` for the walk speed and the 60 s limit.

## Part 2: docs and tool lines
- `docs/WORLD.md` "R46a subway": under 30 lines, short sentences, the numbers from `data/subway.json` and `data/subway_dark.json`.
- `tools/README_TOOLS.md`: five lines.

## Part 3: the round checks (run by the lead after this task's gate, NOT by this worker)
Build the owner binary once: `flock /tmp/rotland-heavy.lock cargo build --profile play` (writes `target/play/rotland`). Pictures to `/tmp/r46a/`, always `--save-dir=/tmp/r46a-saves`, under `flock /tmp/rotland-heavy.lock`. Look at every picture.
1. **Pictures, one per flag** (`--metro=<flag> --hour=<spot hour> --shot=/tmp/r46a/<flag>.png`):
   - `subway`: the kiosk on the street, the stairs visible, the sign, the canopy, the ground green.
   - `subway_hall`: ticket hall, turnstiles, booth, benches, posters, collapsed tiles, litter, flashlight cone on the walls.
   - `subway_platform`: the platform, the stopped train with open doors, the yellow edge, the rubble plug at the end.
   - `subway_train`: inside the first car, seats, grab poles, the door to the platform.
   - `subway_dark`: pitch dark, flashlight OFF, the hall barely visible.
   - Map (`--map --metro=core`): "Subway" labels on the three stations; no label hides another.
2. **Walk street -> platform (test run):** `cargo test subway_walk` passes (Part 1). Also one run with the game: `--metro=subway --seconds=...` is NOT a walk; the walk is the test. Say so in the summary.
3. **Dark (stats):** `--metro=subway_dark --hour=23 --frames=120 --stats=/tmp/r46a/dark.json`: `underground` true, `subwayStation` "centre". `--metro=subway --hour=12 --stats=/tmp/r46a/street.json`: `underground` false, `subwayStation` null.
4. **Old save:** `cargo test pre_r46a_save` passes (the save test in `save/tests/saves.rs`).
5. **Zombies:** `--metro=subway_hall --hour=12 --frames=120 --stats=/tmp/r46a/hall.json`: the station's POI zombies asleep (`zombies` count 0 until within 3 m of their floor), then awake when the player goes near (one extra run with the player at the platform).
6. **FPS (the changed area only):** `tools/perf_scenes.sh --set metro --seconds 20 --bin target/play/rotland --out /tmp/r46a/perf_after.txt`. Pass = **average FPS at least 20**. Do NOT report the 1% low as a pass or fail (owner rule). Before the round: `tools/perf_scenes.sh --set metro --seconds 20 --bin target/play/rotland --out /tmp/r46a/perf_before.txt` on main (the lead runs this in Phase 0). If the average is under 20: lower the station prop counts or the clutter in `data/subway.json` first; never strip the city.
7. **Tests:** `cargo test` passes; the count is more than the R45 count (1631).
8. **Nothing floats or sinks; the ground stays green** (pictures).

## Worker notes
Fill with:
- Files changed.
- The `mod` line for the lead: `game/tests/all/main.rs` (`mod subway_walk;`).
- Walk result (what you ran, the steps, the pass or fail numbers) if you ran it; if the walk was not run by you, say so.
- Anything the docs had to leave out.
