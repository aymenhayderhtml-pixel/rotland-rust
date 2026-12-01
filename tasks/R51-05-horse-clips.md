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
- files changed (15): assets/models/animals/horse_bay.glb, assets/models/animals/horse_black.glb, assets/models/animals/horse_chestnut.glb, assets/models/animals/horse_dapple.glb, game/tests/all/horse_clip_tests/gait.rs, game/tests/all/horse_clip_tests/glb.rs, game/tests/all/horse_clip_tests/graze.rs, game/tests/all/horse_clip_tests/mod.rs, game/tests/all/horse_clip_tests/rear_die.rs, tasks/R51-05-horse-clips.md, tools/blender/animals/build_horse.py, tools/blender/animals/horse_clip_keys.py, tools/blender/animals/horse_gaits.py, tools/blender/animals/horse_ik.py, tools/blender/animals/horse_poses.py
- tests passed: 2031
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)

## Worker notes (rework 4, gallop only, 2026-12-01)
- REAL CAUSE (confirmed): `gait_pose` passed all four hoof targets to `fit_drop`, so a hoof in the AIR whose arc was out of reach lowered the whole body. Root height (glb, phase: before -> after): 0.00 +0.020 -> +0.000; 0.20 -0.156 -> -0.038; 0.27 -0.165 -> -0.040; 0.40 -0.044 -> -0.024; 0.53 -0.216 -> +0.002; 0.60 -0.227 -> +0.024; 0.67 -0.246 -> +0.035; 0.73 -0.119 -> +0.040; 0.87 -0.040 -> +0.030.
- Fix in `horse_gaits.py`: (1) body height is a smooth curve `GALLOP_BODY_AMP_M * cos(2*pi*(phase - 0.75))` (+-4 cm, lowest at 0.25, highest at 0.75). (2) Planted hooves alone set the body (`fit_drop` on the planted set); air hooves are then solved with the body fixed, so an air hoof never lowers it. (3) Air hooves are pulled radially toward their joint when their fetlock is outside the reach band (75 deg knee minimum, 97% of full leg maximum); the pull is smoothed (soft min/max) and ramps in over the first and last 35% of the air phase, so hoof speed stays continuous. (4) The arcs: plateau-shaped lift (rises fast after lift, lower under the joint mid-air, cosine tilt so it is higher at the back swing and forward landing): front 0.20 m, hind 0.30 m. (5) Shoulder (6 cm) and hind (3 cm) glide down eased in and out when the hoof is at its far back end. (6) HIND_OFF gallop -0.12 m. (7) The rock is a cosine (zero at phases 0.25 and 0.75) about the body centre, so the root keeps its height; the planted legs are re-solved by IK, so they stay planted.
- Why the earlier arcs failed (the cause behind the tuning): the hoof's speed is continuous (about -9 m/s at lift), so after lift the hoof keeps moving back about 0.33 m past its stance end, beyond the leg's reach at low height. Continuity can't be broken (no pops), so the arc must be high at the back and forward ends and the reach pull must act smoothly.
- Limits (before -> after, glb):
  a. chest up-and-down 0.307 -> 0.084 m (limit 0.16); hips 0.242 -> 0.129 m (0.16); root range 0.286 -> 0.080 m (0.12); mean root in the air -0.117 -> +0.022 m vs on the ground -0.102 -> -0.023 m (air must be higher): NEW test, failed before.
  b. front upper bones (max from vertical): FL 53.4 -> 46.1, FR 57.2 -> 41.3 deg (limit 55; before FR failed); hind BL 38.9 -> 37.6, BR 43.9 -> 43.7 deg (45).
  c. knee and hock angle (min): FL 78.5 -> 123.1, FR 87.7 -> 119.3, BL 37.1 -> 86.5, BR 50.9 -> 84.2 deg (75; before BL failed); hoof below its joint: highest hoof minus knee height +0.115 -> -0.038 m (must be below): before failed.
  d. all four hooves in one air frame with forward/back offset from each joint <= 0.50 m: 0.341 -> 0.452 m. NOTE: the before value already passed this test (it is a forward/back test, which the old straight-line test was not); the old straight-line test was replaced.
  e. front reach 0.689/0.707 -> 0.700/0.676 m (>= 0.60, passed before and after); hind reach 0.674/0.710 -> 0.712/0.750 m (>= 0.45, passed); trailing hoof (over 30 cm behind its joint) 0.398 -> 0.406 m (<= 0.45, passed both); highest hoof 0.40 -> 0.41 m (<= 0.65, passed both).
- Other gallop numbers: largest hoof speed change per frame (mesh sole) about 2.15 m/s (limit 2.7; before 2.15), planar 2.4 m/s; rock +-5.00 deg; neck swing 10 deg; footfalls, planted hooves, loop and no-pop tests pass.
- Seven unchanged clips: idle, hurt, walk, trot, die, graze, rear keys identical to 63dc546 on all four coats (max value difference 0.000000). (The comparison script's label says f4d1c8f; the base file was 63dc546.)
- Pictures: `/tmp/r51-pics/clip_gallop.jpg` (12 frames, 3 rows of 4) and `clip3q_gallop.jpg` (12 frames). Same camera for every frame of a clip; framing from the clip's whole motion. The 3/4 framing was changed to the largest half-extent (the horse fills about 75% of the cell). Other sheets were rebuilt with the same framing code; keys unchanged.
- Gate: with shared line, clippy PASS, 2062 tests pass (horse_clip 31). Scope fails only for main.rs and the new files (not in main's Files line). Without the line: 2031 pass, scope fails on the new files.
- Not done: the old gallop sheets' hind-leg look is better but still stiff in frames 4-6; the 12 frames of the 3/4 view show the legs tuck but do not show the hind leg reach as clearly as the side view.

