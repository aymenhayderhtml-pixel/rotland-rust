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
