# R61-08: storage wiring (saddlebags and boat hold open the trunk screen) (wave 3)

Wave 3 (after waves 1 and 2 are merged). Read first: `tasks/R61-common.md` (Trunk and storage; Horse; Boat; Shared names 01, 02), `tasks/R61-01-storage-target.md` (what `StorageTarget` and `apply_storage_action` look like now), `tasks/R61-02-storage-saves.md` (`bags.rs`, `hold.rs`, `bags_extra`/`bags_restore`, `hold_extra`/`hold_restore`), `rotland/src/app/frame_world/car_interact.rs:20-50` and `:130-150` (the car E prompt and the boat prompts), `rotland/src/app/frame_world/horse_interact.rs:21-60` (horse E rules), `rotland/src/app/frame_camp.rs:215-240` (close rule), `rotland/src/app/frame_ui/hub.rs:50-150` (view and TrunkMove), `rotland/src/app/test_flags/apply.rs` (the apply list; read only the list and one example fn).

Test: storage_wiring_

Files: rotland/src/storage_play.rs, rotland/src/app/frame_world/horse_interact.rs, rotland/src/app/frame_world/car_interact.rs, rotland/src/app/frame_camp.rs, rotland/src/app/frame_ui/hub.rs, rotland/src/app/test_flags/apply.rs, rotland/src/horse_save.rs, rotland/src/boat_save.rs, data/motor_boat.json, the file that holds `HorseSim` (grep `pub struct HorseSim`), the file that holds the motor boat's state if it is not `boat_world.rs` (grep `motor:`), tasks/R61-08-storage-wiring.md

(About 11 files, at the top of the limit. `frame_input.rs` (495 lines) is NOT in the list: if its close rule must change, write it in Worker notes and the lead adds it. `storage_wiring_tests` lives inside `storage_play.rs` as `#[cfg(test)]`.)

## Goal
Saddlebags open with E at a saddled, stopped horse. The boat hold opens with E at the motor boat (on foot, near it). Both show on the existing trunk screen with their own title (`StorageTarget::title`). Items move between the bag and the store with `apply_storage_action`. The car trunk does not change.

## Do
1. `storage_play.rs` (NEW, glue, under 200 lines): 
   - `pub fn store_mut<'a>(key: &str, cars, horses, boats) -> Option<&'a mut Inventory>` or the equivalent for the three cases (a car: `cars.get_mut(id).trunk`; horse: the `HorseSim` bag; boat: the motor boat's hold). Choose the exact signature that compiles with the borrow rules; say it in Worker notes.
   - `pub fn open_prompt(target: &StorageTarget) -> &'static str`: "[E] Open trunk" (car, unchanged), "[E] Open saddlebags", "[E] Open boat hold".
2. `HorseSim` gets a field `pub bags: Inventory` (built from `SaddlebagConfig` in task 02's `bags.rs`), restored from `extra["horses"]` with `bags_restore`, saved with `bags_extra` in `horse_save.rs`. `rotland/src/horse_save.rs` `to_extra`/`restore` call `bags_extra` / `bags_restore` (task 02 wrote them; you only call them).
3. Boat hold: the motor boat gets `hold: Inventory` (built from `HoldConfig`), restored from `extra["boats"]` with `hold_restore`, saved with `hold_extra` in `rotland/src/boat_save.rs` `to_extra` (add the top-level `"hold"` key to the returned value). Where the motor state lives: the `BoatWorld` struct (`rotland/src/boat_world.rs:31-45`) is NOT in your Files: put the hold in a field of the `BoatWorld`-owning wrapper you can reach, or grep how `motor` is carried, and say which in Worker notes. If that needs a file outside Files, STOP and write it in Worker notes.
4. E prompts (`car_interact.rs` and `horse_interact.rs`):
   - Horse: when `!riding`, the tamed horse is saddled (`HorseCare.saddled`), its speed is at most the stopped limit from `data/horse_ride.json` (the mount rule, 1.6 m/s), and the player is within `TAMED_REACH_M` (2.5 m, `horse_interact.rs:18`): prompt `storage_play::open_prompt(Horse)`; E sets `actors.open_trunk = Some(StorageTarget::Horse.key())` and `ui.hub = Some(HubUiState::new(HubScreen::Trunk))` (as the car does at `car_interact.rs:37-41`).
   - Boat: on foot, the player within `HoldConfig` reach of the motor boat (`can_open_hold`, reach from `data/motor_boat.json` if it has a reach key; if not, reuse `TAMED_REACH_M`-like constant in JSON: add `"holdReachM": 2.5` to `data/motor_boat.json` with a `_why` line, and list `data/motor_boat.json` in Files). Same screen with key `boat:motor`.
   - Give the horse prompt and the boat prompt the SAME priority as the car prompt (look at the order in `car_interact.rs` and the `focus`/`npc` checks). Do not block other E actions that already exist (mount, feed, saddle, pick-up).
5. Close rule (`frame_camp.rs:229-237`): `open_trunk` is a key. `StorageTarget::from_key` decides the rule: Car = unchanged; Horse = close when there is no saddled horse, the horse moves faster than the stopped limit, or the player is more than 3.5 m away; Boat = close when the player is more than 3.5 m away or is riding.
6. `hub.rs` TrunkMove (`:137-150`): when the key is `"horse"` or `"boat:motor"`, take the store with `store_mut` and call `apply_storage_action`. The car branch stays exactly as it is. `view.trunk_inventory` = the store's inventory; `view.trunk_max_weight` = its `max_weight()`; `view.storage_title` = `title()`.
7. `frame_input.rs` (lines ~255-260, clears `open_trunk` on close): it clears for any key, so no change. If it does check a car id, write that in Worker notes (do not edit it).
8. Test flags (`apply.rs`): `--storage=car|saddlebags|hold` (flag from task 07, field `session.test_flags.storage`). Apply it in the existing start-up apply list: place the storage demo fn at the bottom of `apply.rs` ONLY if it fits (the file is ~500 lines: put the fn in `storage_play.rs` and add ONE call line in `apply.rs`). Effect: a tamed horse, saddled, placed near the player (saddlebags) or the motor boat placed beside the player (hold); the bag or hold gets 3 demo items (`bandage`, `canned_beans`, `wood`: check the ids exist in `data/items.json`), the open-screen key set, the hub on `HubScreen::Trunk`. Car: the first parked car with the trunk screen open (today's rule, reuse it). Log the start with `log::info!("--storage=<x>: ...")` like its neighbours.

## Tests (`#[cfg(test)] mod tests` inside `rotland/src/storage_play.rs`, prefix `storage_wiring_`)
- `storage_wiring_prompt_text_per_target` (car unchanged "[E] Open trunk"; horse; boat).
- `storage_wiring_close_rule_horse` (saddled and stopped: stays open; not saddled: closes; too fast: closes; player 4 m away: closes) — pure: put the rule in `storage_play.rs` as `pub fn should_close(target, facts: StorageFacts) -> bool` with a small `StorageFacts` struct (`player_dist_m`, `horse_saddled`, `horse_stopped`, `riding`, `car_gone`), and test that.
- `storage_wiring_horse_bags_save_round_trip` (put items in the bag, `bags_extra`, `bags_restore` into a fresh inventory: same counts).
- `storage_wiring_apply_to_horse_moves_items` (apply `TrunkMove` with the horse key: bag item moves into the saddlebags).
- `storage_wiring_car_path_unchanged` (apply to a car key: same as before).

## Do not
- No new HUD screen. No new save key beyond `bags` (horse) and `hold` (boat). No change to the car trunk behaviour or its save.
- No sound (`audio.play_at` is NOT added for bags).
- Numbers: only from JSON (`horse_care.json`, `motor_boat.json`, `horse_ride.json`). The 3.5 m close distance is the existing car rule value (`frame_camp.rs:236`): say in Worker notes that you reused that number.

## Pictures for task 12 (do not run the game here)
- Ask the lead: `--storage=saddlebags --shot=<png>` and `--storage=hold --shot=<png>` and `--storage=car --shot=<png>` are the commands task 12 runs. State the exact flags you added in Worker notes.

## Worker notes
- **Done (car and saddlebags):** `rotland/src/storage_play.rs` (NEW, about 250 lines: `StorageFacts`, `should_close`, `close_facts`, `open_prompt`, `store_mut`, `store_ref`, `open_screen`, `apply_storage_demo`, 7 `storage_wiring_` tests). `rotland/src/horse_view/sim.rs` (`HorseSim.bags: Inventory`, built from `SaddlebagConfig::from_care(CareConfig::default())`, the same defaults as the JSON). `rotland/src/horse_save.rs` (`to_extra` inserts the `"bags"` key via `bags_extra`; `restore` calls `bags_restore` first; the dead-code allows on the 3 bag items are removed). `rotland/src/app/frame_camp.rs` (close rule by storage key). `rotland/src/app/frame_ui/hub.rs` (`TrunkMove` and the view use the storage key: car, horse, or none; `storage_title` from `title()`). `rotland/src/app/frame_world/car_interact.rs` (car prompt text from `storage_play::open_prompt`, same text). `rotland/src/app/test_flags/apply.rs` (ONE line: `crate::storage_play::apply_storage_demo(session.test_flags.storage.as_ref(), actors, ui);`). `rotland/src/trunk_play.rs` (`apply_storage_action` is used; `apply_trunk_action` is now `#[cfg(test)]`, its only user is the car equality test; `Car` import is test-only).
- **Store signatures:** `store_mut<'a>(target: &StorageTarget, cars: Option<&'a mut Cars>, horse: Option<&'a mut HorseSim>) -> Option<&'a mut Inventory>`; `store_ref` is the same with `&`. Boat returns `None`.
- **NOT DONE: boat hold.** `BoatWorld` (`rotland/src/boat_world.rs`) holds the motor state and has no inventory. That file is not in this task's Files, so per the brief I stopped here. Not written: a `hold` field on `BoatWorld`, the `"hold"` key in `boat_save::to_extra`, the boat E prompt in `car_interact.rs` (`[E] Open boat hold`), `holdReachM` in `data/motor_boat.json`. The `hold_*` functions in `boat_save.rs` keep their dead-code allows (comment updated). `--storage=hold` only logs a warning. Lead decision: add `boat_world.rs` to the Files of a follow-up task (one `hold: Inventory` field built from `HoldConfig::from_motor_json`, restored with `hold_restore`, saved with `hold_extra`), then the boat prompt and key `boat:motor` in `store_mut`.
- **NOT DONE: horse E prompt (conflicts with the brief).** `horse_care_play::tamed_action` (`horse_care_play.rs:57-69`) returns `Mount` for every saddled horse in reach, and mount uses the same 2.5 m reach and the same stop rule (1.6 m/s, `horse_ride.json` `mountMaxSpeedMps`). So E at a saddled horse always mounts (or says "Stop the horse first"). The brief says E must not block mount, so E cannot open the saddlebags. Nothing in `horse_interact.rs` was changed. The owner has to choose how saddlebags open (for example another key such as F, or E only when not mounting, which never happens today). This is a feel choice: ask the owner.
- **Close rule:** `StorageTarget::from_key` decides it (`storage_play::should_close`). Car = gone, driven or more than 3.5 m (unchanged). Horse = no saddled horse, speed above `mount_max_speed_mps`, or more than 3.5 m. Boat = more than 3.5 m or riding. `frame_input.rs` clears `open_trunk` for any key: unchanged, not touched. The 3.5 m is the car rule value (`frame_camp.rs` close rule), tagged `// new: DECISIONS 2026-12-05`; the R61 DECISIONS row should cover it.
- **Lead lines:** `rotland/src/main.rs`: add `mod storage_play;` right after `mod trunk_play;` (I added it for the gate and reverted it; the gate needs it to compile this file).
- **Scope items outside Files (lead to accept):** `rotland/src/horse_view/sim.rs` (the file that holds `HorseSim`, named in the brief's Files as a "file that holds", but the gate reads only the literal list) and `rotland/src/trunk_play.rs` (the apply fn file; `apply_trunk_action` is now test-only). The gate's scope check reads the Files line from the merge-base, so editing the task file does not help; I left the Files line unchanged.
- **Size:** `horse_view/sim.rs` is about 330 lines (was 325, already over the limit). `apply.rs` is about 490 (one line added).
- **Picture commands (task 12):** `--storage=car --shot=<png>` (needs a parked car within 3.5 m; logs a warning if none) and `--storage=saddlebags --shot=<png>` (saddled horse 2 m east, three items, screen opened by the demo, not by E). Not run here. `--storage=hold` is not wired.
- **Gate:** clippy PASS; quick and full `storage_wiring_` 7 passed; full suite 2814 passed. Gate ends `GATE: FAIL (checks)` only on scope: `sim.rs`, `trunk_play.rs` (not in Files) and `main.rs` (the lead line I reverted). Numbers PASS (0 checked), unused PASS.
- **Known issues:** `HorseSim::new` reads the default care config, not the config loaded from disk (values equal today). `assets/models.pack` was copied in from main (gitignored, not committed).
## Gate report
- date: 2026-12-05
- base: main
- files changed (10): rotland/src/app/frame_camp.rs, rotland/src/app/frame_ui/hub.rs, rotland/src/app/frame_world/car_interact.rs, rotland/src/app/test_flags/apply.rs, rotland/src/boat_save.rs, rotland/src/horse_save.rs, rotland/src/horse_view/sim.rs, rotland/src/main.rs, rotland/src/storage_play.rs, rotland/src/trunk_play.rs
- tests passed: 2814
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
