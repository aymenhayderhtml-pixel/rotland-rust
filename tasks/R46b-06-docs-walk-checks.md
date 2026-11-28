# R46b-06: Walk test through both tunnels, docs, and the round checks

Test: subway_tunnel_walk

Wave 3, runs AFTER 05 is merged and the lead has run one build. Read first: `tasks/R46b-common.md` (whole) and the Worker notes of 01-05. Style: `tasks/R46a-06-docs-walk-checks.md`.

Files: game/tests/all/subway_walk.rs, game/tests/all/subway_tunnel_walk.rs, game/tests/all/subway_walk_support.rs, docs/WORLD.md, tools/README_TOOLS.md, tasks/R46b-06-docs-walk-checks.md

Owns:
- `game/tests/all/subway_tunnel_walk.rs` (NEW): the headless tunnel walk tests (Part 1).
- `game/tests/all/subway_walk_support.rs` (NEW): the shared helpers for both walk test files (`ground_world`, `station`, `walk_along`, `WalkLog`), moved out of `game/tests/all/subway_walk.rs`. Do NOT edit `subway_walk.rs` (R46a) except to switch its helper calls to `subway_walk_support` if you move them; say which in Worker notes.
- `docs/WORLD.md` (ONLY a short "R46b subway tunnels" section, under 30 lines).
- `tools/README_TOOLS.md` (ONLY four lines: `--metro=tunnel`, `tunnel_door`, `tunnel_wreck`, `tunnel_dark`, like the R46a lines).

Not owned: anything else. Do NOT edit `docs/STATUS.md`, `docs/PLAN_1.1.md`, `docs/DECISIONS.md` (the lead does those). Test files are one program per crate: the lead adds `mod subway_tunnel_walk; mod subway_walk_support;` to `game/tests/all/main.rs`.

Read:
- `game/tests/all/subway_walk.rs` (R46a: `ground_world` :91, `walk_to_platform` :113, `WalkLog`, the 3 tests at :176-201) for the setup style.
- `physics/src/mover.rs` (`CharacterMover::new(radius, height)`, `move_and_slide`, `on_floor`, `max_step_height`).
- `world/src/metro/tunnel.rs`, `tunnel_walk.rs` (03) for `subway_tunnels`, `tunnel_walk_path`, `tunnel_colliders`.
- `world/src/metro/subway_walk.rs` (`station_colliders_open` from 05).

## Part 1: the walk test (`game/tests/all/subway_tunnel_walk.rs`)
Headless. No window, no models pack. Same physics setup as R46a (`ground_world`: flat ground chunks at `ground_y` with the shaft holes via `add_ground_chunk_with_holes_deferred`, `station_colliders_open` for the station, `tunnel_colliders` for the tunnel, `update_broad_phase()`).
1. Build the metro layout the way `climb_tests.rs` does, then `subway_stations(layout)` and `subway_tunnels(&stations)`.
2. Walk route (`route(from_station, tunnel, to_station)`): (a) a point on the `from` platform 4 m inside its open end; (b) the tunnel mouth; (c) `tunnel_walk_path(t)` (the walk path goes through the wreck gap); (d) the far mouth; (e) a point on the `to` platform 4 m inside its open end.
3. Walk with `move_and_slide` (horizontal wanted velocity 2.5 m/s toward the next waypoint, gravity, `dt` = 1/60), mover radius 0.35 m, height 1.8 m. Reach the next waypoint within 0.4 m, then the next, until the `to` platform point is within 1.0 m.
4. Pass when the mover reaches the `to` platform point with y within 0.3 m of `platform_floor_y` and `on_floor` true, within `tunnelWalkLimitS` (120 s, data) simulated seconds. Fail with the waypoint index and (x, y, z) where the walk got stuck.
5. Tests (names exact, so the checks can find them):
   - `walk_centre_to_west_through_the_tunnel` (the route above).
   - `walk_centre_to_east_through_the_tunnel`.
   - `walk_never_leaves_the_tunnel_floor_or_rises_to_the_street` (y never above `ground_y - 1.5` while in the tunnel, never below `platform_floor_y - 0.5`).
   - `straight_line_through_the_wreck_is_blocked` (walk a straight line at lateral 0 through the wreck centre: it must stop short of the wreck (the mover never gets past the wreck's near face). This proves the wreck is a real block.)
   - `walk_into_the_service_room_through_the_door` (from the walkway, to the room centre; `on_floor`, inside the room rect).
6. Put the whole walk in one helper `walk_route(route, limit_s) -> Result<WalkLog, String>` so the tests stay short. Numbers from data only (03 API). The test may use `// new: DECISIONS 2026-11-28` for the 2.5 m/s speed and the 1.0 m and 0.4 m reach distances.
7. The R46a walk test file must still pass unchanged (`subway_walk` filter).

## Part 2: docs and tool lines
- `docs/WORLD.md` "R46b subway tunnels": under 30 lines, short sentences, numbers from `data/subway.json` `tunnels` and `data/subway_dark.json`: the two tunnels (`centre_west`, `centre_east`), the bore (6 m x 3.2 m, 8 m under the street), the walkway side, the wreck and the gap (0.9 m), the service rooms and the loot tables (`metro_tunnel_service`, `metro_tunnel_wreck`), the 6 POI groups, the dark rule (tunnel bores count as underground), the walk test name.
- `tools/README_TOOLS.md`: four lines, one per new flag.

## Part 3: the round checks (run by the lead after this task's gate, NOT by this worker)
Build the owner binary once: `flock /tmp/rotland-heavy.lock cargo build --profile play` (writes `target/play/rotland`). Pictures to `/tmp/r46b/`, always `--save-dir=/tmp/r46b-saves`, under `flock /tmp/rotland-heavy.lock`. Look at every picture.
1. **Pictures, one per flag** (`--metro=<flag> --hour=<spot hour> --shot=/tmp/r46b/<flag>.png`):
   - `tunnel`: the bore, rails, walkway on one side, cable trays, dead lamps, puddles, the far mouth in the dark.
   - `tunnel_door`: the service door on the far wall, the room colliders behind it, rubble side pile.
   - `tunnel_wreck`: the tilted car, the gap on the walkway side, rubble, the crawl gap.
   - `tunnel_dark`: pitch dark, flashlight OFF.
   - Map (`--map --metro=core`): dashed tunnel lines between the three stations; no line hides a label.
   - Train fix: `--metro=subway_train` (R46a flag): the car inside is no longer solid blue.
2. **Walk (test run):** `cargo test subway_tunnel_walk` passes (Part 1), and `cargo test subway_walk` still passes. The walk is the test; say so in the summary.
3. **Dark (stats):** `--metro=tunnel_dark --hour=23 --frames=120 --stats=/tmp/r46b/dark.json`: `underground` true, `subwayTunnel` `centre_west`. `--metro=subway --hour=12 --stats=/tmp/r46b/street.json`: `underground` false, `subwayTunnel` null.
4. **Old save:** `cargo test pre_r46a_save` still passes (no save key added).
5. **Zombies:** `--metro=tunnel --hour=12 --frames=120 --stats=/tmp/r46b/tunnel.json`: the tunnel groups asleep (`zombies` count 0 near them). One more run with the player moved to a group (the flag's pose is 3 m from it): they wake.
6. **Golden:** `world/tests/golden.rs` UNEDITED and green (`git diff --stat -- world/tests/golden.rs` empty). If it fails, report the chunk and the path; do not edit the golden file.
7. **FPS (the changed area only):** `tools/perf_scenes.sh --set metro --seconds 20 --bin target/play/rotland --out /tmp/r46b/perf_after.txt`. Pass = **average FPS at least 20**. The 1% low is information only. Before the round, the same on main: `/tmp/r46b/perf_before.txt` (Phase 0, the lead runs it). If the average is under 20: cut tunnel prop counts in `data/subway.json` (signal lights, puddles) first; never strip the city.
8. **Tests:** `cargo test` passes; the count is above the R46a count (1691). Say the number.
9. **Ground stays green; nothing floats or sinks.** Look at the street above a tunnel in the `subway` picture (the ground is still grass).

## Done when
`tools/gate.sh --task tasks/R46b-06-docs-walk-checks.md` ends `GATE: PASS`. Fill `## Worker notes` with: the test names, the helper move (Part 1 last line), the doc line count, the tool lines added, and anything you could not check.

## Worker notes

## Gate report
