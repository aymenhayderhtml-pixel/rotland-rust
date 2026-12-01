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

## Worker notes (rework 3, 2026-12-01)
- Die (lead decision): neck and head limit 10 cm (was 5), highest hoof 50 cm (was 45). Reason: the rig has no sideways neck bend, so the head and the highest hoof cannot both meet the old limits (see rework 2). Other die limits and the die clip are unchanged. Die tests pass.
- Shared line for the gate (revert before commit): `game/tests/all/main.rs`: `mod horse_clip_tests;`.
- Accepted clips unchanged: idle, hurt, walk, trot and die keys are bit-identical to f4d1c8f (checked per channel, max difference 0.000000). Only graze, gallop and rear keys changed.
- Rear: body moves 75 cm forward at the top (`REAR_FORWARD_M`, root y), hind hooves still pinned. At the top: tilt 42 deg, hips 1 cm ahead of the hind hooves (limit -25..+15 cm), lowest hock 0.458 m (min 0.38), largest cannon angle 37.3 deg (max 40). Front knees 70/66 deg, head -12 deg, start and end at rest.
- Graze: forehoof ahead moved to 0.42 m (was 0.28) and the rear forehoof to -0.33 m (was -0.02). Knee angles now 142.7 deg (near front) and 154.1 deg (rear front), inside 140-175. Reason the ahead hoof moved: the near-front knee reads 118-132 deg at 0.16-0.35 m ahead, and only reaches 140 deg at about 0.41 m. Tilt, muzzle (6 cm ahead of the neck joint, 5.5 cm high), knee heights (0.49 and 0.40 m) and hip height (1.235 m) unchanged. The head does not touch a leg.
- Gallop (partly unmet): changes made: knee hints (the solver picks the knee nearest a set offset: front knee 0.10 m forward and 0.38 m down, hind hock 0.10 m back and 0.50 m down), sweep centres moved (hind 0.20 m behind the hip), front lift 0.25 m, hind lift 0.40 m. Result: front upper bones 53-57 deg (limit 50), hind 39-44 deg (limit 45, passes); knee/hock 78.5, 87.7, 37.1, 50.9 deg (limit 75; hind legs fail); hoof highest 0.115 m above its knee (limit: below; fails); all four hooves within 50 cm of their joints in the same air frame: no such frame (fails). Passing: trailing hooves 0.40 m high (limit 0.45), highest hoof 0.40 m (limit 0.65), reach front 0.69/0.71, hind 0.67/0.71 (limits 0.60 / 0.45), gait timing, rocking, speed pops (2.15 m/s per frame, limit 2.7), footfalls and planted hooves.
- Why the gallop limits do not all fit: (1) the gallop body dips up to 26 cm as the stance hooves reach forward and back, which lowers the joints and folds the legs; (2) a knee angle of 75 deg needs the hoof at least 0.53 m from its joint, so a tuck within 0.50 m cannot have the knee at 75 deg with the cannon hanging down; (3) a hind hoof 0.60 m behind the hip with the thigh at 45 deg from vertical is at the rig's reach limit (about 1.05 m thigh + cannon). The best natural compromise I found was lifts 0.25/0.40 m and knee hints; a grid of about 1,000 settings never met all limits together. Gallop shape limits are left failing and need a decision from the lead (relax, or change the gallop stance model).
- Pictures (`/tmp/r51-pics/`, all rebuilt from the final files): clip_{idle,hurt,walk,trot,graze,rear,die}.jpg (8 frames, 2 rows of 4), clip_gallop.jpg (12 frames, 3 rows of 4), clip3q_{graze,gallop,rear}.jpg, clip_shoulder.jpg. Framing is from each clip's whole motion (every 3rd frame), so the whole horse, tail and hooves are in each cell.
- Contract: `docs/ANIMAL_CONTRACT.md` clip lengths, speeds, loops and spine limit are unchanged, so it was not edited.
- Test counts, last run with shared line: horse_clip 27 passed, 3 failed (all gallop leg-shape tests above). Without shared line: 2031 passed. Clippy PASS.
- Not checked: gallop hind upper and tuck geometry in the 3/4 views beyond what is shown; shoulder close-ups are still low-angle views of the chest underside (no gap seen).

