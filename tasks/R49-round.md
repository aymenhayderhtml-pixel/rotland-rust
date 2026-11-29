# R49 round: rowing boats on the lake (wave plan). Lead file

Files: tasks/R49-*, docs/DECISIONS.md, docs/STATUS.md, docs/CODEMAP.md (R49-07 only)
Rules: `tasks/LEAD.md` + `tasks/R49-common.md` (owner choices, facts, shared names, key table for `data/boats.json`). Style: `tasks/R47-round.md`.

## Goal
The player gets a free, quiet, slow rowing boat at the lake docks: get in, row, turn, stop at shores and docks, get out, with a sit-and-row pose and a lower chase camera. Nobody swims while seated. Zombies wade knee-deep water. The boat is saved where it is left. Old saves load. First step of v1.2 (`docs/PLAN_1.2.md`). The horse (R51-53) later uses the same "what is the player riding" answer.

## Tasks and waves
| Task | What | Wave | Files (overlap check below) |
|---|---|---|---|
| `R49-01-boat-flags.md` | `--boat=dock|rowing|shore|getout|wade` poses (player only), F1 lake row | 1 | rotland/src/app/test_flags/{mod,boat,boat_tests,apply}.rs, rotland/src/dev_panel/{boat_spots,mod}.rs |
| `R49-02-riding-answer.md` | `game_player::Riding`, every `driven_car_id`/`driven_car()` reader moved to it, trap 2 proof | 1 | game_player/src/riding.rs, vehicles/manager.rs, app/state.rs (1 field), frame_input, frame_actors, frame_actors_move, frame_water, start_world, frame_world/{gun,car_interact}, frame_audio, frame_ui/hud, render_frame.rs |
| `R49-03-boat-model.md` | Blender `rowing_boat` (no collider) and `rowing_oar`, bake check | 1 | tools/blender/boats/*, tools/blender/build_r49_models.py |
| `R49-04-boat-logic.md` | pure boat motion, dock spots, get in/out spots, save struct, `data/boats.json` (owner of that file) | 1 | data/boats.json, game_player/src/boats/*, game/tests/all/boats_tests.rs |
| `R49-05-water-rules.md` | pure seated-no-swim rule and zombie knee-deep rule | 1 | game_player/src/riding_water.rs, game_zombie/src/zombie/{water_rule,mod}.rs, game/tests/all/water_rule_tests.rs |
| `R49-08-row-clip.md` | `boat_row` looping sit-and-row clip (Blender pose) + `humanoid::boat_anim::BOAT_ROW_CLIP` | 1 | tools/blender/characters/poses_boat.py, pose-file list (1 line), humanoid/src/boat_anim{,_tests}.rs |
| `R49-06a-boat-world.md` | boats at the docks, moving, saved, drawn, zombie wade hook, map boat marker, static moored rowboat removed | 2 | world/src/lake/{place,tests}.rs, rotland/src/boat_world.rs, boat_save.rs, app/{frame_boats,frame_sim,state,save_load,start_world,render_frame}.rs, render_frame/boats.rs, zombies/mod.rs, frame_sim_zombies.rs, game_zombie steering/brain, map draw_lake.rs, minimap_draw.rs |
| `R49-06b-rider.md` | get in/out, controls, sit-and-row pose, oars, lower camera, swim exemption, two-handed rule, `--boat=trip` | 3 | rotland/src/boat_ride.rs, app/{frame_actors_move,frame_sim_player,frame_water,frame_actors,frame_actors_combat,frame_world/gun,frame_world/car_interact,render_frame}.rs, render_frame/boat_pose.rs, test_flags/boat.rs, game_player/src/boats/{weapon_rule,camera,mod}.rs, game_core/src/weapons/mod.rs, game/tests/all/boat_rider_tests.rs |
| `R49-07-docs-checks.md` | old-save test, trip run, trap 2 runs, pictures for every flag, lake FPS, README and CODEMAP | 4 | tools/README_TOOLS.md, tools/perf_scenes.sh, docs/CODEMAP.md, game/tests/all/boat_save_tests.rs |

The owner's plan said three waves. It is four: 06b needs the boat list that 06a creates, so 06a and 06b cannot run together.

## Overlap check (done by the scout 2026-11-29)
- Wave 1 (01-05): no file is in two tasks. `rotland/src/app/state.rs` is touched only by 02 (one field `riding`). `game_player/src/lib.rs` and `game_zombie`/`game/src/lib.rs` mod lines: each worker writes its line in Worker notes; the lead adds them at merge (the lead may pre-add them only after the modules exist).
- Wave 2 (06a) touches `render_frame.rs` (one mod line and one call), `frame_sim.rs`, `state.rs` (one field `boats`), `steering.rs`, `brain.rs`. No wave-1 file is edited again except by the lead.
- Wave 3 (06b) reuses files of 06a only by reading (`actors.boats`, `boat_world.rs`). It edits `frame_sim_player.rs` and `frame_water.rs`, which 06a does not touch.
- Wave 4 (07) edits docs and tools only.

## Merge order and checks
1. Wave 1: merge in order 03, 04, 05, 01, 02 (02 is the only one with a `state.rs` line; 04 creates the `boats` module the others read). After each merge the lead adds the module lines from Worker notes, touches the file, and runs `tools/merge_wave.sh check`.
2. Wave 2: 06a. After merge, the lead runs `cargo run --release -p baker` on main (bakes `rowing_boat` and `rowing_oar` into `assets/models.pack`, git-ignored).
3. Wave 3: 06b. Lead checks the three pictures before merge.
4. Wave 4: 07. Lead runs the round checks below.

## Lead checks at the end (after 07)
- `tools/merge_wave.sh check` (under the flock) and `cargo build --profile play`.
- Pictures as one sheet: `python3 tools/pic_sheet.py /tmp/r49-pics/sheet.jpg /tmp/r49-pics`. Look at every one.
- FPS at the lake: `tools/perf_scenes.sh --set lake --seconds 20 --bin target/play/rotland --out /tmp/r49/perf_after.txt`. Pass = average at least 20 (the 1% low is information). Metro as a comparison.
- Owner's real check: `tools/owner_fps.sh` after the merge (logged in `docs/OWNER_FPS.md`), and the owner plays the boat once.
- `docs/DECISIONS.md`: add a row per Claude default in `data/boats.json` (`minWaterDepthM`, `getInRangeM`, `chaseCam*`, `zombieWade.grabReachM`, `turnRateDegPerSec`, `accelMps2`, `brakeMps2`, `reverseSpeedMps`, `hullHalf*`, `seatOffsetM`, `dockSpotSideM`). The owner's choices row is already in (2026-11-29, Rowing boats).
- `docs/STATUS.md`: update the round row and "Next" (R50 rivers). Then remove the helper branches and worktrees (`tools/merge_wave.sh clean`). Only `main` remains.

## Done when
- The owner plays dock -> row -> other shore -> get out and says it works (it must not sink, swim or drown seated).
- Headless `--boat=trip` reaches `out`. An old save (no `boats` key) loads with the three dock boats.
- Pictures for all six flags look right. Zombies stop at the knee-deep line in a test.
- Average FPS at the lake at least 20 (owner rule), clippy 0 warnings, all tests pass.

## Known risks the lead must check
1. Depths: the lake's "Deep" swim zone is by distance from shore (about 12 m), while the real depth at 12 m is a few cm. Boat stop and zombie wade use `depth_at` (R49-04 and R49-05 measure it). If the measured distances differ much from the scout's estimate (knee-deep about 40 m out), tell the owner: the lake's swim zone was never tied to depth.
2. Row pose: R49-08 makes a real `boat_row` clip (lead added it); 06b plays it, player faces the stern.
3. Old static `rowboat` at each dock (`world/src/lake/place.rs:76-82`) is removed by 06a. Check the lake has exactly 3 boats and no duplicate.
4. Two-handed list (trap 5): 06b reads `weapons.json` `twoHanded` for the boat check only. `humanoid/src/weapon.rs` keeps its 8-name list, so the hold does not change. 7 weapons differ: army_rifle, spear, hammer, fire_axe, bow, hunting_rifle, crossbow. R53 needs the one correct list.
5. Trap 2: the gun and melee in the car are not blocked by reading. R49-02 and R49-07 prove it by a run. If they are blocked, tell the lead before R52.
6. Size: 06b touches about 15 files and is the largest task. If the helper fails on size, split it into a ride part (enter/exit, controls, swim, weapons) and a look part (camera, pose, oars, trip flag) before wave 3.
7. Dock "posts" are visual pilings (`tools/blender/props/dock_section.py:34-39`). The boat treats the dock footprint as solid. Owner said "docks and posts (solid)": confirm the footprint is enough.
8. Save while riding: 06b must not save a seated player. It stands the player at the get-out spot in the save (check the save path `rotland/src/app/save_load.rs` is not in 06b's Files: if the fix needs it, the lead adds it).

## Worker notes
