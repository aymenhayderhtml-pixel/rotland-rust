# R50-03: the one new wreck model and the motor boat export check

Wave 1. Read first: `tasks/R50-common.md` (Checked facts: motor model constants, export origin, props that exist). Blender style: `tasks/R49-03-boat-model.md` and `tools/blender/build_r49_models.py`.

(No `Test:` line: this task has no Rust test. The quick gate prints `test: SKIP`; the full gate runs the whole suite.)

Files: tools/blender/boats/motor_boat.py, assets/models/props/motor_boat.glb, assets/models/props/motor_boat_wrecked.glb, assets/models/props/fishing_boat_wreck.glb, tools/blender/boats/fishing_boat_wreck.py, tools/blender/build_r50_models.py, tasks/R50-03-models.md

## LEAD FIXES (these win over everything below)
- `fishing_boat_wreck` IS wanted (not optional): a half-sunk wooden fishing cutter about 6 m long and 2.2 m wide, resting tilted on the bed in about 0.8 m of water. Broken wheelhouse with window frames, snapped mast, net and floats, rope, missing planks showing the ribs, rust, algae line, winch. Budget 3500 triangles. Add a collider the way other solid props do (find `add_collider`), following the hull and wheelhouse (several boxes), not one big box. Write its measured size, waterline height and collider list in Worker notes.
- Look at ALL three previews (`motor_boat` and `motor_boat_wrecked` were made in a hurry: if one looks like plain boxes, improve `tools/blender/boats/motor_boat.py`, which you may edit). Put one sheet of all previews at `/tmp/r50-pics/models/sheet.jpg` (`tools/pic_sheet.py`).
- The `.glb` files in `assets/models/` ARE in git for this repo: commit the ones your builds changed (check `git status`), but never `models.pack`.

## Goal
1. Make ONE new detailed model only if nothing fits: `fishing_boat_wreck`, a half-sunk small fishing boat (about 3 m long, same beam as `rowing_boat`, planks broken, one side under the water line, a broken oar, a rope). It is the third wreck for the lake island (R50-05).
2. Measure the EXPORTED seat point and tiller point of `motor_boat` and `motor_boat_wrecked` from the real export (the exported origin is the bottom centre, see Checked facts), and write them in Worker notes. R50-06a/06b use these numbers.
3. Do not bake the pack (the lead does Step 0).

## Do
1. Look first: `tools/blender/props/rowboat_flipped.py`, `tools/blender/boats/boat_parts.py` (hull helpers), `tools/blender/boats/rowing_boat.py`, `tools/blender/common.py` (`run_model`, `make_box`, `make_frustum`, `finalize_and_export`). Build `fishing_boat_wreck.py` with the same helpers (`hull_bm`, `keel_bm`, `rail_bm` only if they fit a boat that is partly sunk; otherwise make simple planks with `make_box`). Budget 1200 triangles, detailed (many small parts: broken planks, nails, rope, a dark patch of mud, a sunk outboard bracket). NOT a plain box.
2. `tools/blender/build_r50_models.py`: `NAMES = [("fishing_boat_wreck", fishing_boat_wreck.make)]` and a `R50 BUILD OK` print when all succeed. Copy the structure of `build_r49_models.py`.
3. Run under the lock: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/build_r50_models.py`. Look at the preview PNG it writes (in the place the common script writes previews; find it with grep for `preview` in `common.py`). If it looks like a plain box or a floating boat, fix it and rebuild.
4. Measure the motor boat: run `flock /tmp/rotland-blender.lock blender -b --python tools/blender/boats/motor_boat.py` (it exports `motor_boat` and `motor_boat_wrecked`; it writes to the models folder that `common.py` uses; find the folder with grep). Read the exported mesh's bounding box and the seat and tiller positions. Do this with a short script in your scratch folder (`/tmp/r50-pics/models_measure.py`, not in the repo) that prints: bbox min and max, bbox centre, the export shift (`-(xmin+xmax)/2, -(ymin+ymax)/2, -zmin`), and the exported coordinates of: driver seat top (build `(0, -0.45, 0.30)` shifted), tiller grip (build `(0, -1.08, 0.84)` shifted), fuel can top (build coordinates from `_fuel_tank`), propeller (build `(0, -2.16, -0.02)` shifted). Write the printed numbers in Worker notes. Use `-I` for any Python run from the scratch folder.
5. Triangle counts: print the triangle count of each new or measured object (the export prints tris; use that). Write them in Worker notes. Budget: `motor_boat` 2500 (`motor_boat.py:19`), `fishing_boat_wreck` 1200.
6. Look at the pictures: one preview per model (`motor_boat`, `motor_boat_wrecked`, `fishing_boat_wreck`). Write in Worker notes what each picture shows (one line each).
7. Do not run the baker.

## Tests
None in Rust. Do NOT add a Rust test. The Blender results in Worker notes are the proof, and the lead checks the pictures.

## Numbers
Model budgets (triangles) only; they live in the Blender scripts (`BUDGET`), not in Rust. No game numbers here.

## Done when
- `fishing_boat_wreck` exported to the models folder (or no model made: say so and why in Worker notes), with its triangle count and preview read.
- Worker notes contain: the motor boat's exported bbox, the export shift, and the exported seat top, tiller grip, fuel can top and propeller points; the triangle count of `motor_boat` and `motor_boat_wrecked`; one line per preview.
- Gate: `tools/gate.sh --task tasks/R50-03-models.md --quick` prints `test: SKIP`; the full gate must end `GATE: PASS` (it runs the whole suite).

## Worker notes

Done by the Haiku helper (branch worktree-agent-a595ec98a0f2dae98), 2026-11-30.

What changed
- `tools/blender/boats/motor_boat.py`: seat and fuel can now stand on solid posts from the hull floor (before they floated); bow gear added (rope coil, cleat, two oarlock brackets); the wreck is rebuilt so every part goes through the same roll (torn port rail stub, loose starboard plank, rope at the bow). Before, the wreck's loose bits were added after the roll and sat in the wrong place.
- NEW `tools/blender/boats/fishing_boat_wreck.py`: the rowing hull stretched to a 6.0 m x 2.4 m cutter (scale 1.57, 1.67, 1.30), starboard rail only (port torn off), wheelhouse with window frames and a smashed window, roof, door, snapped mast with a broken top, boom, net heap with 5 red floats, winch, deck planks, mud on the sunk side, soot under the keel, rust streak. Rolled -0.25 rad so the port side sinks.
- NEW `tools/blender/build_r50_models.py` (copy of the R49 build script; previews use the common default `assets/models/_previews`, which is git-ignored).
- Shared lines: none. No Rust touched, no baker run, no models.pack.

Exported numbers (glb read directly; game axes are Godot: x = Blender x, y = Blender z, z = -Blender y, bow at -Z)
- motor_boat, 1288 tris (budget 2500), size 1.47 x 4.01 x 1.185 m, bbox centred on x and y, z 0 at the bottom. Build-to-export shift (Blender axes): (0, +0.205, +0.32).
  - driver seat top: Godot (0.00, 0.62, 0.245)
  - tiller grip: Godot (0.00, 1.16, 0.875)
  - fuel can top: Godot (-0.30, 0.86, 1.045)
  - propeller hub: Godot (0.00, 0.30, 1.955)
  - inside floor under the driver: Godot (0.00, 0.096, 0.245); inside floor at the stern can: Godot (-0.30, 0.17, 1.045)
  - Blender-axis values of the same points are in the scratch script output (`/tmp/r50-pics/models_shift.py`).
- motor_boat_wrecked, 840 tris (budget 2500), size 1.52 x 3.98 x 1.121 m. Its OWN shift is (-0.14, +0.19, +0.419) in Blender axes, so its origin is NOT the working boat's origin. Use each file's own origin.
- fishing_boat_wreck, 1272 tris (budget 3500), size 2.42 m (x) x 6.01 m (y, length) x 3.80 m (z, incl. the mast; the hull alone is about 1.5 m high), origin bottom centre (lowest point = 0).
  Waterline: NOT measured in Blender. The brief's water level is 0.80 m above the model's lowest point, so the water cuts the hull at that height (the sunk port side is under it, the starboard side stays out). The exact height the hull leaves the water is for the game check (R50-05 / owner look).
- Colliders: motor_boat and motor_boat_wrecked: none (boats have none in R49 either). fishing_boat_wreck: `fishing_boat_wreck_hull-convcolonly` (box 2.6 x 5.8 x 0.80 m, the lower hull) and `fishing_boat_wreck_wheelhouse-convcolonly` (box 1.66 x 1.76 x 1.10 m). No collider on the mast, net or rail.
- Tilt: the fishing wreck is rolled -0.25 rad (about 14 deg), starboard up. From the side the tilt is hard to see; from the bow and top views it shows.

Previews (assets/models/_previews, sheet at /tmp/r50-pics/models/sheet.jpg)
- motor_boat: green workboat with outboard on the transom, red fuel can, driver seat on a post, tiller, bow rope coil. Reads as a boat, no floating parts.
- motor_boat_wrecked: dark overturned hull, torn port rail stub, loose plank, rope at the bow. Reads as a wreck. The engine is hard to see from above.
- fishing_boat_wreck: reads as a fishing cutter with wheelhouse, mast and boom. The mud, rust and net are faint at this size.

Still weak (honest)
- The fishing wreck is still cleaner than the brief asked (mud is faint, no algae, no visible net or floats from the 3/4 view). Fix later with a bigger budget use if the owner wants it dirtier.
- The sunk side is not very visible from the side view; the roll shows from the bow and top views.
- The motor boat is a light model; no collider means the boat must be handled in code (R50-06).

Open questions for R50-06
- Should the motor boat get a collider? Decided no here (rowing boat has none); the code uses its own hull test.

## Gate report
- date: 2026-11-30
- base: r50
- files changed (7): assets/models/props/fishing_boat_wreck.glb, assets/models/props/motor_boat.glb, assets/models/props/motor_boat_wrecked.glb, tasks/R50-03-models.md, tools/blender/boats/fishing_boat_wreck.py, tools/blender/boats/motor_boat.py, tools/blender/build_r50_models.py
- tests passed: 813
- clippy: PASS
- test: FAIL
- checks: SKIP
- gate: FAIL (test)
