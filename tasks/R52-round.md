# R52 round: riding (helpers + lead Claude)

Rules: `tasks/LEAD.md`, `tasks/R52-common.md`. Decisions: `docs/DECISIONS.md` (2026-12-02 R52 row). Plan: `docs/PLAN_1.2.md` (R52 row, "Facts from R51").

## Waves (no two tasks in the same wave share a file)
| Wave | Task | What | Files (short) | Parallel with |
|---|---|---|---|---|
| 1 | R52-01 | `--horse=ride/mount/gaits/solid/care`, `--horse-gait`, `--horse-cam`, F1 labels (parse only) | `rotland/src/app/test_flags/{horse,horse_tests,mod,apply}.rs`, `rotland/src/dev_panel/horse_spots.rs` | 02, 03, 04, 05 |
| 1 | R52-02 | Pure ride rules: gaits, stamina, slope, shallow water, mount/dismount checks | `game_world/src/horses/ride.rs`, `ride_tests.rs`, `data/horse_ride.json`, `game/tests/all/horse_ride_tests.rs` | 01, 03, 04, 05 |
| 1 | R52-03 | Detailed saddle model (rigid, separate, `horse_saddle`) | `tools/blender/animals/{saddle_mesh,build_saddle}.py`, `assets/models/animals/horse_saddle.glb`, `game/tests/all/horse_saddle_tests.rs` | 01, 02, 04, 05 |
| 1 | R52-04 | Six rider clips at 60 fps (idle, walk, trot, gallop, mount, dismount) | `tools/blender/characters/{poses_ride,build_characters}.py`, `humanoid/src/ride_anim.rs`, `game/tests/all/ride_clip_tests.rs` | 01, 02, 03, 05 |
| 1 | R52-05 | Trees, rocks, fences, cars stop wild horses (capsule mover, sub-steps) | `game_world/src/horse_herds/*.rs`, `game/tests/all/horse_herd_tests.rs`, `rotland/src/horse_view/{sim,solid_tests}.rs`, `data/horse_solids.json` | 01, 02, 03, 04 |
| 2 | R52-06 | Care rules (feed, saddle, whistle cooldown, name, price) + save fields | `game_world/src/horses/{care,save}.rs`, `data/horse_care.json`, `data/items.json` (1 item), `rotland/src/horse_view/{sim,tamed}.rs`, `rotland/src/horse_save.rs`, `game/tests/all/horse_care_tests.rs` | alone |
| 3 | R52-07 | Riding in the game: mount, controls, stamina, slopes, water, camera, rider pose, saddle draw, weapons lock, camp -> town run | `rotland/src/horse_ride/*`, `rotland/src/horse_view/saddle_draw.rs`, `rotland/src/app/{frame_horses,frame_actors_move,frame_actors,frame_sim_player,frame_water,render_frame,render_frame/ride_pose,frame_world/gun,frame_actors_combat}.rs`, `frame_world/horse_interact.rs` (mount branch), `game_player/src/{riding,riding_water}.rs`, `game/tests/all/horse_ride_play_tests.rs` | alone |
| 4 | R52-08 | Feed, saddle, whistle, horse dealer, map marker, save wiring | `rotland/src/horse_care_play*`, `frame_world/{horse_interact,npc_prompts}.rs`, `world/src/towns/{mod,horse_dealer}.rs`, `data/towns.json`, `rotland/src/app/minimap*.rs`, full map draw file, `rotland/src/horse_save.rs`, `game/tests/all/horse_care_play_tests.rs` | alone |
| 5 | R52-09 | Save/load, ride run twice, old save, pictures sheet, FPS (`ride` set), CODEMAP, README_TOOLS, ANIMAL_CONTRACT | `game/tests/all/horse_save_ride_tests.rs`, `tools/{perf_scenes.sh,README_TOOLS.md}`, `docs/{CODEMAP,ANIMAL_CONTRACT}.md` | alone |

Note on 07: it is the biggest task. If the lead thinks it is too big, split it into 07a (items 1-6, 9-11) and 07b (items 7-8, 12). The file lists are already disjoint for that split.

## Overlap proof (wave 1)
- `01`: `test_flags/*` and `dev_panel/horse_spots.rs` only.
- `02`: `game_world/src/horses/ride*.rs` (new), `data/horse_ride.json` (new), `horse_ride_tests.rs` (new).
- `03`: `tools/blender/animals/saddle_mesh.py`, `build_saddle.py` (new), `horse_saddle.glb` (new), `horse_saddle_tests.rs` (new). It does NOT edit `build_horse.py` or `horse_mesh.py`.
- `04`: `tools/blender/characters/poses_ride.py` (new), `build_characters.py` (registration lines only), `humanoid/src/ride_anim.rs` (new), `ride_clip_tests.rs` (new).
- `05`: `game_world/src/horse_herds/*.rs`, `horse_herd_tests.rs`, `rotland/src/horse_view/sim.rs`, `solid_tests.rs` (new; the one `mod` line goes in `horse_view.rs`, which no other wave-1 task touches), `data/horse_solids.json` (new).
Disjoint sets. Shared files are lead-only (below).

## Lead-only shared lines (add at merge, exact text from each Worker notes)
- After 02: `game_world/src/horses/mod.rs` (`pub mod ride;`); `game/tests/all/main.rs` (`mod horse_ride_tests;`).
- After 03: `game/tests/all/main.rs` (`mod horse_saddle_tests;`).
- After 04: `humanoid/src/lib.rs` (`pub mod ride_anim;`); `game/tests/all/main.rs` (`mod ride_clip_tests;`).
- After 05: none new (the herd tests file exists). Check that every caller of `step_herds` compiles.
- After 06: `game_world/src/horses/mod.rs` (`pub mod care;`); `game/tests/all/main.rs` (`mod horse_care_tests;`).
- After 07: `rotland/src/main.rs` (`mod horse_ride;`, and `mod horse_ride_play_tests` if it is outside the test folder); `game/tests/all/main.rs` (`mod horse_ride_play_tests;`); `game/src/lib.rs` (re-export of `Riding` already exists; add `riding_water` items only if the test needs them).
- After 08: `rotland/src/main.rs` (`mod horse_care_play;`); `game/tests/all/main.rs` (`mod horse_care_play_tests;`).
- After 09: `game/tests/all/main.rs` (`mod horse_save_ride_tests;`).

## Merge order and bakes
1. Merge wave 1 (01-05) + the lead-only lines above. Run `tools/merge_wave.sh check`.
2. **Bake #1** (after wave 1): `flock /tmp/rotland-heavy.lock cargo run --release -p baker`. Puts `horse_saddle` and the six rider clips into `assets/models.pack`. Check the rider clip lengths in the baked data (R52-04 test).
3. Merge wave 2 (06) + lines. `tools/merge_wave.sh check`.
4. Merge wave 3 (07) + lines. Look at the 12 gait pictures, the mount and the solid picture, and the ride run stats line. `tools/merge_wave.sh check`.
5. Merge wave 4 (08) + lines. Look at the five care pictures. `tools/merge_wave.sh check`.
6. **Bake #2** only if a model or clip changed after bake #1 (check the helpers' notes). Otherwise skip.
7. Merge wave 5 (09) + lines. Its pictures and FPS are the lead's round pictures.

## Lead checks at the end
- `tools/merge_wave.sh check`; `flock /tmp/rotland-heavy.lock cargo build --profile play`.
- Round pictures on one sheet (`tools/pic_sheet.py`): the 12 gaits (side/front/back x 4 gaits), mount, solid, care (5), saddle, clips. Look at each rider picture yourself (seat, knees, elbows, hands, saddle position).
- `--horse=ride` prints `horse ride: PASS` twice.
- Ride scene FPS (`tools/perf_scenes.sh --set ride`): average >= 20 FPS (owner's rule). Report it.
- Save/load keeps the saddled horse; old save copy loads; real save checksums unchanged.
- Update `docs/STATUS.md` (R52 row, what is open) and `docs/DECISIONS.md` if a number changed. Run `tools/merge_wave.sh clean`.

## Owner decisions (ask about feel, not code)
1. Horse price $250 and saddle $40 (data numbers, change freely).
2. Team and dog only keep up by the old teleport rule (45 m / 60 m). Say if they should run faster on a horse.
3. E does four things near the horse (mount, feed, saddle, follow/stay): order in R52-08 item 3.
4. No shooting or melee from the saddle until R53 (default).
5. Stamina: a full gallop lasts 10 s.
6. Dealer stands by the gun shop; no paddock or stable model exists. An art task if the owner wants one.

## Known risks (for the final report)
- `horse_mesh.py` (849 lines) and `build_horse.py` (654 lines) are over the size rule (R51 known). Not split in R52.
- The gate's number check skips `game_world/` (R51 known). Numbers there are checked by hand in review.
- Character clip rate: `build_characters.py:43` is 30 fps (R51 notes said 24). Verified in R52-04.
- Team and dog "keep up" was not built (no car rule exists). Measured in R52-07.

## Done when
- Owner: buys a horse and a saddle at the dealer, saddles, rides (walk, trot, gallop), trees and fences stop the horse, whistles it, sees it on the map, saves and loads.
- Test run: `--horse=ride` PASS twice (camp -> town); save and load keep the horse; old save loads.
- Pictures: every rider picture checked, no open FAULT.
- Gate PASS on every task; `tools/merge_wave.sh check` clean; `cargo build --profile play` clean; ride FPS average >= 20; `docs/STATUS.md` updated.
