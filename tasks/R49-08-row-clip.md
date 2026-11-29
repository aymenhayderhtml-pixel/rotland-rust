# R49-08: rowing clip for the seated player (Blender pose), baked

Wave 1. Read first: `tasks/R49-common.md`, `AGENTS.md`, the `blender-art` skill rules. Blender only via `flock /tmp/rotland-blender.lock blender -b --python <script>`.

Files: tools/blender/characters/poses_boat.py (new), the ONE place that lists pose files for the character build (find it; add one line), humanoid/src/boat_anim.rs (new), humanoid/src/boat_anim_tests.rs (new), tasks/R49-08-row-clip.md

## Goal
The owner asked for a real "sit + row" animation (not the car steering pose). Make one looping clip `boat_row` that R49-06b plays while rowing.

## Read first
- `tools/blender/characters/poses_car.py` (clip dict format: `length`, `loop`, `frames` {time: {bone: rot or {rot, loc}}}); copy `car_sit_drive` hips/legs (seated, hips -0.45) as the base.
- Find how pose files become clips in the character `.glb` / models.pack (grep `poses_car` in `tools/blender/` and `baker/`). Register `poses_boat.py` the same way. Write the path in Worker notes.
- `humanoid/src/car_anim.rs:17-18` and `humanoid/src/car_anim_tests.rs:33-47` (the clip-name test pattern).

## The clip `boat_row` (2.0 s loop, `// new: DECISIONS 2026-11-29 (R49-08 row clip)`)
Seated facing the stern (rowers face backwards; the code will place the player that way), legs bent, feet braced.
- 0.0 s catch: torso leans forward ~25 deg, arms straight forward at chest height, hands together as if gripping two oar handles ~0.5 m in front.
- 0.8 s drive end: torso leans back ~15 deg, elbows bent and pulled back past the ribs, hands at the lower chest.
- 1.0-2.0 s recovery: hands drop slightly and push forward, torso returns to the catch (back at 2.0 = same as 0.0).
- Small head nod with the stroke. Both arms mirror each other.

## Code
`humanoid/src/boat_anim.rs`: `pub const BOAT_ROW_CLIP: &str = "boat_row";` plus doc comment. Test in `boat_anim_tests.rs`: the clip name exists in `poses_boat.py` (copy the car test). Lib line `pub mod boat_anim;` in `humanoid/src/lib.rs`: add for the gate, revert, list in Worker notes.

## Build and check
1. Rebuild the character model(s) with the existing build script that runs the pose files (find it). Render 3 pictures of the character at 0.0, 0.8, 1.4 s of `boat_row` (side view) to `/tmp/r49-row/`. LOOK at them with Read; one line each in Worker notes. Arms must not go through the body.
2. Bake check: `flock /tmp/rotland-heavy.lock cargo run --release -p baker`; confirm the clip is in the output (paste the line). Do not commit `assets/models.pack`.
3. `tools/gate.sh --task tasks/R49-08-row-clip.md` until `GATE: PASS`. Commit only your files.

## Worker notes
