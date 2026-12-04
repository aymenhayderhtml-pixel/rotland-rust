# R56-06: map pins (death spot, parked cars) and the wiring they need

Wave 2 (runs alone, after Wave 1 is merged and the lead's shared lines are in). Read first: `tasks/R56-common.md` (section 5 and design default 5), `game_camp/src/map/state.rs` (all), `game_camp/src/map/markers.rs`, `game_camp/src/map/minimap.rs:120-140`, `rotland/src/app/frame_sim_player.rs:55-75,160-180`, `rotland/src/downed_play.rs:180-200`, `rotland/src/poi_links.rs` (pattern for "found" buildings), `rotland/src/app/frame_cars.rs`, `rotland/src/app/minimap_draw.rs:150-230`, Godot `scripts/World/WorldMap.cs:110-119`.

Test: map_pins

Files: game_camp/src/map/state.rs, game_camp/src/map/markers.rs, rotland/src/app/frame_sim_player.rs, rotland/src/downed_play.rs, rotland/src/app/frame_cars.rs, rotland/src/poi_links.rs, game/tests/all/map_pins_tests.rs, tasks/R56-06-pins-wiring.md

## Goal
1. The death spot pin is set where the player died (all three death paths), saved, and drawn.
2. Parked cars get a pin once the player has seen them (within `FOUND_RADIUS`), saved, drawn with the `Car` icon from R56-01.

## Do
1. **Death spot** (`game_camp/src/map/state.rs`):
   - `pub fn note_death(&mut self, xz: Vec2)` sets `self.death_spot = Some(xz)`. Test: a later death replaces it.
   - Call it at the three sites, using the player's XZ at the moment of death:
     - `rotland/src/app/frame_sim_player.rs:63` (`play_state.camp.on_death(...)` after the zombie death) and `:173` (drowned: use the player's position, not `Vec3::ZERO`; read `actors.player_ctrl` position before the call).
     - `rotland/src/downed_play.rs:194` (`ps.camp.on_death`): the downed player's position.
   - The pin is `play.map.death_spot` (`play.rs:86` holds `map`). Call `play_state.map.note_death(...)`, next to each `camp.on_death` call.
   - Keep `on_death` in `rotland/src/camp.rs:121` as it is.
2. **Parked car pins** (`game_camp/src/map/state.rs` + `markers.rs`):
   - `MapState.parked_cars: Vec<Vec2>` with `#[serde(default)]`-style handling in `to_save`/`from_save`: key `"parkedCars"` (array of `{x, z}`, same shape as `found`). Missing key = empty list (old saves load).
   - `pub fn note_parked_car(&mut self, xz: Vec2) -> bool`: push if not within 1.0 m of an existing entry; returns true when added.
   - `markers.rs`: in `collect_markers`, push `MapMarkerKind::Car` for each `parked_cars` entry (after Death, before Waypoint). Update the match arms the compiler needs.
3. **Feeding parked cars** (`rotland/src/app/frame_cars.rs` or `rotland/src/poi_links.rs`, your choice; one place only):
   - Each frame (or on chunk load) for every live car that is NOT driven (`Car::is_driven`), if its XZ is within `MapState::FOUND_RADIUS` (60 m, `state.rs:47-49`) of the player, call `note_parked_car(car_xz)`. Check with the cars already in the list is done inside `note_parked_car`.
   - Do not scan every frame if it costs much: run it once per 0.5 s (a timer on the play state, or a counter on `Cars`).
   - Cars that are driven or removed keep their pin (default: pins stay).
4. **Draw**: `minimap_draw.rs` and `rotland_ui/src/map_ui/draw.rs` already got the `Car` arm in R56-01 (check); make sure the minimap shows the car pin too (the minimap draws `collect_markers` results; check `minimap.rs:129,137`: the `pins` flag is only for Camp/Waypoint, keep Car unpinned).
5. **Tests** (`game/tests/all/map_pins_tests.rs`, NEW; lead adds `mod map_pins_tests;` to `game/tests/all/main.rs`; test names contain `map_pins`):
   - `map_pins_death_spot_is_set_and_replaced`: `note_death` twice -> the second position; `collect_markers` returns one `Death` marker at it.
   - `map_pins_death_spot_saves_and_loads`: `to_save`/`from_save` keeps it (the key `"death"` already exists, `state.rs:110`).
   - `map_pins_old_save_without_cars_loads`: JSON with no `parkedCars` key -> `parked_cars` is empty and `from_save` does not fail.
   - `map_pins_parked_car_pin_added_once`: `note_parked_car` twice at the same spot -> one entry, one `Car` marker.
   - `map_pins_parked_car_round_trip`: save then load keeps the car pin.
   - `map_pins_car_marker_kind_is_distinct`: `Car != Death`.
   - `map_pins_drowned_position`: a helper test that `note_death` is called with the given position (pure: test the function that picks the death XZ, if you add one: `pub fn death_xz(player: Vec3) -> Vec2` in `state.rs`).

## Do not
- No new save key for the death spot (it exists). Only `parkedCars` is new, optional on load.
- No change to what dropped items do on death (`game_core/src/difficulty/death_rule.rs`).
- No sounds. No change to the map's reveal or building logic.
- Do not edit `rotland/src/app/state.rs`, `rotland/src/main.rs`, `game/src/lib.rs` (lead).

## Worker notes
Files changed (my Files list only):
- `game_camp/src/map/state.rs`: `parked_cars: Vec<Vec2>` (`#[serde(default)]`, save key `parkedCars`, missing = empty); `MapState::note_death(xz)`; `MapState::death_xz(player: Vec3) -> Vec2` (an associated fn, so no lib.rs export needed); `MapState::note_parked_car(xz) -> bool` (merges within `PARKED_CAR_MERGE_M` = 1.0 m).
- `game_camp/src/map/markers.rs`: `collect_markers` pushes `MapMarkerKind::Car` per parked car, after Death and before Waypoint.
- `rotland/src/app/frame_sim_player.rs`: death pins at the zombie death (`play_state.map.note_death(death_xz(player))`) and at drowning (uses `p.position`, the player controller already borrowed in `step_water`).
- `rotland/src/downed_play.rs`: bleed-out death pin at the player's position (`actors.player_ctrl`).
- `rotland/src/app/frame_cars.rs`: `note_parked_car_pins(cars, player, map)` called from `car_ramming` every frame (cheap: a distance check over live cars, no timer needed). Added `mut` to the `play` parameter of `car_ramming`.
- `game/tests/all/map_pins_tests.rs` (new, 7 tests, all `map_pins_*`).
- Minimap and map UI already draw `Car` (R56-01 arms); the minimap `pins` flag still only covers Camp/Waypoint, so car pins are not edge-pinned.

Lead shared lines (add for the gate, then remove):
- `game/tests/all/main.rs`: `mod map_pins_tests;` (after `mod map_city_tests;`). Reverted in my branch.

Gate: clippy PASS, test PASS (2478 passed, `map_pins` 7 passed), numbers PASS, unused PASS. Scope FAILS only on `game/tests/all/main.rs` (the shared line above, expected).

Lead to do:
- `docs/DECISIONS.md` row for `PARKED_CAR_MERGE_M` (1.0 m, `// new: DECISIONS 2026-12-04`), which the numbers check does not see.
- `docs/DECISIONS.md` row for the death spot and the 60 m car pins if needed.

How to see it: `rotland --save-dir=/tmp/r56-saves --broken-loops=pins`. Not run in this task (no game run asked); the owner play test is the check.

Open questions:
- Car pins are per-frame, not every 0.5 s (cheap distance check). Say if the owner wants a timer.
- Parked car pins stay after the car is driven or removed (per design default 5).

## Gate report
- date: 2026-12-04
- base: main
- files changed (7): game_camp/src/map/markers.rs, game_camp/src/map/state.rs, game/tests/all/main.rs, game/tests/all/map_pins_tests.rs, rotland/src/app/frame_cars.rs, rotland/src/app/frame_sim_player.rs, rotland/src/downed_play.rs
- tests passed: 2478
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
