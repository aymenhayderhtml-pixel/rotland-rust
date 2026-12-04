# R56-04: deliver bounties progress from the bag and take the items on turn-in

Wave 1. Read first: `tasks/R56-common.md` (section 1 and design default 1), `game_camp/src/bounties/manager.rs:86-200`, `game_camp/src/bounties/progress.rs`, `game_camp/src/bounties/def.rs:60-120`, `rotland/src/camp/actions.rs:1-60`, `rotland/src/app/frame_ui/camp.rs:100-140`, `rotland_ui/src/camp_ui/draw_bounties.rs:80-130`, `game/tests/all/bounties_tests.rs:140-170`, Godot `scripts/Bounties/BountyManager.cs:160-172,255-285` and `scripts/Debug/Tests/DeliverBountyTakesItems.cs`.

Test: bounty_deliver

Files: game_camp/src/bounties/progress.rs, game_camp/src/bounties/manager.rs, game_camp/src/bounties/turn_in.rs, game_camp/src/bounties/mod.rs, rotland/src/camp/actions.rs, rotland/src/app/frame_ui/camp.rs, rotland/src/app/frame_ui/hub.rs, game/tests/all/bounties_tests.rs, tasks/R56-04-bounty-deliver.md

## Goal
A deliver bounty counts what is in the bag, shows live progress on the board, can be turned in (items leave the bag, money and XP are paid), and refuses when the bag is short. Ported from Godot (`BountyManager.cs:164-170` and `UpdateProgress`).

## Do
1. `game_camp/src/bounties/progress.rs`: add
   `pub fn sync_bag_progress(&mut self, count: &dyn Fn(&str) -> u32) -> usize`
   - For each active bounty with `bounty_type == DELIVER_ITEMS` and an `item`: set progress to `min(count(item), target)` through the existing `Self::set_bounty_progress` (keeps the "finished" logic, returns true when it changed). Return the number of changed bounties.
   - Keep `on_item_delivered` as is (its tests still use it).
2. `game_camp/src/bounties/manager.rs`: nothing else unless a helper is needed for `claim` (claim stays as it is: it returns `NotFinished` when progress is short).
3. `rotland/src/camp/actions.rs` `CampAction::TurnIn { bounty }` (line 40-47), in order:
   a. find the active bounty; if it is `DELIVER_ITEMS`, call `sync_bag_progress` with `|id| bag.count(id)`.
   b. if the bounty is deliver and `!bounty.is_done()`: return the message "Not done yet: bring N <item>" (use the existing `Not done yet` text pattern on line 47).
   c. if deliver and done: check `bag.has(item, target)`; if not, return "You need N <item> in the bag" (Godot text). Otherwise `bag.remove(item, target)` (the bag is `&mut Inventory`; `game_core/src/items/inventory.rs:231` returns bool).
   d. then the existing `self.bounties.claim(&bounty)` and wallet/XP pay. Fire `hotbar.on_inventory_changed` in the caller if the bag changed (check how `StartUpgrade` does it at actions.rs:57-62).
4. `rotland/src/app/frame_ui/camp.rs` (before the camp screen draws, ~line 30): call `play_state.camp.bounties.sync_bag_progress(&|id| play_state.inventory.count(id))` every frame the camp or hub screen is open, so the board shows the bag count live (Godot `UpdateProgress` on `InventoryChanged`). Also call it from the hub bounties tab if `rotland/src/app/frame_ui/hub.rs:66` shows bounties (same one-liner).
5. Tests (`game/tests/all/bounties_tests.rs`, extend; names contain `bounty_deliver`):
   - `bounty_deliver_sync_counts_bag`: bounty target 3 wood, bag has 5 -> `sync` makes progress 3, `is_done()` true; bag has 2 -> progress 2, not done. Returns changed count.
   - `bounty_deliver_turn_in_takes_items`: full flow with a real `Inventory` (`game_core::items::Inventory::new()`): add 5 wood, sync, turn in (use the same apply path the camp uses; if the apply fn needs a whole PlayState, test the steps in a helper fn `turn_in_deliver(bounty, bag) -> Result<(), String>` that both `actions.rs` and the test use; put the helper in `game_camp/src/bounties/manager.rs` or a new file `game_camp/src/bounties/turn_in.rs` (new, under 120 lines)). Asserts: wood left = 2; money paid; bounty gone from `active`.
   - `bounty_deliver_turn_in_refuses_when_short`: 2 wood, target 3 -> Err with "You need 3 wood in the bag", bag still has 2, bounty still active.
   - `bounty_deliver_old_save_loads`: a bounty save JSON without new fields (if any were added) still loads: run `from_save` on the JSON from `save.rs` tests; add nothing to the save format.
6. Data check: every deliver item in `data/bounties.json` (`wood`, `cloth`, `raw_meat`, `hide`) exists in `data/items.json` (add a test line `bounty_deliver_items_exist`; `game/tests/all/data_integrity.rs` is NOT edited, put the check in `bounties_tests.rs`).

## Do not
- No new bounty types, no new items, no save-format change.
- No sounds. No edits to UI layout beyond the one sync call.
- Do not edit `rotland/src/app/state.rs`, `game/src/lib.rs`, `game/tests/all/main.rs` (lead).

## Worker notes
- Files changed: `game_camp/src/bounties/progress.rs` (new `sync_bag_progress`), new `game_camp/src/bounties/turn_in.rs` (`turn_in_deliver(bounty, bag) -> Result<(), String>`), `game_camp/src/bounties/mod.rs` (`mod turn_in;` + `pub use turn_in::turn_in_deliver;`, so `game::bounties::turn_in_deliver` works), `rotland/src/camp/actions.rs` (TurnIn: sync, take items, then claim), `rotland/src/app/frame_ui/camp.rs` and `hub.rs` (one sync line each before the view), `game/tests/all/bounties_tests.rs` (5 new `bounty_deliver_*` tests).
- `manager.rs` was not changed (claim is as it was).
- Shared lines: none added. The lead needs nothing for this task.
- Design: the bag is read every frame while camp or hub is open. Turn-in order: sync, check done ("Not done yet: bring N item"), check bag ("You need N item in the bag"), remove items, claim. Refusals remove nothing.
- Old saves: no save format change. `bounty_deliver_items_exist` checks all deliver items in `data/bounties.json` exist in `data/items.json`.
- How to see it: `rotland --save-dir=/tmp/r56-saves --broken-loops=bounty` (R56-01 flag): accept a deliver bounty, collect the items, the board count goes up live; Claim at the camp board pays and removes the items.
- Open question: the item name in messages is the item id (e.g. "wood"), not the display name, because the test text in the brief uses ids. Owner may want display names (needs the item registry in `turn_in_deliver`).
- Gate needs `assets/models.pack` copied into the worktree (not committed).

## Gate report
- date: 2026-12-04
- base: main
- files changed (8): game_camp/src/bounties/mod.rs, game_camp/src/bounties/progress.rs, game_camp/src/bounties/turn_in.rs, game/tests/all/bounties_tests.rs, rotland/src/app/frame_ui/camp.rs, rotland/src/app/frame_ui/hub.rs, rotland/src/camp/actions.rs, tasks/R56-04-bounty-deliver.md
- tests passed: 2439
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
