# R61-13: hold E opens storage, boat hold, car and scream rings (fix pass)

Read first: `tasks/R61-common.md`, Worker notes of `tasks/R61-02`, `R61-08`, `R61-10`, `R61-11`.

Test: storage_fix_

Files: rotland/src/storage_play.rs, rotland/src/boat_world.rs, rotland/src/boat_save.rs, rotland/src/horse_care_play.rs, rotland/src/app/frame_world/horse_interact.rs, rotland/src/app/frame_world/car_interact.rs, rotland/src/app/frame_camp.rs, rotland/src/app/frame_ui/hub.rs, rotland/src/app/frame_cars.rs, rotland/src/app/frame_sim_zombies.rs, rotland/src/zombies/mod.rs, rotland/src/app/minimap_noise.rs, data/motor_boat.json, tasks/R61-13-storage-noise-fix.md

If another file must change (the boat interaction code, a caller that passes the ring pool), change it and list it in Worker notes. Keep edits small; put new logic in new or existing small files.

## Do
1. Owner choice (2026-12-05): **tap E = ride / board as today, hold E = open storage**, at the saddled stopped horse (saddlebags) and at the repaired motor boat (hold). Use the existing hold-E pattern (grep how holding E revives a downed recruit) and take the hold time from a JSON value (reuse the existing hold time if it is already in data; else add `storageHoldSeconds` 0.6 to `data/motor_boat.json` and use it for both, `// new: DECISIONS 2026-12-05`). A tap now acts on key RELEASE only where storage is also possible, so a hold never mounts or boards first. Everywhere else E behaves exactly as today. Prompt text shows both, e.g. "[E] Mount  [hold E] Saddlebags".
2. Boat hold: `BoatWorld` gets `hold: Inventory` from `HoldConfig`, saved and restored with `hold_extra` / `hold_restore` (key `"hold"`; old saves without it load empty). `store_mut` / `store_ref` handle `boat:motor`; remove the dead-code allows. The screen closes by the rule in R61-08. Boat hold works while on foot beside the boat (reach from `data/motor_boat.json` `holdReachM`). `--storage=hold` places the motor boat beside the player and opens the hold with 3 demo items.
3. Noise rings: wire `push_car_events` (see R61-10 Worker notes, `frame_cars.rs`) and `push_scream` (`frame_sim_zombies.rs`, pass the pool from its caller) so car and scream rings appear. One feed place each. Remove the dead-code allows.

## Tests (prefix `storage_fix_`)
Pure tests: tap (release before hold time) = ride/board; hold = storage and no ride/board; unsaddled or moving horse never opens bags; boat hold save round trip and old save without `"hold"`; screams and car events add rings.

## Do not
No sound. No new key. No change to the car trunk.

## Worker notes
- What changed:
  - Hold E (new `rotland/src/storage_hold.rs`, `HoldKey` timer, `hold_seconds()` from `motor_boat.json` `storageHoldSeconds` 0.6). Saddled, stopped, in-reach horse: tap mounts on release, hold opens saddlebags (`horse_interact.rs`, prompt "[E] Mount   [hold E] Saddlebags"). Repaired motor boat within `holdReachM` on foot: tap gets in on release, hold opens the boat hold (`car_interact.rs`, "[E] Get in boat   [hold E] Boat hold"). Everywhere else the press acts as before. Every frame that does not use the timer resets it (no stale press).
  - Boat hold: `BoatWorld.hold` (Inventory from `holdSlots`/`holdMaxWeight`), saved under `"hold"` in the boats save (`boat_save.rs` `to_extra` / `hold_restore`; old saves load empty; empty hold writes no key). `storage_play::store_mut/store_ref` take `boats` and handle `boat:motor`. Close rule `close_facts` measures the motor hull's flat distance (closes beyond 3.5 m or when riding). Dead-code allows removed.
  - `game_player/src/boats/hold.rs`: `HoldConfig` gained `reach_m` (`holdReachM` 3.0) and `hold_seconds` (`storageHoldSeconds` 0.6); `empty_hold_config()` fallback (0 slots, hold time infinite = taps only) when the data cannot be read.
  - Noise rings: car engine and horn events feed `push_car_events` (`frame_cars.rs` `car_ramming`, passed down `frame_sim_actors.rs` `step_cars` from `frame_sim.rs`). Screams feed `push_scream` (`frame_sim_zombies.rs` `step_zombies_and_events`, every entry of `frame.noises` is a scream; caller `frame_sim.rs`). Dead-code allows removed.
  - `--storage=hold` (`storage_play::apply_storage_demo`): repaired motor boat 2 m east of the player, 3 demo items, hold open.
- Lead lines (NOT committed; lead must add):
  - `rotland/src/main.rs`: `mod storage_hold;` (add next to `mod storage_play;`). Without it the branch does not compile.
- Files outside the task list (edited, small): `game_player/src/boats/hold.rs`, `rotland/src/storage_hold.rs` (new), `rotland/src/horse_view.rs` (`HorseView.e_hold` field), `rotland/src/app/frame_world.rs` (`dt` passed to `car_block` and `horse_block`), `rotland/src/app/frame_sim.rs`, `rotland/src/app/frame_sim_actors.rs` (one new `noise_rings` parameter each, passed down to the car and zombie feeds).
- Numbers: `holdReachM` 3.0 and `storageHoldSeconds` 0.6 in `data/motor_boat.json`, with `_why` lines (new: DECISIONS 2026-12-05). No new numbers in Rust (the empty-config fallback uses infinity and zero).
- Size: `storage_play.rs` is about 330 lines (over ~300); the boat and horse rules are small. Split the `--storage` demo into its own file when next touched.
- How to see it: `--storage=hold` (boat hold picture) and `--storage=saddlebags`; hold E for about 0.6 s at the saddled horse or the repaired boat. Not run by this helper (no game run was in the task).
- Open questions / known gaps:
  - `--hold-e` (dev press flag) does not act as a tap at a saddled horse (it is a press, not a held key). Scripted horse runs use `script_hold` and work.
  - `zombies/mod.rs` is listed in Files but was not changed (no need).
  - `horse_care_play.rs` is listed but was not changed.

## Gate report
- date: 2026-12-05
- base: main
- files changed (19): data/motor_boat.json, game_player/src/boats/hold.rs, rotland/src/app/frame_camp.rs, rotland/src/app/frame_cars.rs, rotland/src/app/frame_sim_actors.rs, rotland/src/app/frame_sim.rs, rotland/src/app/frame_sim_zombies.rs, rotland/src/app/frame_ui/hub.rs, rotland/src/app/frame_world/car_interact.rs, rotland/src/app/frame_world/horse_interact.rs, rotland/src/app/frame_world.rs, rotland/src/app/minimap_noise.rs, rotland/src/boat_save.rs, rotland/src/boat_world.rs, rotland/src/horse_view.rs, rotland/src/main.rs, rotland/src/storage_hold.rs, rotland/src/storage_play.rs, tasks/R61-13-storage-noise-fix.md
- tests passed: 2846
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
