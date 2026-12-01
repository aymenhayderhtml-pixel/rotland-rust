# R51 round: the horse (helpers + lead Claude)

Rules: `tasks/LEAD.md`, `tasks/R51-common.md`. Decisions: `docs/DECISIONS.md` (2026-12-01 row).

## Waves (no two tasks in the same wave share a file)
| Wave | Task | What | Files (short) | Parallel with |
|---|---|---|---|---|
| 1 | R51-01 | Horse model, own rig (`saddle` bone), 4 coats, `ANIMAL_CONTRACT.md` | `tools/blender/animals/{horse_rig,horse_mesh,build_horse}.py`, `horse_{bay,chestnut,black,dapple}.glb`, `docs/ANIMAL_CONTRACT.md` | 02, 03, 04 |
| 1 | R51-02 | `data/horse.json`, pure taming rules, follow/stay, save list | `data/horse.json`, `game_world/src/horses/*.rs`, `game/tests/all/horse_taming_tests.rs` | 01, 03, 04 |
| 1 | R51-03 | Deterministic plains herd spots, trip-sight proof, herd AI/motion | `data/horse_herds.json`, `world/src/horse_spots.rs`, `world/tests/horse_spots_tests.rs`, `game_world/src/horse_herds/*.rs`, `game/tests/all/horse_herd_tests.rs` | 01, 02, 04 |
| 1 | R51-04 | `--horse=` flags + plains pose finder + F1 horse row (no R51-01..03 deps) | `rotland/src/app/test_flags/{horse,horse_tests,mod,apply}.rs`, `rotland/src/dev_panel/{horse_spots,mod,draw,actions}.rs` | 01, 02, 03 |
| 2 | R51-05 | 8 clips, 60 fps (no 1.25x), ground + no-slide tests, filmstrips | `tools/blender/animals/{horse_poses,build_horse}.py`, `horse_*.glb`, `game/tests/all/horse_clip_tests.rs` | 06a |
| 2 | R51-06a | World herds, draw/animate, throttle, shoot wild (hurt/die, no drops), `herd|coats` poses | `rotland/src/horse_view.rs`, `rotland/src/wildlife.rs`, `rotland/src/app/{frame_horses,frame_sim,render_frame,start_world,stats}.rs`, `frame_world/gun.rs`, `frame_actors_combat.rs`, `test_flags/apply.rs` | 05 |
| 3 | R51-06b | E feed/follow/stay, trust bar HUD, catch-up, save/load, `clips|approach|feed|follow|stay|tame` | `rotland/src/{horse_view,horse_tame_play,horse_save}.rs`, `app/{frame_horses,frame_sim,frame_world,frame_ui/hud,save_load,start_world,stats}.rs`, `frame_world/horse_interact.rs`, `test_flags/{apply,horse,tick}.rs`, `rotland_ui/src/hud/{horse,state,draw,mod}.rs` | alone |
| 4 | R51-07 | Old-save test, whole-tame test, all flag shots, `tame` run, plains FPS, CODEMAP, README_TOOLS | `game/tests/all/horse_save_tests.rs`, `rotland/src/horse_view{/tame_tests.rs,.rs}`, `tools/{perf_scenes.sh,README_TOOLS.md}`, `docs/CODEMAP.md` | alone |

## Overlap proof
- Wave 1: `01` touches only `tools/blender/animals/`, `assets/models/animals/`, `docs/ANIMAL_CONTRACT.md`; `02` touches `data/horse.json`, `game_world/src/horses/`, `horse_taming_tests.rs`; `03` touches `data/horse_herds.json`, `world/src/horse_spots.rs`, `world/tests/`, `game_world/src/horse_herds/`, `horse_herd_tests.rs`; `04` touches only `rotland/src/app/test_flags/` and `rotland/src/dev_panel/`. Disjoint sets.
- Wave 2: `05` touches only `tools/blender/animals/`, `assets/models/animals/`, `horse_clip_tests.rs`; `06a` touches only `rotland/src/` (now also `test_flags/{horse,horse_tests}.rs` and `dev_panel/horse_spots.rs`). Disjoint sets.
- Wave 3 (`06b`) and Wave 4 (`07`) each run alone.
- Lead-only shared lines added at merge:
  - After 02: `game_world/src/lib.rs` (`pub mod horses;`), `game/src/lib.rs` (`horses` re-export), `game/tests/all/main.rs` (`mod horse_taming_tests;`).
  - After 03: `world/src/lib.rs` (`pub mod horse_spots;`), `game_world/src/lib.rs` (`pub mod horse_herds;`), `game/src/lib.rs` (`horse_herds` re-export), `game/tests/all/main.rs` (`mod horse_herd_tests;`).
  - After 05: `game/tests/all/main.rs` (`mod horse_clip_tests;`).
  - After 06a: `rotland/src/main.rs` (`mod horse_view;`), `rotland/src/app/mod.rs` (`mod frame_horses;`), `rotland/src/app/state.rs` (`ActorsState.horses`).
  - After 06b: `rotland/src/main.rs` (`mod horse_tame_play; mod horse_save;`), `rotland/src/app/state.rs` (`SessionState.horse_tame_run`).
  - After 07: `game/tests/all/main.rs` (`mod horse_save_tests;`).

## Merge order & Baker steps
1. Merge Wave 1 (`01`, `02`, `03`, `04`) + lead shared lines. Run `tools/merge_wave.sh check`.
2. **Bake #1**: `flock /tmp/rotland-heavy.lock cargo run --release -p baker` (puts `horse_{bay,chestnut,black,dapple}` rest models + skeletons in `assets/models.pack`).
3. Merge Wave 2 (`05`, `06a`) + lead shared lines. Check `herd` and `coats` pictures. Run `tools/merge_wave.sh check`.
4. **Bake #2**: `flock /tmp/rotland-heavy.lock cargo run --release -p baker` (puts all 8 horse clips into `assets/models.pack`).
5. Merge Wave 3 (`06b`) + lead shared lines. Check `--horse=tame` log (`horse tame: PASS`) and `approach`/`feed`/`follow`/`stay` sheet. Run `tools/merge_wave.sh check`.
6. Merge Wave 4 (`07`) + lead shared lines. Run `tools/merge_wave.sh check`.

## Lead checks at the end
- `tools/merge_wave.sh check`, then `flock /tmp/rotland-heavy.lock cargo build --profile play`.
- Filmstrips (`assets/models/_previews/horse_bay_*.png`) and all `--horse=` flag shots in one sheet (`tools/pic_sheet.py`).
- Scripted `--horse=tame` run prints `horse tame: PASS`.
- Plains herd FPS via `tools/perf_scenes.sh --set plains`: average >= 20 FPS on owner laptop.
- Copy of old R50 save loads with 0 horses; real save folder untouched.
- Update `docs/STATUS.md` and run `tools/merge_wave.sh clean`.

## Done when (owner play test)
- Wild horse herds of 3-5 seen commonly on plains trips (never in water/roads/buildings/towns).
- Careful approach + 3 feeds fills trust bar and tames horse (~1-2 min visit); sprinting/gunshots rear + flee + lower trust.
- Tamed horse follows, `E` switches follow/stay, saved across reload, never respawns wild; wild horses can be shot (no drops); 0 sounds; >= 20 avg FPS.
