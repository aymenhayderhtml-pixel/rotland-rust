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
- (fill in)
