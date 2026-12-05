# R60-04: map pins for accepted jobs (pure, wave 1)

Wave 1. Read first: `tasks/R60-common.md`, `game_camp/src/map/markers.rs` (whole, 104 lines), `game_camp/src/map/state.rs:14-60` (MapBuilding, MapState), `game_camp/src/map/mod.rs` (the `pub use` list), `rotland_ui/src/map_ui/draw.rs:160-200` (the marker match and the Bounty arm), `rotland/src/app/minimap_draw.rs:200-240` (the Bounty arm), `game/tests/all/map_buildings_tests.rs` (how markers are tested), `game/tests/all/main.rs` (only to see the mod list).

Test: job_pin

Files: game_camp/src/map/job_pins.rs, game_camp/src/map/markers.rs, game_camp/src/map/mod.rs, rotland_ui/src/map_ui/draw.rs, rotland/src/app/minimap_draw.rs, game/tests/all/job_pin_tests.rs, tasks/R60-04-job-pins.md

## Goal
Pins for accepted jobs that have a position: guild Explore (the town place), guild Clear (the nearest KNOWN building of that type), distress calls. A new `MapMarkerKind::Job`. Pure function, no game loop. The bounty pin (`markers.rs:80-86`) is NOT changed: it already shows for active clear-POI bounties.

## Do
1. `markers.rs`: add `Job` to `MapMarkerKind` (after `Car`, with a doc comment "Accepted job with a place (R60-04)"). Do not change `collect_markers`.
2. `job_pins.rs` (NEW, under 200 lines): `JobPinSources<'a>` and `job_pin_markers(src) -> (Vec<MapMarker>, Vec<String>)` exactly as in `tasks/R60-common.md` (section 04).
   - Explore: for each name in `explore_names`, find the place in `explore_places` with that name; a pin `MapMarker::new(Job, xz, "", false)` at its position `(x, z)`. Not found = a notice "Place <name> is not on the map".
   - Clear: for each building type in `clear_building_types`, the nearest `found` building (by distance from `player_xz`) with that `building_type`; pin at its `position`. None known = no pin and the notice "No known <type> on the map yet". Never pin a guessed spot.
   - Distress: each `distress_spots` entry gives a pin at `(x, z)` (ignore y).
   - Kill / Fetch have no pin (they are not in the sources at all).
   - Return order: explore, clear, distress.
3. `map/mod.rs`: `mod job_pins;` and `pub use job_pins::{job_pin_markers, JobPinSources};`.
4. `rotland_ui/src/map_ui/draw.rs` (match near `:173-179`): `game::MapMarkerKind::Bounty => ...` becomes `game::MapMarkerKind::Bounty | game::MapMarkerKind::Job => draw_bounty_icon(&painter, at)` (a Job pin draws like a bounty pin for now; a distinct icon is not needed).
5. `rotland/src/app/minimap_draw.rs` (Bounty arm near `:221`): same: `Bounty | Job` share the arm. Check the other `match` on `MapMarkerKind` in `rotland/src/app/minimap_draw.rs` and `rotland/src/app/minimap.rs` compiles.

## Tests (`game/tests/all/job_pin_tests.rs`, NEW; prefix `job_pin_`)
- `job_pin_explore_uses_town_position`.
- `job_pin_explore_unknown_place_gives_notice_not_pin`.
- `job_pin_clear_picks_nearest_known_building_of_type` (two `house_small` found at different distances; the nearer one).
- `job_pin_clear_with_none_known_gives_notice_and_no_pin`.
- `job_pin_clear_ignores_other_building_types`.
- `job_pin_distress_pins_each_spot_at_xz`.
- `job_pin_kind_is_job` and `job_pin_bounty_kind_unchanged` (collect_markers still gives `Bounty` for a clear-POI bounty; use the existing test helper pattern in `map_buildings_tests.rs`).
- `job_pin_no_sources_no_pins`.

## Do not
- No changes to `collect_markers` or its callers (R60-07 passes the pins to the minimap and the map screen). No save code. No UI beyond the two match arms.
- No logging in `game_camp`.

## Worker notes
- Files: `game_camp/src/map/job_pins.rs` (new; `JobPinSources`, `job_pin_markers`), `game_camp/src/map/markers.rs` (`MapMarkerKind::Job` after `Car`), `game_camp/src/map/mod.rs` (`mod job_pins;` and `pub use job_pins::{JobPinSources, job_pin_markers};`), `rotland_ui/src/map_ui/draw.rs` (`Bounty | Job` share the bounty icon arm), `rotland/src/app/minimap_draw.rs` (`Bounty | Job` share the bounty arm), `game/tests/all/job_pin_tests.rs` (new, 9 tests, all `job_pin_`).
- Notice strings (exact): `Place <name> is not on the map`; `No known <type> on the map yet` (`<type>` is the raw building type id, e.g. `gas_station`, not a display name; R60-07 may want to map it to a friendly word).
- Pins: Job pins have an empty `building_type`; nearest-building choice uses squared distance from `player_xz`; never a guessed spot.
- Lead-only line used to run the gate, then REVERTED (not committed): `game/tests/all/main.rs` add `mod job_pin_tests;` (put it next to `mod map_lake_tests;`). Without that line the 9 `job_pin_` tests are not compiled; the lead must add it at merge, or the tests silently don't run. Gate run with the line: 9 job_pin tests pass, clippy clean.
- Lead-only: none else. No `pub mod` or facade change needed (`game::map` glob already exposes `game_camp::map`).
- Environment note: a fresh worktree has no `assets/models.pack` (gitignored); the full gate's horse_ride tests failed until it was copied from `/home/aymen/Documents/rotland-rust/assets/models.pack`. Not committed.
- Open question: none for the owner; a Job pin draws the bounty icon for now (as the task says).

## Gate report
- date: 2026-12-05
- base: main
- files changed (7): game_camp/src/map/job_pins.rs, game_camp/src/map/markers.rs, game_camp/src/map/mod.rs, game/tests/all/job_pin_tests.rs, rotland/src/app/minimap_draw.rs, rotland_ui/src/map_ui/draw.rs, tasks/R60-04-job-pins.md
- tests passed: 2677
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
