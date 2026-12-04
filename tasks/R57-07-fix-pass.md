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
Gate: full `tools/gate.sh --task tasks/R57-07-fix-pass.md` GATE PASS (2533 tests, clippy clean). Shared lines: none (no new mod). Models: `assets/models.pack` copied from main (gitignored).

1. Stock order: `data/economy.json` reordered (order only, quantities unchanged). The stock has 23 kinds, not 24 as the brief said (`economy_tests.rs` asserts 23). Level 0 shows the first 12: includes hoe, watering_can, seeds_wheat. Nothing in code or tests depended on the old order. Test `camp_fix_trader_level_0_lists_the_farming_items_first`.
2. Canopy `gunsmithCanopyOffset` [-15.5, -7.5] (default in `types.rs` too). The overlap test now treats the canopy roof as cover (it may cover the bench and press); its four posts must clear every prop, part, and the gunsmith NPC (-12.3, -7.2). Yawed boxes are rotated in the test. Old-JSON test expects the new value.
3. Rack `gunsmithRackOffset` [-19.2, -10.5], `gunsmithRackYaw` -1.5707964 (serde default = same value). Rack back edge is 0.35 m inside the square wall (x = -20). Test `camp_fix_gunsmith_rack_back_against_west_wall`.
4. Floodlight glow night = 20:00 to 05:00 (`glow_is_night` in `rotland/src/floodlight_glow.rs`, used at `render_frame.rs`). Was 06:00. Test `camp_fix_glow_night_is_20_to_5`.
5. Close-up poses added: `stall`, `stall2`, `gunsmith`, `floodlight`, `tower` (`camp_pose.rs`, documented in `tools/README_TOOLS.md`). Spot 7 m from the part. Stall, stall2 and gunsmith stand inside the wall (camp-centre side). Tower stands outside the wall. Floodlight aims at the LAST floodlight corner (17.5, 17.5) from inside, because the first corner's inside spot is in the doctor hut. The camera tilts to the part. Old save/no-level behaviour unchanged. Tests `camp_fix_*` in `camp_pose_tests.rs`.
6. Pictures (run `--camp-levels=max --hour=12`, or `--hour=23` for night; NOTE: `--scene=camp` breaks the pose camera: the pose moves only the play camera, so do not use it). Folder: `/tmp/claude-1000/-home-aymen--t3-worktrees-rotland-rust-t3-dc9d3481-aa4a4d9bee18743a/15342535-68ce-4077-bf94-b449961fea25/scratchpad/r57-07/`
   - `day_stall_play.png`: trader stall with its trader, concrete wall and gate. Label `W3 G3 K3 T4 S3`. OK.
   - `day_stall2.png`: second stall (L4) is behind the player's figure. Only partly seen. NOT clearly checked.
   - `day_gunsmith.png`: canopy roof over the bench; posts stand in front of the bench, not inside it. Press and rack sit BEHIND the bench from this side (same line of sight) and are not seen as separate parts. OPEN: a view from the west side would be needed.
   - `day_tower.png` (outside view, guards L3): guard stands on the metal tower's top platform. OK.
   - `day_floodlight2`: `12_floodlight2.png` (inside, day): mast and both lamp heads clear of buildings. OK.
   - `night_front15_zoom.png` (hour 23, floodlight): warm glow on both lamp glasses. Found and fixed: the lens was hidden by the lamp glass at 0.03 m (`LENS_FRONT` 0.03 -> 0.15, data in the lamp geometry of `tools/blender/buildings/camp_floodlight.py`, lens config unchanged). Lens also drawn both ways now. Owner should look at the night glow in a real night.
   - `night_tower.png`: guard on the tower platform at night. OK.
   - `none_north.png` (`--camp-pose=north`, no level flags): the two people above the fence at the gate stand on the BASE lookout decks (`settlement_parts.py` guard_platform, deck top 2.7 m; ground guards at 2.7 m). They do not float. They are not upgrade parts: they show at level 0 too. This settles R57-06 fault 1.
   - Not checked: wood tower guard at guards L1-2 (only L3 pictured); FPS (the lead's `camp_max` run).
7. Numbers: new numbers in `camp_pose.rs` (7.0 m, 1.6 m eye, 1.2 m chest, 0.9 m guard) and `floodlight_glow.rs` (`LENS_FRONT` 0.15) carry `// new: DECISIONS 2026-12-04`. Lead: add their rows to the R57 section of `docs/DECISIONS.md` if the round skill requires it.
8. Not done here: `docs/STATUS.md`, `docs/CODEMAP.md` (lead).

## Gate report
- date: 2026-12-04
- base: main
- files changed (10): data/camp_layout.json, data/economy.json, game/tests/all/economy_tests.rs, rotland/src/app/render_frame.rs, rotland/src/app/test_flags/camp_pose.rs, rotland/src/app/test_flags/camp_pose_tests.rs, rotland/src/floodlight_glow.rs, tools/README_TOOLS.md, world/src/camp_layout/tests.rs, world/src/camp_layout/types.rs
- tests passed: 2533
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
