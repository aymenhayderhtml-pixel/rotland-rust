# R50 round: motor boat, lake island, river check (Haiku helpers, lead Claude)

Files: tasks/R50-*, docs/RIVER_BOATS.md, docs/DECISIONS.md (one row), docs/STATUS.md and docs/CODEMAP.md (R50-07 and the lead only)
Rules: `tasks/LEAD.md`. Style and facts: `tasks/R50-common.md` (owner choices, checked facts with file:line, shared names, data keys). Plan: `docs/PLAN_1.2.md` (R50 row, traps 3, 4, 7). Previous round: `tasks/R49-round.md`.
Neon is stopped (2026-11-30). The old Neon job files `tasks/R50-N1*.md` and `tasks/R50-shops-neon-notes.md` stay as history; `R50-N2.md` is replaced by the R50-0x files here.

**"LEAD FIXES" in `R50-common.md` and in the task files win over the rest of the text.** All merges go to the LOCAL branch `r50` (in `~/Documents/rotland-r50`), never to `main` before the owner's play test.

## Goal
1. A motor boat as a goal: wrecked on the lake island, repaired with bag items, fuelled with a fuel can, driven fast with an engine that zombies hear, damaged by zombies, can be repaired again.
2. One island in the lake with a fishing cabin, loot, zombies and wrecks; the map shows it.
3. River check: measured (`docs/RIVER_BOATS.md`). It passed: one free rowing boat on the `mire_creek` stretch (R50-08).

## Already done on `r50` (before this round, not played by the owner yet)
- Shop rewrite and N1 fixes (`tasks/R50-N1.md`, Neon). 1828 tests pass. The owner must still play shops: buy, sell, bank, repair, fit and remove an attachment on a gun.
- Car engine and horn noise reach zombies (commit `ec878a7`): `rotland/src/app/frame_cars.rs:62` -> `scream_noises` -> `frame_sim_zombies.rs:47`. No test for the car path yet (R50-06b adds one).
- Motor boat models (`tools/blender/boats/motor_boat.py`, commit `58d10e4`): `motor_boat`, `motor_boat_wrecked`. NOT in the baked pack yet (Step 0).
- River measurement (`docs/RIVER_BOATS.md`).

## Step 0 (lead, after R50-03 merges)
`flock /tmp/rotland-heavy.lock cargo run --release -p baker` in `/home/aymen/Documents/rotland-r50`. Then the pack has `motor_boat` and `motor_boat_wrecked`. Check with python: count of `b'motor_boat'` in `assets/models.pack` > 0.

## Waves (each wave: the files of its tasks must not overlap; the lead checks the Files lines first)
| Wave | Task | What | Files (short) | Runs with |
|---|---|---|---|---|
| 1 | R50-01 | motor rules, `data/motor_boat.json`, save fields | game_player/src/boats/{kind,motor_*}.rs, boats/{mod,save}.rs, data/motor_boat.json, game/tests/all/motor_boat_tests.rs | 02, 03, 04 |
| 1 | R50-02 | island shape and height (pure world) | world/src/lake/{island,config,layout,height,mod}.rs, data/lake.json, world/tests/lake_island_tests.rs | 01, 03, 04 |
| 1 | R50-03 | the `fishing_boat_wreck` model, motor boat look check and export points | tools/blender/boats/{fishing_boat_wreck,motor_boat}.py, build_r50_models.py, 3 .glb files | 01, 02, 04 |
| 1 | R50-04 | six test flags (standing poses), F1 buttons | rotland/src/app/test_flags/{mod,apply,boat,boat_tests,motor_flags,motor_flags_tests}.rs, dev_panel/boat_spots.rs | 01, 02, 03 |
| 2 | R50-05 | island content: cabin POI, props, wrecks, loot | world/src/lake/{island_content,island_place,place,mod}.rs, world/src/generator_contents.rs, data/island_content.json, world/tests/island_content_tests.rs | 06a |
| 2 | R50-06a | motor boat in the world: spawn, save, draw, repair and fuel E, found, map island and marker | rotland/src/{boat_world,boat_save,boat_repair}.rs, app/{frame_boats,start_world}.rs, app/render_frame/boats.rs, rotland_ui/src/map_ui/draw_lake.rs, game_camp/src/map/lake.rs, game/tests/all/motor_world_tests.rs | 05 |
| 2 | R50-09 | `boat_motor` clip (hand on the tiller) | tools/blender/characters/poses_boat.py, humanoid/src/boat_anim{,_tests}.rs, character export | 05, 06a |
| 3 | R50-10 | lower tiller and a natural driving pose | motor_boat.py, motor_engine.py, poses_boat.py, humanoid/src/boat_anim*, 3 .glb files | 06b |
| 3 | R50-06b | ride: drive, seated pose, engine noise, damage, HUD, all six flags, F1, motortrip | rotland/src/{boat_motor_ride,boat_motor_noise,boat_ride,boat_trip}.rs, app/{frame_actors_move,frame_sim}.rs, app/render_frame/boat_pose.rs, app/test_flags/boat.rs, dev_panel/boat_spots.rs, rotland_ui/src/hud/{boat_motor,mod,manager}.rs, game/tests/all/motor_ride_tests.rs | alone |
| 4 | R50-08 | one rowing boat on `mire_creek` (river) | data/river_boat.json, game_player/src/boats/{river_motion,mod}.rs, rotland/src/{boat_river,boat_world,boat_save}.rs, app/start_world.rs, game/tests/all/river_boat_tests.rs | alone |
| 5 | R50-07 | old-save test, all pictures, trip run, FPS, CODEMAP, README_TOOLS | game/tests/all/motor_save_tests.rs, tools/{perf_scenes.sh,README_TOOLS.md}, docs/CODEMAP.md | alone |

Overlap check (done by the lead while writing, 2026-11-30): no file is in two tasks of the same wave. `world/src/lake/mod.rs` is in 02 (wave 1) and 05 (wave 2), but 05 starts after 02 is merged. `rotland/src/boat_world.rs`, `boat_save.rs` and `start_world.rs` are in 06a (wave 2) and again in 08 (wave 4), sequential. `boat_ride.rs` is in 06b only (and is already 357 lines: no new functions there).
Shared lines (lead adds at merge, not the helpers): `game/tests/all/main.rs` gets `mod motor_boat_tests;` (01), `mod motor_world_tests;` (06a), `mod motor_ride_tests;` (06b), `mod river_boat_tests;` (08), `mod motor_save_tests;` (07). The `game_player/src/boats/mod.rs` and `world/src/lake/mod.rs` lines are owned by their task.

## Merge order
1. Wave 1: merge 03 (models), then 01, 02, 04 (the lead adds the test mod line of 01). After each merge `tools/merge_wave.sh check`.
2. Step 0: bake the pack on `r50` (see above). Bake again after R50-09.
3. Wave 2: 05 and 06a (any order). Check the island with `--boat=island` pictures.
4. Wave 3: 06b. Check the three pictures (`motor`, `motorout`, `motortrip` log) before merge.
5. Wave 4: 08 only if it was written (the river passed). Its picture is the owner's check.
6. Wave 5: 07.

## Lead checks at the end
- `tools/merge_wave.sh check`, then `flock /tmp/rotland-heavy.lock cargo build --profile play`.
- Pictures for every flag as one sheet (R50-07 makes it): look at every picture.
- Trip run: `boat trip: out`.
- FPS: `tools/perf_scenes.sh --set island` (added in R50-07): average at least 20 (owner rule; the 1% low is information only). Metro as comparison.
- `docs/DECISIONS.md`: the one R50 row (2026-11-30, see below). The owner's choices are already in the plan (no new row for them).
- `docs/STATUS.md`: round row and "Next". Then `tools/merge_wave.sh clean` (only `main` remains). The branch `r50` goes to `main` only after the owner's play test.

## Done when (the owner plays; the lead does not mark done before this)
- Owner plays the motor boat: finds the wreck on the island (rowing there), repairs it with the bag items (the prompt shows have and need), fuels it with a fuel can, drives it (faster than rowing, turns wider at speed, coasts without fuel), gets out. Zombies on the shore hear the engine.
- Owner sees the damage: a zombie near the boat lowers its health; at 0 the boat only paddles; repair brings the engine back.
- Owner plays the island: cabin loot, zombies, the two or three wrecks, beach landing; the map shows the island; the marker of the motor boat only after it is found.
- Owner plays the river boat if it was built (08).
- Owner plays the shops (N1 changes, not yet played).
- Old save loads (the owner's real save copy is NOT touched: use a scratch copy only).
- Average FPS at the island at least 20 (owner rule). Clippy 0 warnings, all tests pass.

## Known risks (the lead checks each)
1. **Models are not baked.** `assets/models.pack` has no `motor_boat` or `motor_boat_wrecked`. Step 0 is required before any picture. The pack is 117 MB and git-ignored.
2. **The island enters the lake through `shore_distance`**, which every lake query uses (zone, depth, swim, water mesh, zombie wade). That is the intended single point, but the island's water edge will also change the swim zone near it. Test the swim rule near the island in R50-06b (seated over deep water is not swimming: `riding_water.rs`).
3. **The water sheet uses a 5 m grid** (`water_grid_cell`). The island's waterline radius is 34 m; the edge may look jagged. Look at the water picture.
4. **Map**: the lake map is a fan painted over the shore polygon (`draw_lake.rs`). The island must be painted AFTER the water (06a). Check the map picture.
5. **Water mesh cache** (`rotland/src/water_view.rs:42`) keys only on water level and centre. Fine for one run; not for a config change in the same run.
6. **Car noise**: the link works by reading (`scream_noises`, one frame late), and only a generic `hears` test covers it. 06b adds a car-size test through `to_zombie_noise`. The owner decided "zombies hear cars too" (`docs/DECISIONS.md`, 2026-11-30 row); the owner confirms it in the play test.
7. **Export seat point**: the seat and tiller points depend on the export origin shift (`tools/blender/common.py:228`). R50-03 measures them. R50-09 makes the `boat_motor` clip from those points.
8. **Zombies on the island cannot leave it** (8 m of water all round; zombies wade only 0.5 m, `game_zombie/src/zombie/water_rule.rs`). The cabin's 1-2 zombies stay on the island. That is the design, but check the player can still land and leave.
9. **Fuel numbers are guesses**: 20 l tank, 0.01 l per metre at full speed (about 2 km on a full tank), a can is 10 l. The owner tunes them in the play test (`data/motor_boat.json`).
10. **Rivers are not linked to the lake** (nearest 1190 m). The river boat is a separate feature: it can never reach the island.
11. **Trap 1** (swim on the lake): a seated player over deep water counts as swimming unless the seated rule applies. Riders in the motor boat must use the same rule as rowing: check in 06b.
12. **Old saves and the island**: a save made before the island exists has chunk state (containers, POI zombies) that may not match the new POI. Not verified. R50-07 loads an R49-shaped save; the owner's real save is not touched.
13. **boat_ride.rs is 357 lines** (over the 300-line rule before R50). 06b adds code only in new files.
14. **Triangle counts** of `motor_boat` (budget 2500) and `motor_boat_wrecked` are not measured yet (R50-03 measures them).

## Decision row (added by the lead to `docs/DECISIONS.md`, after the 2026-11-29 trip-arrival row)
One row dated 2026-11-30: R50 Claude defaults (owner's choices stay in the plan): motor boat numbers in `data/motor_boat.json`, island numbers in `data/lake.json` `island`, river boat only because the stretch passes the 150 m rule. Each number is tagged `// new: DECISIONS 2026-11-30`.

## Worker notes
