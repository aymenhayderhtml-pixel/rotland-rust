# R51-05: horse animation clips, filmstrips, ground & no-slide checks

Wave 2 (needs R51-01 merged; runs in parallel with R51-06a). Read first: `tasks/R51-common.md`, `tools/blender/animals/{wild_poses,build_wild}.py`, `humanoid/src/boat_anim_tests.rs`.

Test: horse_clip

Files: tools/blender/animals/horse_poses.py, tools/blender/animals/build_horse.py, assets/models/animals/horse_bay.glb, assets/models/animals/horse_chestnut.glb, assets/models/animals/horse_black.glb, assets/models/animals/horse_dapple.glb, game/tests/all/horse_clip_tests.rs, tasks/R51-05-horse-clips.md, tools/blender/animals/horse_ik.py, tools/blender/animals/horse_gaits.py, tools/blender/animals/horse_clip_keys.py, game/tests/all/horse_clip_tests/mod.rs, game/tests/all/horse_clip_tests/glb.rs, game/tests/all/horse_clip_tests/graze.rs, game/tests/all/horse_clip_tests/gait.rs, game/tests/all/horse_clip_tests/rear_die.rs, game/tests/all/horse_clip_tests.rs

## Goal
Author the 8 horse clips (`idle`, `graze`, `walk`, `trot`, `gallop`, `rear`, `hurt`, `die`) at 60 fps (proving no 1.25x length bug), keep hooves on the ground without sinking or sliding at each gait's speed in `data/horse.json`, export all 4 coats, render 8-frame filmstrips, and verify in Rust `.glb` tests.

## Do
1. `horse_poses.py` (`FPS = 60`, keyed every frame):
   - `idle` (2.0 s loop): calm breathing, subtle weight shift, ear flick, tail swish.
   - `graze` (3.0 s loop): arched neck & head down to ground (`z >= 0`), soft jaw chew, tail flick.
   - `walk` (1.0 s loop, matches `walkSpeedMps` 1.6 m/s): 4-beat lateral walk; planted hooves stay at `z ~ 0.0` during stance and sweep back by ~1.6 m/s * stance_dt so hooves do not slide.
   - `trot` (0.7 s loop, matches `trotSpeedMps` 4.0 m/s): diagonal pairs (FL+BR, FR+BL); stance hooves at `z ~ 0.0`, stride ~2.8 m.
   - `gallop` (0.5 s loop, matches `gallopSpeedMps` 9.0 m/s): asymmetrical 3-beat/suspension gallop; body lift on suspension, hooves clear `z >= 0`.
   - `rear` (0.9 s once): front hooves lift high, neck arches, body pitches back on hind legs, lands smoothly back on all 4 hooves by 0.9 s.
   - `hurt` (0.5 s once): head flinch, shoulder recoil, returns to rest.
   - `die` (1.2 s once): collapses onto side and holds final pose; lowest vertex `z >= 0.0`.
2. `build_horse.py`: ensure `scene.render.fps = horse_poses.FPS` (60) and `fps_base = 1.0` before exporting all 4 `.glb`s. Run `_ground_check` per clip (`min >= -0.001 m`) and render 8-frame filmstrips (`assets/models/_previews/horse_bay_<clip>.png`). Combine all 8 strips into `/tmp/r51-pics/horse_clips.jpg` via `tools/pic_sheet.py`.
3. `game/tests/all/horse_clip_tests.rs`: parse each `assets/models/animals/horse_*.glb` directly (matching `humanoid/src/boat_anim_tests.rs` GLB reader):
   - All 4 `.glb`s contain all 8 clips and the `saddle` joint.
   - Every clip's GLB duration matches `data/horse.json` / table within `0.02 s` (proves NO 1.25x export scaling).
   - Loop clips (`idle`, `graze`, `walk`, `trot`, `gallop`) close cleanly (first pose vs last pose within tolerance).
   - Stance check: during `walk` and `trot`, `paw_FL` lowest height hits ground (`0.00..0.15 m`, never < `-0.02 m` underground and never floating > `0.15 m` all clip) and moves backward during stance at matching gait speed without sliding.

## Shared lines (revert before commit; list in Worker notes)
- `game/tests/all/main.rs`: `mod horse_clip_tests;`

## Required checks
- Run `flock /tmp/rotland-blender.lock blender -b --python tools/blender/animals/build_horse.py`; look at `/tmp/r51-pics/horse_clips.jpg` and write one line per clip in Worker notes.
- `tools/gate.sh --task tasks/R51-05-horse-clips.md` in FOREGROUND -> `GATE: PASS`.

## Do NOT touch
`tools/blender/animals/horse_rig.py`, `horse_mesh.py`, `docs/ANIMAL_CONTRACT.md`, `data/horse.json`, `rotland/`, `world/`, `game_world/`, `assets/models.pack`, `LEAD.md`, `AGENTS.md`, `CLAUDE.md`, `.commandcode/`, `model`.

## LEAD FIXES (these win over the rest of this file)
- Check ALL FOUR hooves in walk and trot, not just `paw_FL`: lowest point of each hoof's mesh (not only its bone) within -0.02..0.03 m while planted, and less than 0.10 m slide per stance at the clip's gait speed. Gallop: no hoof below -0.02 m, and every hoof touches the ground once per stride.
- The clip lengths come from the table in `R51-common.md` (they are not in `data/horse.json`); the gait speeds come from `data/horse.json`.
- Look at every filmstrip for torn joints (LEAD FIXES 7), legs bending the wrong way (knees fold the front legs back, hocks point backward), a stiff neck, and grazing that doesn't reach the grass. If the MODEL has to change to fix something, don't edit it: describe it in Worker notes.
- A test that passes doesn't prove the motion looks natural. Your notes need one honest line per clip.
- **Spine limit (measured by R51-01, `/tmp/r51-pics/horse_spine.jpg`):** `spine` and `chest` may each pitch at most 3 degrees from rest in every clip, because bigger bends show ridges along the back. Pitch or roll the whole body (`root`/`hips`) for `rear`, `gallop` and `die`, and use the neck and legs for the rest. Add a test that reads each `.glb` and fails if any keyframe goes past 3 degrees.

## Worker notes

## Gate report
- date: 2026-12-01
- base: main
- files changed (16): assets/models/animals/horse_bay.glb, assets/models/animals/horse_black.glb, assets/models/animals/horse_chestnut.glb, assets/models/animals/horse_dapple.glb, game/tests/all/horse_clip_tests/gait.rs, game/tests/all/horse_clip_tests/glb.rs, game/tests/all/horse_clip_tests/graze.rs, game/tests/all/horse_clip_tests/mod.rs, game/tests/all/horse_clip_tests/rear_die.rs, game/tests/all/horse_clip_tests.rs, tasks/R51-05-horse-clips.md, tools/blender/animals/build_horse.py, tools/blender/animals/horse_clip_keys.py, tools/blender/animals/horse_gaits.py, tools/blender/animals/horse_ik.py, tools/blender/animals/horse_poses.py
- tests passed: 2031
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
