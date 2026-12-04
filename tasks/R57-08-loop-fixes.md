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
