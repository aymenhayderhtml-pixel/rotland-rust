# R57-08: fixes from the R55/R56 bug hunt

Test: loop_fix

Files: rotland/src/app/frame_sim.rs, rotland/src/app/frame_actors_combat.rs, rotland/src/app/frame_input.rs, rotland/src/app/frame_cars.rs, rotland/src/app/frame_world.rs, rotland/src/app/frame_world/world_prompts.rs, rotland/src/app/water_fill.rs, rotland/src/shooting/update.rs, rotland/src/shooting/mod.rs, game_camp/src/map/state.rs, game_camp/src/map/markers.rs, rotland_ui/src/map_ui/draw.rs, game/tests/all/map_pins_tests.rs, game/tests/all/poi_cars_tests.rs, tasks/R57-08-loop-fixes.md

Line numbers below are from a reviewer; verify each in the code first.

## Do
1. Melee hit pause must not trigger while the player is in a car (`frame_actors_combat.rs` ~:24-56; use the same `riding.car_id()` check as the shake).
2. While the pause runs, noises (gunshot, grenade) must not be lost: do not let them be cleared before zombies read them.
3. "Dog: going home" message only when the dog is alive (`frame_input.rs` ~:355). Do not change any key.
4. "Fill dirty water" must not take the E press from horse mount/feed/tame, own dog, NPC talk, boat repair, car or corpse prompts: fill only when no other prompt applies.
5. Car pins: one pin per car (keyed by car id), position updated, not a new pin per parking spot; old saves with position pins must still load (serde default; test it).
6. Parked POI cars: do not decide a building's car spot until the 8 neighbour chunks are loaded (leave it undecided), and reject spots overlapping solid scatter (boulders, rocks, logs, fences) or on a road (distance < road half width + car half width, using existing road data). Test the pure checks.
7. `shooting/update.rs` ~:96-103: a finished reload must add no more rounds than the bag still holds. Test it.

## Do not
- No new gameplay numbers (use existing sizes), no sounds, no change to the water recipe or prices (owner decides), no change to the dog keys, no real save folders. Files stay under ~300 lines where possible.

## Worker notes
Branch t3/03061752 (worker checkout). Gate run: full gate PASS, 2534 tests (the gate report below is from that run).

1. Melee hit pause and shake: both now need a hit and no car (`melee_hit_feels`, frame_actors_combat.rs). Test: loop_fix_melee_pause_is_not_triggered_in_a_car.
2. Noises during a pause: the list was cleared by the melee update at the first frame after the pause, so gunshots and grenades were lost. Now `frame_sim.rs` clears the list only after it has copied it to the zombies/horses, and `frame_actors_combat.rs` keeps the waiting noises across the melee update (`keep_waiting_noises`). Test: loop_fix_pause_noises_are_kept_for_the_zombies.
3. Dog "going home": no change. The block already requires `has_dog()`, which is false for a dead dog (game_world dogs/manager.rs), so no message for a dead dog. Nothing to test in the files list.
4. Fill dirty water: now the last E action (`fill_water_block` in world_prompts.rs, called from frame_world.rs after the horse block). It shows and fills only when no NPC, shopkeeper, car, corpse, horse, dog, crate, bed or other prompt applies and E is unused. Old code ran before those steps and took the press. Pure rule: `water_fill::fill_frame`. Test: loop_fix_fill_waits_for_other_prompts. Water recipe and prices unchanged.
5. Car pins: `MapState.parked_cars` is now `Vec<ParkedCarPin { car_id, position }>`. `note_parked_car_for(car_id, xz)` moves the car's one pin; a save entry `{x,z}` without `carId` loads with an empty id and is adopted by the first car seen within 1 m (no double pin). Saves write `carId`. `frame_cars.rs` pins by `car.id`. `note_parked_car(xz)` is kept (id-less) for `rotland/src/app/test_flags/broken_loops.rs`, which is outside the files list and still compiles. Tests: loop_fix_car_pin_*, loop_fix_old_position_pin_loads_and_is_adopted, loop_fix_serde_default_gives_empty_car_id (map_pins_tests.rs).
6. POI car spots, PARTLY DONE:
   - Done: a building's chunk is only decided once its 8 neighbours are loaded (`neighbours_loaded`, frame_cars.rs). Until then the chunk stays unchecked.
   - Done: a spot on a road is rejected: nearest road from the road network, distance < road half width + car half width (`spot_on_road`; widths from data/roads.json via `RoadsData`, read once). Tests: loop_fix_spot_on_highway_is_rejected, loop_fix_spot_on_trail_uses_the_trail_width, loop_fix_poi_car_waits_for_all_eight_neighbours.
   - NOT done: rejecting spots over solid scatter (boulders, rocks, logs, fences). The loaded chunk keeps only trees (`LoadedChunk.trees`) and placed props by slot number, with no model names, and the physics world has no overlap query. A fix needs `rotland/src/streaming.rs` (keep the solid scatter spots per chunk, from `Built.props`) and a pure check in `game_player/src/vehicles/poi_cars.rs` plus tests in `game/tests/all/poi_cars_tests.rs`. None of those are in the files list.
7. Reload: a finished reload now gives the magazine only the rounds the bag still holds (`reload_settle`, shooting/update.rs). `game_player` `Gun` adds all rounds itself, so when the bag is short the gun is rebuilt with the kept count (`Gun::new`). Side effect: the gun's own fire cooldown is reset to 0 in that one case (a reload is long after the last shot). Test: loop_fix_reload_adds_no_more_than_the_bag_holds.

Shared lines: none. Files changed: the 10 in the list. The `models.pack` copy is not committed (ignored).
Open question for the owner (feel, not code): none.

## Gate report
- date: 2026-12-04
- base: main
- files changed (11): game_camp/src/map/markers.rs, game_camp/src/map/state.rs, game/tests/all/map_pins_tests.rs, rotland/src/app/frame_actors_combat.rs, rotland/src/app/frame_cars.rs, rotland/src/app/frame_sim.rs, rotland/src/app/frame_world.rs, rotland/src/app/frame_world/world_prompts.rs, rotland/src/app/water_fill.rs, rotland/src/shooting/update.rs, tasks/R57-08-loop-fixes.md
- tests passed: 2534
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
