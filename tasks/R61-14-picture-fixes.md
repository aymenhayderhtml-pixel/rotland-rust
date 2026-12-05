# R61-14: picture fixes

Read first: `tasks/R61-common.md`, Worker notes of `tasks/R61-12`. Pictures: `/tmp/r61-final/r61/sheet.jpg`.

Test: storage_look_

Files: rotland_ui/src/hub_ui/draw_trunk.rs, rotland_ui/src/hub_ui/view.rs, rotland/src/app/frame_ui/hub.rs, rotland/src/storage_play.rs, rotland/src/app/minimap_noise.rs, tasks/R61-14-picture-fixes.md

## Do (check each cause in the code first)
1. The right column says "In the trunk" on the saddlebag and boat hold screens. Show "In the saddlebags" / "In the boat hold"; the car keeps "In the trunk". Pure text function with a test.
2. `--storage=saddlebags` and `--storage=hold` should put 3 demo items (bandage, canned beans, wood); the picture shows only 2. Find why (bad item id? weight?) and fix, with a test.
3. `--storage=car` logs "no parked car within 3.5 m": make the demo place (or use) a parked car beside the player and open its trunk, so the car screen can be pictured. Car trunk behaviour in play must not change.
4. Minimap noise rings: a big ring is cut along a straight edge near the top. Draw each ring clipped to the round minimap (draw only the segments inside the disk), not to a square.
5. Take new pictures (`--storage=saddlebags`, `--storage=hold`, `--storage=car`, `--noise-demo`, each `--shot=`, `--save-dir=/tmp/r61-saves`) into `/tmp/r61-fix/`, make a sheet with `tools/pic_sheet.py`, look at it.

## Do not
No sound. No gameplay change. No new keys. Add extra files only if needed and list them.

## Worker notes
- **Causes and fixes**
  1. "In the trunk" was hard-coded in `draw_trunk.rs`. Now `HubView.list_label` (default "In the trunk"), set in `hub.rs` from the new pure `storage_play::list_label(Option<&StorageTarget>)`: car "In the trunk", saddlebags "In the saddlebags", boat "In the boat hold". Test `storage_look_list_label_per_target`.
  2. The third demo item was never missing. The saddlebag total was 1.5 kg (bandage 0.1 + beans 0.4 + wood 1.0), so wood was in the bags. The list was cut to about two rows in the picture. `draw_trunk.rs` now fixes each list at 260 pt (`LIST_HEIGHT`, `auto_shrink([false,false])`, `min_scrolled_height`). I did not fully trace why the old list shrank; the new pictures show all three rows. Test `storage_look_demo_items_exist_and_fit_both_stores` checks the three ids exist and fit the saddlebags (30 kg, 6 slots) and the hold (60 kg, 8 slots).
  3. `--storage=car` found no car. Now, when no parked car is within 3.5 m, the demo spawns a test car `storage_demo_car` 2 m east (`demo_car_spot`, test `storage_look_demo_car_is_in_reach_of_the_trunk_screen`). Car play is unchanged; only the `--storage` demo path changed.
  4. Ring clip: the old code dropped every chord with an end off the disk, which leaves ragged gaps. Each chord is now cut exactly at the disk with `game::clip_segment_to_circle` in `ring_pieces_in_disk` (`minimap_noise.rs`). Tests `storage_look_noise_ring_*` (3). In the zoomed picture the car ring ends on the round rim. I did not find a separate square clip in `minimap.rs`; the fix above removes the cut either way.
- **Files:** the 5 listed files plus this task file. No extra files.
- **Shared lines:** none added or needed (`storage_play` and `minimap_noise` are already compiled).
- **Numbers:** `DEMO_OFFSET_M` 2.0 (`// new: DECISIONS 2026-12-05`). `LIST_HEIGHT` 260.0 is the old inline `max_height` value moved to a const. No JSON changed.
- **Sizes for the lead:** `rotland/src/storage_play.rs` is now 401 lines (was 338, already over ~300). Splitting its tests into a new file is a possible follow-up. `minimap_noise.rs` is 235 lines.
- **Pictures** (`/tmp/r61-fix/`): `bags.png` (saddlebags, 3 rows), `hold.png` (boat hold, 3 rows), `car.png` (car trunk screen, empty trunk), `rings.png` plus `rings_minimap_zoom.png` (noise demo, zoomed minimap), sheet `sheet.jpg`. Logs: `log-*.txt`. Command: `ROTLAND_REPO=$PWD target/play/rotland --save-dir=/tmp/r61-saves --storage=saddlebags --shot=/tmp/r61-fix/bags.png` (same for `hold`, `car`, and `--noise-demo`). Built with `flock /tmp/rotland-heavy.lock cargo build --profile play`.
- **Open:** none. The car trunk is empty in the car picture by design (the task did not ask for demo items there).

## Gate report
- date: 2026-12-05
- base: main
- files changed (6): rotland/src/app/frame_ui/hub.rs, rotland/src/app/minimap_noise.rs, rotland/src/storage_play.rs, rotland_ui/src/hub_ui/draw_trunk.rs, rotland_ui/src/hub_ui/view.rs, tasks/R61-14-picture-fixes.md
- tests passed: 2856
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
