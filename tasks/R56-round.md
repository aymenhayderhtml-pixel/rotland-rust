# R56 round: Broken loops (helpers + lead)

Rules: `tasks/LEAD.md`, `tasks/R56-common.md`. Decisions: `docs/DECISIONS.md` (2026-12-04 R56 row). Plan: `docs/PLAN_1.3.md` (R56 row, trap 4).

## Waves (no two tasks in one wave share a file; at most 4 helpers run at once)
| Wave | Task | What | Files (short) | Runs |
|---|---|---|---|---|
| 1a | R56-01 | `--broken-loops=` poses for all 5 loops, `MapMarkerKind::Car` + car icon | `rotland/src/app/test_flags/{broken_loops,broken_loops_tests,mod,apply}.rs`, `game_camp/src/map/markers.rs`, `rotland_ui/src/map_ui/{draw,draw_icons}.rs`, `rotland/src/app/minimap_draw.rs` | slot 1 |
| 1a | R56-02 | Dirty water: E fills in shallow river water or at the lake shore; boil chain tests | `rotland/src/app/{water_fill,frame_water}.rs`, `rotland/src/app/frame_world/world_prompts.rs`, `game_player/src/swimming.rs`, `game/tests/all/swimming_tests.rs` | slot 2 |
| 1a | R56-03 | Parked cars at gas stations and houses (existing rules), clear-spot check, solid colliders tests | `game_player/src/vehicles/{poi_cars,mod,manager}.rs`, `rotland/src/app/{frame_cars,frame_sim}.rs`, `game/tests/all/poi_cars_tests.rs`, `data/vehicles.json` | slot 3 |
| 1a | R56-04 | Deliver bounties: progress from the bag, turn-in takes items | `game_camp/src/bounties/{progress,manager,turn_in,mod}.rs`, `rotland/src/camp/actions.rs`, `rotland/src/app/frame_ui/{camp,hub}.rs`, `game/tests/all/bounties_tests.rs` | slot 4 |
| 1b | R56-05 | Magazine: save every gun's rounds, restore on load | `rotland/src/shooting/{mod,tests_magazine}.rs`, `rotland/src/play.rs`, `rotland/src/app/{save_load,start_world}.rs` | slot 1 or 2, when the first 1a helper finishes |
| 2 | R56-06 | Death-spot pin set at 3 death sites; parked-car pins (feed, save, markers) | `game_camp/src/map/{state,markers}.rs`, `rotland/src/app/{frame_sim_player,frame_cars}.rs`, `rotland/src/downed_play.rs`, `rotland/src/poi_links.rs`, `game/tests/all/map_pins_tests.rs` | alone (after 1a + 1b merged) |
| 3 | R56-07 | Pictures, changed-scene FPS (`cars` set), magazine save/load, old-save copy, docs | `tools/perf_scenes.sh`, `tools/README_TOOLS.md`, `docs/CODEMAP.md`, `tasks/R56-07-docs-checks.md` | alone (after 2 merged) |

## Overlap proof (wave 1)
- 01 owns: `test_flags/{broken_loops*,mod,apply}.rs`, `game_camp/src/map/markers.rs` (enum only), `rotland_ui/src/map_ui/{draw,draw_icons}.rs`, `rotland/src/app/minimap_draw.rs`.
- 02 owns: `rotland/src/app/{water_fill,frame_water}.rs`, `frame_world/world_prompts.rs`, `game_player/src/swimming.rs`, `game/tests/all/swimming_tests.rs`.
- 03 owns: `game_player/src/vehicles/*` (poi_cars, mod, manager), `rotland/src/app/{frame_cars,frame_sim}.rs`, `game/tests/all/poi_cars_tests.rs`, `data/vehicles.json`.
- 04 owns: `game_camp/src/bounties/*`, `rotland/src/camp/actions.rs`, `rotland/src/app/frame_ui/{camp,hub}.rs`, `game/tests/all/bounties_tests.rs`.
- 05 owns: `rotland/src/shooting/*`, `rotland/src/play.rs`, `rotland/src/app/{save_load,start_world}.rs`.
- Pairwise disjoint: yes (no path appears in two lists).
- Wave 2 (06) touches `game_camp/src/map/markers.rs` (01 added the enum variant; 06 fills it) and `frame_cars.rs` (03 done). Runs alone, so no clash.
- Wave 3 (07) only docs and scripts.

## Lead-only shared lines (lead adds at merge, text in Worker notes)
- **Wave 1 merge**:
  - `rotland/src/app/mod.rs`: `mod water_fill;` (02).
  - `game_player/src/vehicles/mod.rs`: `pub mod poi_cars;` is owned by 03 (not shared).
  - `game/src/lib.rs` and `game_player/src/lib.rs`: re-export `poi_cars` items (03 Worker notes gives the exact line).
  - `game/tests/all/main.rs`: `mod poi_cars_tests;` (03), later `mod map_pins_tests;` (06).
  - `game_camp/src/bounties/mod.rs`: owned by 04 (not shared).
- **No edits** to `rotland/src/app/state.rs` or `rotland/src/main.rs` in R56 (pins live in `play.map`, shooting in `play.shooting()`).

## Merge order
1. Wave 1a (01, 02, 03, 04) as they finish; wave 1b (05) as soon as a slot is free. Merge all five + shared lines. `tools/merge_wave.sh check`.
2. Wave 2 (06). Merge. `tools/merge_wave.sh check`.
3. Wave 3 (07). Merge. `tools/merge_wave.sh check`.
4. `tools/merge_wave.sh clean` once verified (only `main` remains).

## Lead checks at the end
- `tools/merge_wave.sh check`; `flock /tmp/rotland-heavy.lock cargo build --profile play`; `cargo clippy --all-targets` (0 warnings).
- Pictures (R56-07): car at the gas station on grass, not in a wall or water; car pin + death skull on the map; bounty progress and Claim; "Fill dirty water" E prompt; ammo HUD.
- Changed-scene FPS: `tools/perf_scenes.sh --set cars --seconds 30` (release): average >= 20 FPS at 1080p. Only that scene.
- Magazine save/load: rounds before save equal rounds after load (R56-07 step 5).
- Old save COPY loads in `/tmp/r56-saves` (real folders untouched, sha256 unchanged).
- `docs/STATUS.md` (R56 row for owner play test), `docs/PLAN_1.3.md` R56 row if needed, `docs/JESTER.md` for helper slips.

## Defaults the owner may tune after play test
1. Dirty water: E in shallow water or at the lake shore, 1 per press, cooldown 2.0 s (`data/swimming.json`). No container needed.
2. Parked cars: 35% of gas stations and houses (`data/vehicles.json` `spawnChance`), colours red and blue.
3. Map: death pin kept until the next death; parked cars pinned once seen within 60 m.
4. Bounties: progress shows live; turn-in takes the items.

## Known risks
- `R56-03` (cars): finding a clear spot needs a tree check; if no cheap tree query exists, use the lot and water checks plus ground flatness, and say so in Worker notes. Cars must never float or sink (ground under all 4 corners).
- `R56-02` (water): the lake shore check must not fire while swimming or driving (`Deep` zone is a no; caller checks driving).
- `R56-04` (bounties): `data_integrity.rs` allow-list text for dirty water stays true; if a test there fails, report it, don't edit that file.
- `R56-05` (magazine): old saves have an empty `magazines` map; their first gun must still start full (no regression).
- `R56-06`: `death_spot` is a pub field; set it only through `note_death`.

## Done when
- Owner plays: a deliver bounty can be finished and turned in (items leave the bag, money paid); dirty water fills at a river or the lake and boils at a campfire; a red or blue car sits by some gas stations and houses and blocks you; after save and load the pistol has the same rounds; the death skull shows where you died; parked cars show on the map; old saves load; average FPS >= 20 in the cars scene.
