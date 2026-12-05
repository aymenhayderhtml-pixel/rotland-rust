# R61-01: storage target enum and generic apply (pure, wave 1)

Wave 1. Read first: `tasks/R61-common.md` (Verified facts: Trunk and storage; Shared names 01), `game_player/src/vehicles/car.rs:50-60` (the `trunk` field), `rotland/src/trunk_play.rs:85-135` (`apply_trunk_action`), `rotland_ui/src/hub_ui/draw_trunk.rs:1-60` (title and headers), `rotland_ui/src/hub_ui/view.rs:60-115` (HubView fields and Default).

Test: storage_

Files: game_player/src/storage.rs, game_player/src/lib.rs (LEAD LINE ONLY, see below), rotland/src/trunk_play.rs, rotland_ui/src/hub_ui/draw_trunk.rs, rotland_ui/src/hub_ui/view.rs, game/tests/all/storage_tests.rs, game/tests/all/main.rs (LEAD LINE ONLY), tasks/R61-01-storage-target.md

## Goal
One enum that says where the open storage screen keeps its items (car trunk, horse saddlebags, boat hold), and one generic apply that moves items between that store and the bag. The car trunk behaviour does not change. Nothing outside these files changes; no caller of `open_trunk` is touched in this task.

## Do
1. NEW `game_player/src/storage.rs` (under 120 lines):
   - `pub enum StorageTarget { Car(String), Horse, Boat(String) }` with `#[derive(Clone, Debug, PartialEq, Eq)]`.
   - `pub fn key(&self) -> String`: a car is its own car id (NO prefix, so the existing car code keeps working); the horse is `"horse"`; a boat is `"boat:<id>"`.
   - `pub fn from_key(key: &str) -> Option<StorageTarget>`: the inverse. `"horse"` gives Horse; `"boat:<id>"` (non-empty id) gives Boat; any other non-empty text gives `Car(key)`; an empty string or `"boat:"` gives `None`.
   - `pub fn title(&self) -> &'static str`: `"Car trunk"`, `"Saddlebags"`, `"Boat hold"`.
2. `game_player/src/lib.rs`: LEAD LINE `pub mod storage;` (write it in Worker notes; add it only to run the gate, then revert).
3. `rotland/src/trunk_play.rs`: add `pub fn apply_storage_action(action: &HubAction, store: &mut Inventory, bag: &mut Inventory, items: &ItemRegistry) -> Option<String>` with the body of today's `apply_trunk_action` (move the logic there, same toasts, same stacking rules). Then make `apply_trunk_action(action, car, bag, items)` a one-line call: `apply_storage_action(action, &mut car.trunk, bag, items)`. Keep `apply_trunk_action`'s signature. Keep every existing test of `trunk_play.rs` passing.
4. `rotland_ui/src/hub_ui/view.rs`: add `pub storage_title: &'a str` to `HubView` with default `"Car trunk"` in its `Default` impl (the `HubView` literal in `frame_ui/hub.rs` uses `..Default::default()`, so no caller changes).
5. `rotland_ui/src/hub_ui/draw_trunk.rs`: where the screen heading is drawn, use `view.storage_title` instead of a fixed "Car trunk" text (if there is no fixed text, leave the drawing unchanged and say so in Worker notes). The image of the trunk screen must stay the same for the car.

## Tests (`game/tests/all/storage_tests.rs`, NEW; prefix `storage_`)
- `storage_key_round_trips_each_target` (Car("car_7"), Horse, Boat("motor")).
- `storage_car_key_is_the_bare_car_id` (`Car("car_7").key() == "car_7"`; `from_key("car_7") == Car("car_7")`).
- `storage_from_key_rejects_empty_and_bare_boat` (`""` and `"boat:"` give None).
- `storage_titles_are_the_owner_names` (Car trunk, Saddlebags, Boat hold).
- `storage_apply_moves_bag_to_store_and_back` (use the same item fixture the existing `trunk_play.rs` tests use; grep `fn` in `trunk_play.rs` tests).
- `storage_apply_car_matches_old_trunk_apply` (the car path gives the same result as the old `apply_trunk_action` on the same input).

The apply function lives in the `rotland` crate: if `game/tests` cannot reach it, put the test next to it as `#[cfg(test)]` in `trunk_play.rs` (the file is in your Files list) and say so in Worker notes. Name it `storage_apply_...` too.

## Do not
- No change to `state.rs`, `frame_ui/hub.rs`, `frame_camp.rs`, `car_interact.rs` (wiring is task 08). No new UI screens. No save code. No numbers.
- No logging in `game_player`.

## Worker notes
- Files changed: `game_player/src/storage.rs` (NEW, enum + key/from_key/title), `rotland/src/trunk_play.rs` (new `apply_storage_action`; `apply_trunk_action` is now a one-line call; 3 new `storage_` tests there, because the apply lives in the `rotland` crate), `rotland_ui/src/hub_ui/view.rs` (`storage_title`, default "Car trunk"), `rotland_ui/src/hub_ui/draw_trunk.rs` (heading uses `view.storage_title`; car image unchanged), `game/tests/all/storage_tests.rs` (NEW, 5 tests for key/title).
- LEAD LINES (added for the gate, then reverted; the lead must add them):
  1. `game_player/src/lib.rs`: `pub mod storage;` (put it before `pub mod survival;`).
  2. `game/src/lib.rs`: `pub use game_player::storage;` (put it before `pub use game_player::survival::*;`). Needed for `game::storage::StorageTarget` in the tests.
  3. `game/tests/all/main.rs`: `mod storage_tests;` (after `mod shop_fixes_tests;`).
  Until the lead adds these, `storage.rs` and `storage_tests.rs` are not compiled.
- Gate: clippy PASS; quick filter `storage_` 7 passed (5 game + 2 rotland; the rotland apply tests are `storage_apply_moves_bag_to_store_and_back` and `storage_apply_car_matches_old_trunk_apply`); full suite 2752 passed. The full gate ends `GATE: FAIL (checks)` only because the scope check flags the 3 lead lines above. That is the expected result for this task.
- Environment: `assets/models.pack` was missing in this worktree, so the full test run first failed 6 horse tests. I copied it from `/home/aymen/Documents/rotland-rust/assets/models.pack` (gitignored, not committed). The copy is still in place.
- Heading: the car heading text was fixed "Car trunk" in `draw_trunk.rs`; now it reads `view.storage_title` (default "Car trunk"), so the car screen looks the same.
- Known issues / open questions: none. Storage key for a car is the bare car id, so the car code is unchanged. Number checks: no new numbers in this task.


## Gate report
- date: 2026-12-05
- base: main
- files changed (9): game_player/src/lib.rs, game_player/src/storage.rs, game/src/lib.rs, game/tests/all/main.rs, game/tests/all/storage_tests.rs, rotland/src/trunk_play.rs, rotland_ui/src/hub_ui/draw_trunk.rs, rotland_ui/src/hub_ui/view.rs, tasks/R61-01-storage-target.md
- tests passed: 2752
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
