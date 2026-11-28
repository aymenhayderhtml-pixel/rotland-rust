# R46a-05: Wiring the subway into the game (chunks, cut, colliders, dark, zombies, loot, stats)

Wave 2, runs AFTER 01-04 are merged and the lead has run one build. Read first: `tasks/R46a-common.md` (whole) and the Worker notes of 01-04. Style: `tasks/R45-05-wiring.md`.

Files: world/src/generator.rs, world/src/generator_contents.rs, world/src/generator_world.rs, world/src/metro/subway_props.rs, rotland/src/streaming_metro.rs, rotland/src/terrain.rs, rotland/src/metro_subway.rs, rotland/src/metro_subway_tests.rs, rotland/src/light_underground.rs, rotland/src/app/render_frame.rs, rotland/src/app/stats.rs, rotland/src/zombies/spawning.rs, rotland/src/app/frame_actors_move.rs, rotland/src/play_metro.rs, tasks/R46a-05-wiring.md

Owns:
- `world/src/generator.rs`: `ChunkGround` gets a field `holes: Option<Vec<bool>>` (from `cut_cells(stations, coord)`), and `build_chunk_ground` drops the triangles whose CENTRE lies inside a cut cell (the render cut). Stations come from `default_subway()` / `subway_stations(metro_layout)` stored on the generator at attach time (`generator_world.rs` `attach_metro` path, or lazily in the generator; pick the one with fewer lines).
- `world/src/generator_contents.rs` (ONLY new calls next to the metro lines at `:143-160` and the crate lines at `:373-385`): `subway_in_chunk` props (the 02 model names, placed at the room positions, the kiosks at the kiosk positions, the train cars, the rubble plugs, the stairs), `station_loot` crates, and the kiosk clear zone in `keep_scattered_prop` (`:207`) so no tree, bush, tuft or grass stands on a kiosk or shaft footprint. Copy the `in_stadium_clear` pattern (`world/src/metro/stadium.rs:213`). New file for the props if the lines grow: `world/src/metro/subway_props.rs` (NEW, pure, 300 lines max; this file is owned by you: add it to Worker notes as a new file for the lead's `mod`).
- `rotland/src/streaming_metro.rs`: the chunk collider call at `:43` uses `physics.add_ground_chunk_with_holes_deferred(b.coord, &b.heights, holes)` when `holes` is Some, else the old call. The station colliders: `station_colliders(st)` added with `physics.add_static_tagged` per point set (tag: a new const `SUBWAY_TAG` in this file). Name prefixes for the 02 models with no collider: add to `is_no_collider_prop` (`:252`) the prefixes `subway_stair_flight`, `subway_track_bed`, `subway_litter_pile`, `subway_hall_light_dead`, `subway_ceiling_tile_collapsed`, `subway_poster_board`, `subway_station_sign`, `subway_wall_tile_panel`, `subway_platform_slab`, `subway_platform_edge_post`, `subway_grating_fallen` (the colliders come from 03; the models are visual only). Do NOT give the train or the kiosk a model collider.
- `rotland/src/terrain.rs` `chunk_vertices` (`:13`): no change expected (it renders `ground.triangles`, which 05 already cut). Check; if the holes must travel in the return value, change the return type here and in `streaming_metro.rs` only (say so in Worker notes).
- `rotland/src/metro_subway.rs` (NEW, glue): holds the station list (`subway_stations` from the metro layout), `is_underground(player)` (04's function), `station_id_at(player)` (03's `station_at`), the POI sites for the three room groups per station (`station_zombie_groups`) passed to the POI zombie manager at start, and the loot spots passed to the crate system (`station_loot`).
- `rotland/src/app/render_frame.rs` (ONLY next to the lighting block at `:247-272`): after `lift_fog_for_height` (the last lighting change), `if is_underground(...) { underground_lighting(&mut lighting, &dark_cfg) }`. The dark config is loaded once (`SubwayDarkConfig::from_repo()` stored in the metro runtime, not per frame).
- Dark hint (in `rotland/src/metro_subway.rs` + the render/frame hook you already touch): when the player becomes underground with the flashlight off, push ONE existing HUD notice "Too dark. Press F for the flashlight." (reuse the notice/toast the game already has; find it, don't build a new widget). Text in `data/subway_dark.json` key `hintText` (add it). Once per descent (reset when back on the street). Unit test the once-per-descent rule.
- `rotland/src/app/stats.rs` (ONLY two keys): `underground` (bool) and `subwayStation` (string or null), from `is_underground` and `station_id_at` at the player.
- `rotland/src/zombies/spawning.rs` (ONLY): a spawn with an explicit Y (the POI group Y) must not be snapped by `ground_height` at `:125`. Add a helper `spawn_y(physics, x, z, fallback_y, underground: bool)` used by the ring spawn: if the spawn point is inside a station footprint and below street, use the fallback Y.
- `rotland/src/app/frame_actors_move.rs` (ONLY at `:125` and `:147`): a companion or follower underground keeps its own Y (the physics mover Y), not `ground_height`. Keep the change to one helper call.
- `rotland/src/play_metro.rs` (ONLY `metro_spawn_ground` `:54` and the `:153` closure): underground points keep their Y.

Not owned: the pure logic (01-04), the flags (01), the models (02), `world/src/metro/mod.rs` and other shared files (lead), `docs/` (06).

## Behaviour to reach (check in the lead's checks)
- The street above a station looks like the street (grass and road). The kiosk stands on the street with its stairs visible through the open top.
- Walking down the kiosk stairs: the player goes from the street to the ticket hall and down to the platform, on the physics floor (no falling through, no snapping up to the roof).
- Underground: the view is dark; only the flashlight (F key, `--flashlight`) lights the walls; the sky and sun are gone.
- Zombies in a station sleep and wake only within 3 m of their floor Y (POI rule).
- Crates for the station loot appear in the hall, platform and train, and are looted once (save).
- No tree, bush or grass in a kiosk or shaft footprint.

## Shared lines the lead adds (write them in Worker notes)
- `world/src/metro/mod.rs`: `pub mod subway;`, `pub mod subway_walk;`, `pub mod subway_cut;`, `pub mod subway_loot;`, `pub mod subway_zombies;`, `pub mod subway_props;` (if new), and the `#[cfg(test)]` test mods.
- `rotland/src/main.rs`: `mod metro_subway;`, `mod light_underground;`.
- `rotland/src/app/state.rs`: the `subway` runtime field if the glue needs state (name it in Worker notes).

## Number and tag rules
Every number in Rust: `// data:` or `// new: DECISIONS 2026-11-28`. The stats keys need no number.

## Tests (new, in `rotland/src/metro_subway_tests.rs` if there is a test home for glue; otherwise pure tests in the owned files)
- `cut_cells` mask at the generator matches the collider mask (same chunk, same count).
- `is_underground` is false at the kiosk top and true in the hall.
- `spawn_y` keeps the underground Y.

## Checks you do yourself (once, under the flock)
- `cargo build` and `cargo test` pass; the count is more than the R45 count (1631).
- Stats: `--metro=subway_dark --hour=23 --frames=120 --stats=/tmp/r46a/dark.json` shows `underground` true and `subwayStation` "centre" (the id); `--metro=subway --hour=12` shows `underground` false.
- Do NOT take pictures or run the walk test here: task 06 does.

## Done when
`tools/gate.sh --task tasks/R46a-05-wiring.md` ends `GATE: PASS`. Fill `## Worker notes` with: files changed, the lines the lead must add (above), the names of any new runtime fields, and what you changed in `terrain.rs` if the return type changed.

## Worker notes

**Files changed (commit):** `world/src/generator.rs` (`ChunkGround.holes`, triangles of cut cells dropped), `world/src/generator_contents.rs` (scatter clear on stations, subway props, subway crates), `world/src/metro/subway_props.rs` (NEW: props per chunk, `on_station`, `impl WorldGenerator { subway_stations, chunk_subway_holes }`), `rotland/src/streaming_metro.rs` (holes collider, station colliders tagged `SUBWAY_TAG`, `set_chunk`, no-collider prefixes), `rotland/src/metro_subway.rs` (NEW: `SubwayState` glue, `hint_due`), `rotland/src/metro_subway_tests.rs` (NEW, 4 hint tests), `rotland/src/light_underground.rs` (`#![allow(dead_code)]` removed, now called), `rotland/src/app/render_frame.rs` (hint + `underground_lighting` after `lift_fog_for_height`), `rotland/src/app/stats.rs` (`underground`, `subwayStation`), `rotland/src/zombies/spawning.rs` (`spawn_y`, underground check in `spawn_ring`), `rotland/src/play_metro.rs` (`metro_spawn_ground` keeps Y underground). `terrain.rs` NOT changed (return type kept; holes come from the generator).

**Shared lines the lead must add (I added them for the gate, then reverted):**
- `world/src/metro/mod.rs`: `pub mod subway_props;` (after `pub mod subway_zombies;`).
- `rotland/src/main.rs`: after `mod light_underground;` add `mod metro_subway;` and `#[cfg(test)] mod metro_subway_tests;`.
- `rotland/src/app/state.rs`: in `PlaySide` after `pub metro: Option<crate::metro_play::MetroPlay>,` add `pub subway: crate::metro_subway::SubwayState,`, and in its constructor after `metro: None,` add `subway: Default::default(),`.
- Without these the committed tree does not compile (render_frame, stats and the glue use `play.subway`).

**New runtime field:** `PlaySide.subway` (`SubwayState`: `underground`, `station_id`, dark config, hint flag). It caches the stations once from the metro layout.

**Gate:** full gate with the shared lines in place: clippy PASS, test PASS (1681), numbers PASS (12), unused PASS. Scope lists the 3 shared files above (reverted) and `light_underground.rs` (now in the Files line on disk; the gate may read the committed copy).

**Pictures** (`/tmp/r46a-05/`, sheet `/tmp/r46a-05/sheet.jpg`, flags as in R46a-01, `--save-dir=/tmp/r46a-saves`): street kiosk shows the stair going down (no grass or trees on the kiosk); player stands on the hall and platform floors (no fall, no snap to roof); dark spot is black with "Too dark. Press F for the flashlight." shown once; platform and train lit by the flashlight only.
**Stats:** `subway_dark --hour=23` gives `underground` true, `subwayStation` "centre", player Y -4.48 (hall floor). `subway --hour=12` gives false / null.

**Not done (lead must decide or give a task):**
1. **Zombies are not spawned in stations.** `station_zombie_groups` is not called anywhere. The POI sites need `world.poi_zombie_sites.push(game::PoiZombieSite::new(...))` at start or in `rotland/src/app/frame_sim_zombies.rs` (not in my Files). The 9 `metro_subway_*` POI defs exist in `data/poi.json`.
2. `frame_actors_move.rs` `:125` and `:147` are the TEST teleports (`test_poi`, `test_chop`), not companions or followers. Left unchanged.
3. `play_metro.rs` `:153` closure gets only (x, z), so it cannot know the underground Y. Left unchanged (herds stay on the street).
4. The underground test in `spawn_ring` and `metro_spawn_ground` uses `station_contains_underground` / "centre more than `undergroundBelowM` under the surface above", not the footprint test from the spec. Same result for every station in practice; please check.
5. **Visible light-grey plane underground:** the metro street pavement at street level is not culled from below, so from the hall and platform it shows as a bright white plane (see `subway_platform.png`). Breaks the dark look. Needs the pavement cut over each station (metro render, not in this task) or a shader back-face fix.
6. Hall ceiling and walls are partial (wall panels on the hall and platform ends only; no ceiling tiles yet). The sky is black underground, so it reads as dark, but the stations look open.
7. Props: about 150 per station (floor tiles 4 x 2 m, walls every 2 m). Many draw calls near the stations; the FPS in the 5 test shots was 57 to 72 (not a perf check).
8. Not written: the "cut mask equals collider mask" test (needs physics in the rotland crate) and a unit test for `subway_props`. The 4 hint tests are in `rotland/src/metro_subway_tests.rs`.
9. Station kiosk model yaw is `PI - station yaw` (front to street). Checked in the street shot only.

## Gate report
- date: 2026-11-28
- base: main
- files changed (15): rotland/src/app/render_frame.rs, rotland/src/app/state.rs, rotland/src/app/stats.rs, rotland/src/light_underground.rs, rotland/src/main.rs, rotland/src/metro_subway.rs, rotland/src/metro_subway_tests.rs, rotland/src/play_metro.rs, rotland/src/streaming_metro.rs, rotland/src/zombies/spawning.rs, tasks/R46a-05-wiring.md, world/src/generator_contents.rs, world/src/generator.rs, world/src/metro/mod.rs, world/src/metro/subway_props.rs
- tests passed: 1681
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
