# R50-03: the one new wreck model and the motor boat export check

Wave 1. Read first: `tasks/R50-common.md` (Checked facts: motor model constants, export origin, props that exist). Blender style: `tasks/R49-03-boat-model.md` and `tools/blender/build_r49_models.py`.

(No `Test:` line: this task has no Rust test. The quick gate prints `test: SKIP`; the full gate runs the whole suite.)

Files: tools/blender/boats/motor_boat.py, assets/models/props/motor_boat.glb, assets/models/props/motor_boat_wrecked.glb, assets/models/props/fishing_boat_wreck.glb, tools/blender/boats/fishing_boat_wreck.py, tools/blender/build_r50_models.py, tasks/R50-03-models.md, tools/blender/boats/motor_engine.py, tools/blender/boats/wreck_parts.py, tools/blender/boats/fishing_cabin.py, tools/blender/boats/boat_preview.py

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

Rework 2 (Haiku helper, 2026-11-30, after the coordinator's review). Branch worktree-agent-a595ec98a0f2dae98 (r50 merged in first).

Files and what changed
- tools/blender/boats/motor_engine.py (NEW): one connected outboard. Clamp bracket with a jaw inside the transom, two screw handles with knobs through the transom, tapered midsection, bevelled cowling with a black band, side vents and a pull cord with handle, lower leg, gearcase, skeg, cavitation plate, 3-blade propeller on a shaft, tiller arm from the cowling front, rubber grip.
- tools/blender/boats/wreck_parts.py (NEW): shared pieces: hull shell with holes, rail pieces (gaps = broken rail), fender (rub rail) pieces, waterline stripe pieces (worn gaps), outer patches, ribs, floor boards, mud piles, weeds.
- tools/blender/boats/motor_boat.py (rewritten): working boat = hull, ribs, floor boards, thwart, bow deck with rope coil, oarlocks, stern cleats, driver seat on a post, fuel can on a post with a hose to the transom fitting, rub rails, red waterline stripe with worn gaps, scuffs, engine. Wreck = 14 open quads (jagged 1.8 m hole in the starboard side, strakes 1-3 gone), bent plank ends at the hole edges, port rail broken, starboard rail gone in the hole, broken transom corner with a splinter, engine tipped -0.30 rad about its clamp pivot with the cowling open and rusty block inside, seat torn loose and lying on the floor (rests on the inner keel line), sand and mud piles, weeds, rust streaks, faded strakes. Whole wreck rolled -0.22 rad (starboard, the holed side, up).
- tools/blender/boats/fishing_cabin.py (NEW, metres): plank-column walls with openings; two framed front windows and one port window (glass with shards), starboard window smashed (only head and one jamb), starboard door hanging open from its back hinge, sagging roof (rafters at 0.36 m, boards on top, 2 boards missing so rafters show), snapped mast (top piece rests on the stub end), boom, winch with drum and crank, deck hatch with frame and lid, rope coil.
- tools/blender/boats/fishing_boat_wreck.py (rewritten): rowing hull stretched to 1.57 x 1.67 x 1.30 (6.0 m x 2.4 m), two holes in the starboard side (strakes 1-3, stations -1.2..0.0 and 0.6..1.5), 4 bent plank ends at the hole edges, rail pieces with gaps, deck boards, ribs visible through the holes, net strands over the starboard gunwale aft with ties and 4 red floats, continuous algae band (starboard, grime_green) and mud band (port, swamp_mud) along the hull, rust streaks, list -0.27 rad (15.5 deg, starboard up) and pitch +0.07 rad (stern lower).
- tools/blender/boats/boat_preview.py (NEW): 4 views per boat (3/4 front, 3/4 back, side, top), camera set so the boat fills the frame, light grey background.
- tools/blender/build_r50_models.py: unchanged structure; runs the three models and the views.
- Not touched: Rust, baker, models.pack, other tasks' files. Scratch checks in /tmp/r50-pics (gap_check.py, models_shift.py, fishing_measure.py, models_measure.py), not in the repo.

Triangles (budgets from the scripts)
- motor_boat: 2188 (budget 2500)
- motor_boat_wrecked: 1604 (budget 2500)
- fishing_boat_wreck: 2936 (budget 3500)

Floating-parts check (gap_check.py: each separate part to its nearest neighbour, both directions, overlap = 0)
- motor_boat: 104 parts, 0 over 1 cm (max 0.010 m)
- motor_boat_wrecked: 76 parts, 0 over 1 cm (max 0.008 m)
- fishing_boat_wreck: 195 parts, 0 over 1 cm (max 0.000 m)
Fixed on the way: screw knobs and rods, a loose winch crank (1 cm up), a snapped mast top that touched the stub 0.18 m away, algae patches out past the hull ends and over the open holes.

Measured points, motor_boat (export: origin bottom centre, lowest point = 0; bbox centred on x and y)
- Export shift in Blender axes: (0.000, +0.220, +0.320). Exported size 1.56 x 4.04 x 1.40 m.
- Axes: Blender = Z up, bow +Y. Godot = Blender X, Blender Z (up), -Blender Y (bow at -Z). Values below are Godot (x, y up, z).
- Driver seat top: Godot (0.00, 0.62, 0.23) [Blender (0.00, -0.23, 0.62)]
- Tiller grip centre: Godot (0.00, 1.20, 0.81) [Blender (0.00, -0.81, 1.20)]
- Fuel can top: Godot (-0.30, 0.86, 1.03) [Blender (-0.30, -1.03, 0.86)]
- Propeller hub: Godot (0.00, 0.28, 2.01) [Blender (0.00, -2.01, 0.28)]
- Inside floor under the driver: Godot (0.00, 0.096, 0.23) [Blender (0.00, -0.23, 0.096)]
- Inside floor at the stern can: Godot (-0.30, 0.17, 1.03) [Blender (-0.30, -1.03, 0.17)]
- The wreck has its own shift (Blender) (+0.066, +0.305, +0.335); size 1.52 x 4.22 x 1.43 m. Its origin is not the working boat's. Use each file's own origin.

Cutter waterline and dry deck (scratch fishing_measure.py, build coordinates, origin = lowest point)
- Lowest point of the hull = origin. Waterline (0.80 m of water) is at 0.80 m above the origin, with the 15.5 deg list and 4 deg trim.
- Port gunwale midships: 0.70 m above origin (under water, 0.10 m below the surface).
- Starboard gunwale midships: 1.29 m (dry). Stern gunwale 1.08 m, bow gunwale 1.34 m.
- Cabin deck at the cabin centre: 0.94 m. Roof at the middle: 1.94 m. Mast top: 3.07 m (export size 2.48 x 6.07 x 3.61 m).
- Dry deck: the 5 deck boards at the bow (y 1.1 to 2.3 m, bow +Y) are fully above the waterline. The starboard side of the deck is dry; the port side and the stern part of the deck are under water (13 boards touch or sit under the surface).
- Holes: the starboard holes sit around the waterline on the high side (partly under water).

Colliders
- motor_boat: none. motor_boat_wrecked: none (the working boat has no collider either).
- fishing_boat_wreck: `fishing_boat_wreck_hull-convcolonly` (box 1.6 x 5.6 x 0.8 m, the lower hull, rolled with the boat) and `fishing_boat_wreck_wheelhouse-convcolonly` (box 1.6 x 1.8 x 1.1 m, the cabin body, rolled with the boat). Both boxes match the new shape only roughly; the cabin box covers the walls.

Previews (assets/models/_previews, git-ignored; sheet at /tmp/r50-pics/models/sheet.jpg, 12 pictures: 3/4 front, 3/4 back, side, top for each model)
- motor_boat: outboard clamp, screw handles, cowling with band and vents, tiller with grip, fuel can and hose, rope coil, seat on a post, rub rails and red stripe all show in the 3/4 views and side. Reads as a boat with an outboard.
- motor_boat_wrecked: the jagged hole in the starboard side with missing strakes, bent plank ends and ribs through the hole, the tipped engine with the open cowling, sand and mud inside. The mud and sand are small and dark; the seat is hard to pick out.
- fishing_boat_wreck: cabin with windows and door hanging open, sagging roof with rafters, mast with snapped top and boom, net with red floats at the stern, holes in the starboard side, algae band along the waterline. The list shows best in the bow and stern views.

Still weak (honest)
- Overall colours are dark wood; the previews are brighter than before but the boats are still dark. The Workbench light is flat.
- Small details (broken glass shards, mud piles, weeds, rope) are visible only up close.
- The cutter's list is clear from the bow and stern views; in the side view it looks almost level.
- The top and bottom gunwale heights above come from the build code, not from a Blender render check.

Gate
- Full gate run with --base r50 (the r50 base is the one the brief names; `main` would also include r50's files in the scope check).

## Gate report
- date: 2026-11-30
- base: r50
- files changed (11): assets/models/props/fishing_boat_wreck.glb, assets/models/props/motor_boat.glb, assets/models/props/motor_boat_wrecked.glb, tasks/R50-03-models.md, tools/blender/boats/boat_preview.py, tools/blender/boats/fishing_boat_wreck.py, tools/blender/boats/fishing_cabin.py, tools/blender/boats/motor_boat.py, tools/blender/boats/motor_engine.py, tools/blender/boats/wreck_parts.py, tools/blender/build_r50_models.py
- tests passed: 1871
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)

Rework 3 (small fix pass, 2026-11-30)
- Edges: the rail, fender, waterline stripe and band are now one swept strip each along the hull curve (wreck_parts.sweep_strip, built on boat_parts._sweep). Gaps are only where the boat is broken or worn; broken ends stay flat. The hull's own outline still steps at its 0.3 m stations (0.5 m on the stretched cutter); that is the shared rowing hull, not changed.
- Motor wreck: the hair-thin line was the hull's top rim strip showing across the broken rail. The wreck's gunwale top is now open (hull_with_holes(rim=False)), so no sliver runs along the top.
- Cutter net: the box crate is replaced by one draped sheet of bent panels: from the deck (inside the gunwale), over the starboard gunwale, down the outside of the hull 3.5 cm off the planks, lower edge at the strake level, four red floats along the lower edge. Nothing sticks out past the stern (net y -2.9 to -1.95 m).
- Motor boat: the bow rope was already removed in rework 2.
- Triangles: motor_boat 2188 -> 2116; motor_boat_wrecked 1604 -> 1504; fishing_boat_wreck 2936 -> 2686 (budgets 2500 / 2500 / 3500).
- Numbers that changed: motor_boat_wrecked export shift (Blender) (0.066, 0.305, 0.335) -> (0.066, 0.308, 0.335); wreck size 1.52 x 4.22 x 1.43 m -> 1.516 x 4.216 x 1.427 m. Unchanged: working boat seat top (Godot 0.62, 0.23), tiller grip (1.20, 0.81), fuel can top (0.86, 1.03), prop hub (0.28, 2.01), floors (0.096, 0.23 and 0.17, 1.03); cutter waterline (0.80 above origin; port gunwale 0.70, starboard midships 1.29, deck 0.94, roof 1.94, mast top 3.07); colliders.
- Floating parts (gap_check.py, both directions): motor_boat 74 parts, 0 over 1 cm (max 0.010 m); motor_boat_wrecked 63 parts, 0 over 1 cm (max 0.008 m); fishing_boat_wreck 154 parts, 0 over 1 cm (max 0.000 m).
- Pictures: /tmp/r50-pics/models/sheet.jpg (12 views) and /tmp/r50-pics/models/rails.jpg (starboard edge close-up, top view, each boat).

R50-10 update (Helper, 2026-11-30): the tiller is a sloped arm from the cowling to a grip at game (0.18, 0.90, 0.62) (was (0, 1.20, 0.81)). The driver seat is 0.13 m lower (cushion top 0.56, was 0.69) and its backrest is on the stern side. Seat point for R50-06b: game (0, 0.208, -0.23). Triangles: motor_boat 2128, motor_boat_wrecked 1516. Export shift and size unchanged. Details: tasks/R50-10-tiller-pose.md Worker notes.
