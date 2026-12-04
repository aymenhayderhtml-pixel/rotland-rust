# R57-07: camp fix pass (bug hunt + pictures)

Read: `tasks/R57-common.md`, `## Worker notes` of R57-04, R57-05, R57-06. Pictures from R57-06: `/tmp/claude-1000/-home-aymen-Documents-rotland-rust/a7f2c396-e9ab-4814-b3c4-172ede8cd43d/scratchpad/r57-pics/`.

Test: camp_fix

Files: data/economy.json, data/camp_layout.json, world/src/camp_layout/types.rs, world/src/camp_layout/tests.rs, rotland/src/app/test_flags/camp_pose.rs, rotland/src/app/test_flags/camp_pose_tests.rs, rotland/src/floodlight_glow.rs, rotland/src/app/render_frame.rs, rotland/src/camp_upgrade_view.rs, game/tests/all/economy_tests.rs, game/tests/all/camp_upgrades_tests.rs, tools/README_TOOLS.md, tasks/R57-07-fix-pass.md

## Do
1. Farming must work from trader level 0 (only the first 12 stock entries show). Reorder `data/economy.json` `stock` (order only, no value changes). First 12: fuel_can, canned_beans, water_bottle, bandage, pistol_ammo, shells_12g, knife, flashlight, campfire_kit, seeds_wheat, hoe, watering_can. Next 4: apple, soda, medkit, rifle_rounds. Next 4: ammo_762, crowbar, axe, cloth. Then the rest. Check nothing depends on the old order (grep tests, golden tests). Test: hoe, watering_can, seeds_wheat are in the first `traderBaseSlots`.
2. `gunsmithCanopyOffset`: the canopy covers empty ground. Move it over the bench and press (about [-15.5, -7.5]); check from the model sizes that no post stands inside the bench or press or blocks the gunsmith NPC at (-12.3, -7.2). Extend the layout overlap test (the canopy roof may cover them, posts may not intersect).
3. Gun rack: `gunsmithRackOffset` about [-19.2, -10.5], `gunsmithRackYaw` -1.5708, back against the west wall, front into camp. Keep serde defaults equal to the JSON.
4. Floodlight glow hours: use the same night end as the camp (5:00, see `game_camp/src/camp/director.rs`), not 6:00.
5. Test camera: add close-up `--camp-pose=` names `stall`, `stall2`, `gunsmith`, `floodlight`, `tower` (spot 5-9 m from the part, facing it, positions from the layout data, not new gameplay numbers). Document them.
6. Take close-up pictures at `--camp-levels=max` (day: all five; night `--hour=23`: floodlight) and LOOK at each: stall, second stall, press, rack, canopy, floodlight lamps, night lens glow sitting on the lamp glass, a guard standing ON each tower (feet on the platform). Also `--camp-pose=north` with no level flag: say what the two people above the fence at the gate stand on, and whether they float. Fix what is wrong within your Files (lens offset, tilt, layout offsets, guard height in data). If a fault needs other files, write it in Worker notes.

## Do not
- No new gameplay numbers, no new models, no sounds, no real save folders.

## Worker notes
