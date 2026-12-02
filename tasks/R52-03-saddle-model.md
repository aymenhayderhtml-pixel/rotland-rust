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
- **Files**: `tools/blender/animals/saddle_mesh.py` (parts and shape helpers in one file, 184 lines; a separate `saddle_shapes.py` was made, then folded back in to stay in scope), `tools/blender/animals/build_saddle.py`, `assets/models/animals/horse_saddle.glb`, `game/tests/all/horse_saddle_tests.rs`. The previews are in `assets/models/_previews/` and are gitignored by the repo (not committed).
- **Shared-file lines (for the lead)**: `game/tests/all/main.rs` needs `mod horse_saddle_tests;` after `mod horse_save_tests;`. I added it for the gate and reverted it before commit. Not added to main.rs in the commit.
- **Part list (30 mesh nodes under one root `horse_saddle`, a static empty)**: pad (blanket, `shirt_red`), pad_binding_L/R, seat, seat_seam_L/R, seat_rim, pommel, horn, cantle (5 lumps), cantle_strings, girth, cinch_ring, rigging_front, rigging_back, dirt (3 spots), fender_L/R, studs_L/R (8 brass each), fringe_L/R (9 strings each), stirrup_leather_L/R, stirrup_iron_L/R (8-bar loops, tread at the bottom), skirt_L/R, billet_L/R.
- **Palette**: `shirt_red` (blanket), `leather`, `horse_dark` (seams), `metal`, `brass` (studs), `dirt`. All already in the palette, no new names.
- **Measured bounds (model metres, origin = saddle joint, Blender Z up)**: x -0.216..0.216 (width 0.432), y -0.340..0.340 (length 0.680), z -0.235..0.150 (height 0.385). Triangles 1972 (budget 1500-2500). Seat underside at z 0.0 (the blanket bottom at z -0.04). Stirrup tread bottom at z -0.235, about 0.23 below the seat underside. Stirrups sit at |x| 0.19.
- **Baker**: a static glb with no skin is accepted. `baker/src/skeleton.rs:9-12` returns no skeleton and no clips when there is no skin. I did not run the baker. Budget cap for `animals` is 4000 (`data/budgets.json`), so 1972 fits.
- **Pictures** (`assets/models/_previews/`, all checked):
  - `horse_saddle_side.png`: a dark leather saddle with a red blanket edge under it, brass studs down the fender, fringe strings hanging, the cinch ring and girth below. The pommel and cantle lumps stick out at the ends.
  - `horse_saddle_front.png`: the seat dome, two fenders hanging down at the sides, stirrup irons hanging at the outer edges, the red blanket showing under the seat.
  - `horse_saddle_back.png`: the cantle with strings, the back rigging ring, the cinch ring and the girth strap under the seat. The stirrup irons are visible at the sides.
  - `horse_saddle_closeup.png`: the pommel (faceted leather ball) with its small horn, and the stirrup iron loop with its leather below. The close-up uses its own camera (the shared preview camera never frames closer than 0.5 m).
- **On the horse (scratch check, not in the repo)**: rendered with the rest-pose bay horse (`horse_mesh.build_mesh`) with the saddle placed at the joint `(0, -0.02, 1.46)`. The seat sits on the back, not sunk into it, and the blanket is hidden under the seat from the side. Pictures: `/tmp/claude-1000/-home-aymen-Documents-rotland-rust/ec9bd06b-927b-4615-bf5b-f3d4671fb510/scratchpad/horse_saddle_on_side.png`, `.../horse_saddle_on_34.png` and `.../horse_saddle_on_front.png` (the front zoom is blocked by the neck, so use the standalone front preview). Judged by eye only; the R52-07 in-game check is still needed.
- **Failing assertion shown first**: with `HEIGHT_M` set to (0.25, 0.30), `saddle_model_size_window_height_width_length` failed with `height 0.385 m outside (0.25, 0.3)`. Then restored to (0.25, 0.40). Full gate (quick and full) then passed clippy and all tests (2151 passed, incl. 4 saddle tests).
- **Test reader**: the test reads the glb itself (`horse_clip_tests::glb` is private to its module). It applies node transforms, so sizes are world sizes. glTF Y = Blender Z.
- **Gate scope check (FAIL)**: the only failing check. Two causes: (1) the gate's `Files:` parser keeps the `(new)` suffixes, so every annotated path looks out of scope (`tools/gate_checks.py:93-104`), and this affects every R52 task file. (2) the shared `main.rs` line above. Lead: please decide how to handle the parser.
- **Numbers**: the test windows and the part-count floor are tagged `// new: DECISIONS 2026-12-02 (R52-03 ...)`. The lead must add the matching rows to `docs/DECISIONS.md` (not done here: docs are not in my files).
- **Open question**: the stirrup tread sits 0.235 below the seat underside, while the brief said "about 0.25 m below the seat". I kept the height window (0.25-0.40 m) instead, so the tread is slightly higher than 0.25 m. Tell me if the lead wants it at 0.25 exactly, which would make the model 0.40 m tall (at the window limit).

## Gate report
- date: 2026-12-02
- base: main
- files changed (5): assets/models/animals/horse_saddle.glb, game/tests/all/horse_saddle_tests.rs, game/tests/all/main.rs, tools/blender/animals/build_saddle.py, tools/blender/animals/saddle_mesh.py
- tests passed: 2151
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
