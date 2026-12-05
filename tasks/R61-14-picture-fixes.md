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
- (fill in)
