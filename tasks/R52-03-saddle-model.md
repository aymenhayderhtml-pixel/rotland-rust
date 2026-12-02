# R52-03: detailed saddle model (rigid, drawn on the `saddle` joint)

Wave 1 (art only; no Rust). Read first: `tasks/R52-common.md` (saddle lead default, trap 6, the file-size rule), `tools/blender/animals/horse_rig.py` (line 18: the `saddle` bone), `tools/blender/animals/build_horse.py` (its helpers and how it exports; reuse, do not edit), `tools/blender/common.py`, `tools/blender/palette.py`, `tools/README_TOOLS.md`, `docs/ANIMAL_CONTRACT.md`.

Test: saddle_model

Files: tools/blender/animals/saddle_mesh.py (new), tools/blender/animals/build_saddle.py (new), assets/models/animals/horse_saddle.glb (new output), assets/models/_previews/horse_saddle_*.png (new previews), game/tests/all/horse_saddle_tests.rs (new), tasks/R52-03-saddle-model.md

## Goal
A detailed western-style saddle as its OWN model `horse_saddle`, separate from the horse skin. The game draws it at the horse's `saddle` joint matrix each frame (R52-07), so it moves with the spine (rear, gallop). It must look like a real saddle from the side, front and back, with many small parts.

## Do
1. `saddle_mesh.py` (new, one topic, under ~300 lines): build the saddle from many parts, never plain boxes. Minimum 25 parts, budget 1500-2500 tris. Required parts (each its own named object): saddle pad (blanket under the seat, slightly wider), seat (rounded), pommel with horn, cantle (rear arch), two fenders (leather, hanging to the sides), two skirts, two stirrup leathers and two stirrups (metal, with a tread), a girth strap with a cinch ring, two billets, front and back rigging rings, a row of stitch studs, a seat cover seam (thin raised strips). Colours from `palette.py` (leather browns, a metal grey); add a palette name in Worker notes if none fits.
2. Coordinates: the model origin is the `saddle` joint. Read `horse_rig.py:18`: the joint head is (0.0, -0.02, 1.46) in horse space (Z up), tail (0.0, 0.12, 1.46). The saddle seat must sit on the horse's back: its underside at about z = 0.0 to -0.02 in model space (the blanket touches the back at z ≈ -0.04). The seat's top is about 0.14 m above that. Give the numbers in Worker notes after you measure them on the built model (bounds).
3. `build_saddle.py` (new): exports `assets/models/animals/horse_saddle.glb` (no skin, no animation, one scene, Z up, metres). Use the same FPS and units as the other animal builds only if they matter for a static model (say which). Check the export: one node, no armature, bounds printed.
4. Previews: a front, side and back picture (`horse_saddle_side.png`, `_front.png`, `_back.png`) plus one close-up of the pommel and stirrup. LOOK at each one. Describe each in one line in Worker notes (what you see, not what you expected).
5. Check the baker takes a static glb from `assets/models/animals/`: read `baker/src/bake.rs` (or `baker/src/main.rs`) for how animal folders are treated. If it requires a skin, STOP and write the question in Worker notes (do not change the baker). Do NOT run the baker yourself: the lead bakes.
6. `game/tests/all/horse_saddle_tests.rs` (new; lead adds `mod horse_saddle_tests;`): read the glb file with the existing `pack`/glTF helper used by `horse_clip_tests` and check: one mesh-carrying node, triangle count 1500-2500, at least 25 mesh primitives or parts, bounds height of the saddle between 0.25 and 0.40 m, width between 0.30 and 0.45 m, length between 0.55 and 0.75 m, and the seat underside not below z = -0.06 m. Show one assertion failing on purpose before the real value (one line in Worker notes).

## Required checks
- `flock /tmp/rotland-blender.lock blender -b --python tools/blender/animals/build_saddle.py` (only this command; never another Blender run in parallel).
- `tools/gate.sh --task tasks/R52-03-saddle-model.md --quick` while fixing, then the full gate in the FOREGROUND until `GATE: PASS`.
- The three previews and the close-up must be inspected and described in Worker notes.

## Do NOT touch
`tools/blender/animals/{horse_mesh,build_horse,horse_rig,horse_poses,horse_gaits,horse_ik}.py` (R51 files; read only), `tools/blender/characters/*`, `rotland/`, `humanoid/`, `game*/src/`, `data/`, `docs/`, `*/src/lib.rs`, `.commandcode/`, `model`. Do not re-bake `models.pack`.

## LEAD FIXES (these win over the rest of this file)
- No sound, no music (the owner adds his own).
- Do not make the saddle part of the horse model. A separate model is what lets the game hide it when the horse is not saddled.
- Stirrups hang at the sides of the horse, not inside the horse: their tread is about 0.25 m below the seat in model space. Check this in the side picture, not only in numbers.
- If the picture shows a seat that floats or sinks into the back, fix the numbers and show a second picture. Do not describe a fault as fine.

## Worker notes
(the part list in one line, the palette used, the bounds you measured, the three picture descriptions, the baker answer, the failing assertion you showed)

## Gate report
