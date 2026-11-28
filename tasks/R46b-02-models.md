# R46b-02: Blender models for the tunnels (tube, track, walkway, door room, wreck, signals) and the train car fix

Wave 1, runs at the same time as 03 and 04. Read first: `tasks/R46b-common.md` (whole). Style: `tasks/R46a-02-models.md`. Load the skill `blender-art` before you write any script (Blender runs only via `blender -b --python`).

Files: tools/blender/build_r46b_models.py, tools/blender/subway/tunnel_tube.py, tools/blender/subway/tunnel_props.py, tools/blender/subway/tunnel_room.py, tools/blender/subway/subway_train.py, tools/blender/palette.py (ONLY if one colour name is missing, see below), assets/models/props/subway_*.glb (new names below, and `subway_train_car.glb` re-exported), tasks/R46b-02-models.md

Owns:
- `tools/blender/build_r46b_models.py` (NEW): the one build script. Same shape as `build_r46a_models.py`: calls each module's `build_all()`, exports every name, re-imports each file, prints `R46B BUILD OK` (or `FAILED <name>` and exit 1).
- `tools/blender/subway/tunnel_tube.py`, `tunnel_props.py`, `tunnel_room.py` (NEW; split any file over ~300 lines). `tunnel_geom.py` is allowed for shared helpers (or reuse `subway_geom.py`, R46a).
- `tools/blender/subway/subway_train.py` (ONLY the interior colours, see the fix below).
- `assets/models/props/subway_*.glb` for the names below and `subway_train_car.glb` (re-exported with the fix).

Not owned: Rust, data, `assets/models.pack` (the lead bakes it; do NOT run `baker`), `tools/README_TOOLS.md`, colliders (03 owns every collision box; models are visual only, so do NOT add `-convcolonly` parts).

## Frames (write them into Worker notes; 03 and 05 use them)
- Tunnel pieces: origin at the floor centre of the piece START, +X along the tube, Y is the width axis (Blender Y = world Z after export, toward the walkway side = +Y), Z up. Bore 6.0 m wide (Y -3..+3), 3.2 m high (floor z 0 to 3.2), piece length 16.0 m (X 0..16). Mention the axis mapping you verified after export.
- Service room: origin floor centre of its FRONT wall (the wall with the door), +X along the tunnel, depth 4.0 m into the far side (-Y, the non-walkway side), 6.0 m long, 2.8 m high. Door opening 1.0 m x 2.2 m in the front wall, centred.
- Service door (`subway_service_door`): origin floor centre of the opening, 1.0 m wide x 2.2 m high, leaf in a steel frame, leaf closed, a dirty handle, a padlock.
- Wreck car (`subway_wreck_car`): 10.0 m long, 2.8 m wide, 2.8 m high piece of a metro car, origin at its centre bottom (z 0 = the lowest point before the tilt). It is modelled TILTED 12 deg about the long axis (leaning toward -Y, the far wall). Crushed end (one end folded), broken windows, roof peeled at one edge, a bent bogie, rubble under it.
- Crawl gap (`subway_crawl_gap`): a low opening in a rubble wall, 1.2 m wide x 1.0 m high, origin bottom centre, the opening through the model (not filled), rebar frame and debris.

## Models (names EXACT, each file is `assets/models/props/<name>.glb`)
- `subway_tunnel_segment`: 16 m tube piece. Concrete arch lining (curved, low-poly ring every 2 m), dark wall tile at the bottom, dirt streaks, a cable tray on the walkway side wall (2 runs of bundled cable), dead wall lamps every 4 m on brackets (no emission), cracks, one damp patch, a drain grate in the floor. Floor is NOT in this piece (the track segment has the bed).
- `subway_tunnel_track_segment`: 16 m piece of track: sleepers every 0.6 m, twin rails (rail head, web, foot, a rail joint every 16 m), gravel, two small puddles, litter.
- `subway_tunnel_walkway_segment`: 16 m raised walkway on the +Y side: 0.8 m wide, top at z 0.3 (the raise), a steel edge kerb, a yellow nosing strip on the track edge, worn treads, a little moss in the cracks.
- `subway_tunnel_puddle`: 2.0 x 1.4 m low puddle (shallow mesh, dark water with a fine rim of grime), origin centre floor.
- `subway_service_door`: see Frames.
- `subway_service_room`: the room set (6 x 4 x 2.8 m, see Frames). Inside: shelves with boxes and cans, two steel lockers (one open), a fuse box with a cover hanging, a camp cot with a blanket, a bucket, cables, a wall-mounted phone box (dead). Walls: bare concrete with tile skin on the lower 1.2 m. The front wall has the door opening (the door model sits there).
- `subway_wreck_car`: see Frames.
- `subway_crawl_gap`: see Frames.
- `subway_signal_light`: a signal post 3.0 m tall with a dead lamp head (three lenses, all dark, one cracked), a ladder cage on the post, origin bottom centre. No emission.
- `subway_rubble_side_pile`: a 3 x 2 m pile of broken concrete, rebar, a fallen ceiling slab corner, dust, origin bottom centre. Placed at the bore walls.
- `subway_tunnel_wall_lamp_dead`: a dead wall lamp on a bracket with a cracked cover (small, for the walls between the tube's lamps where the tube has none).

## The train car fix (`tools/blender/subway/subway_train.py`, `subway_train_car.glb`)
Problem (R46a leftover, seen in the lead's pictures): open doors read as solid blue, because the car walls are one colour inside and out (`car_blue` blocks at `subway_train.py:39`, `:41`, `:45`). Fix:
- Inside faces get their own colours: wall lining `car_interior` (a dirty cream-grey; if no such name exists in `tools/blender/palette.py`, use an existing light-grey name and say so, do NOT add a colour unless you must), floor `soot`, seats keep `wood_crate` (`:89`), handrails and grab poles `chrome` (`:92`), a dark strip along the roof edge.
- The outside stays `car_blue`. The door leaf (`subway_train_door_open`) keeps its colour.
- Check: from inside (a camera at the car centre) the walls are NOT blue; from outside the car is still blue. Look at both views in the preview.
- Keep the triangle budget: the car stays under 25k triangles.

## Style rules
- Low-poly stylized look, but dense and detailed close up: many small parts, rich clutter. Never plain boxes: bevels, bolts, dirt, cracks, scratches, a plant or moss where it fits. Underground stays dark: grey, dirty brown, rust, muted yellow. No neon, no emission.
- Budgets (`data/budgets.json`): props 15k triangles; the tube, track and walkway pieces 15k each (they are 16 m long, keep it under 15k); the wreck car 25k; the room 15k.
- Outward normals: run `tools/blender/check_normals.py` on the output.
- Use the existing palette (`tools/blender/palette.py`): `concrete_grey`, `limestone`, `limestone_dark`, `mortar`, `soot`, `concrete_stain`, `grime_green`, `metal`, `rust`, `rust_dark`, `car_blue`, `wood_crate`, `chrome`, `tire_black`, `glass_dark`.

## Script rules
- Each module has `build_all()` returning the names it made. `build_r46b_models.py` runs every module, exports every name, re-imports each file, prints the triangle count per model, and prints `R46B BUILD OK`.
- Run: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/build_r46b_models.py`.
- Preview: one PNG per model in `/tmp/r46b-preview/` (scratch), 3/4 view, plus the train car inside and outside. LOOK at each. Fix any plain box, floating part, z-fighting face or flat grey patch before exporting.

## Checks you do yourself
- Every name exists as `assets/models/props/<name>.glb` (13 new names + `subway_train_car.glb`).
- Under budget (the build prints triangle counts). Note each count in Worker notes.
- Previews of the tube piece, the room, the wreck, the door and the train car (inside and outside).
- The tube piece's end faces line up with the next piece (copy the origin rule; test by placing 2 pieces side by side in a scratch scene).
- No emission, no sound.

## Done when
`flock /tmp/rotland-blender.lock blender -b --python tools/blender/build_r46b_models.py` ends with `R46B BUILD OK`. Then `tools/gate.sh --task tasks/R46b-02-models.md` ends `GATE: PASS` (scope and unused checks; it does not bake). Fill `## Worker notes` with:
- The models made, their triangle counts, the preview paths.
- The axis mapping you verified (Blender Y -> world Z) and the piece frames above.
- Any name you could not make and why. Any palette name you had to add.
- Shared lines needed: none expected (no Rust).

## Worker notes

Branch: worktree-agent-a722319d839214927 (commit on this branch only). Preview folder: `/tmp/r46b-preview/` (one PNG per model, `_sheet.png` contact sheet, `_seam_test.png`, `subway_train_car_inside.png` = cutaway from +Y).

**Files:** `tools/blender/build_r46b_models.py` (new), `tools/blender/subway/tunnel_geom.py`, `tunnel_tube.py`, `tunnel_props.py`, `tunnel_room.py`, `tunnel_wreck.py` (all new), `tools/blender/subway/subway_train.py` (interior colours and cutaway preview only), `assets/models/props/` (11 new `.glb` + `subway_train_car.glb` re-exported; `subway_train_door_open.glb` rebuilt, same bytes). No Rust, no data, no palette change, no shared lines.

**Models and triangles (budget):** tube segment 2428 (15k), track segment 2280 (15k), walkway segment 856 (15k), puddle 380, service room 1760 (15k), service door 396, wreck car 1140 (25k), crawl gap 556, signal light 280, rubble side pile 712, dead wall lamp 168, train car 1904 (25k), train door 84. All exported with no emission.

**Frames as built (for 03 and 05):**
- Tube, track, walkway: origin at the floor centre of the piece START, X 0..16, Y -3..3 (+Y = walkway side), Z 0 = floor. The track bed (`subway_tunnel_track_segment`) covers the FULL bore width at Z -0.1..0, so its top is the floor. The walkway sits ON that bed, Y 2.2..3.0, top Z 0.3. Rib stations every 2 m, so both piece ends line up (checked: two pieces side by side join cleanly, `_seam_test.png`).
- **Axis mapping (verified in the .glb positions, not in Godot):** Blender +Y becomes glTF -Z, Blender Z becomes glTF Y (height). The walkway (Blender Y 2.14..3.0) exports at glTF Z -3.0..-2.14. So the task text "Blender Y = world Z" is right only as "Blender +Y = Godot -Z". 03 must use Godot -Z for the walkway side.
- Service room: origin = floor centre of the FRONT wall. Front wall at Y 0..0.3 (tunnel side, +Y), room runs to Y -4.0, X -3..3, floor top at Z 0.03 (a 3 cm sill so it never z-fights with the bore floor), ceiling top Z 3.0. The opening X -0.5..0.5, Z 0..2.2. Exterior rubble, a roof vent, a conduit and a dead lamp stick out past the footprint (up to X -3.75..3.43, Y -4.8..+0.5), so keep clearance in the layout.
- Service door: origin = floor centre of the opening (same point as the room origin), leaf closed at Y -0.03.
- Wreck car: origin = centre bottom BEFORE the tilt. Tilt is +12 deg about X (top leans to -Y, the far wall). Because of it the lowest corner is at Z -0.29 (below the origin), so the car sinks slightly into the floor on the far side. Nothing was shifted after the tilt. The rubble is not tilted.
- Crawl gap: origin bottom centre, opening X -0.6..0.6, Z 0..1.0 (through the model, not filled), wall 3.0 wide, 2.0 high, 1.0 thick.
- Signal light and dead wall lamp: origin = the post foot / wall contact, the head or lamp sticks out +Y.

**Train car fix (done):** inside faces of the walls, the end walls and the doorway lintel are a lining in `mortar` (1 cm, just inside the blue walls, cut at the doorway). A soot strip runs under the roof edge. The outside stays `car_blue`. Checked in the cutaway preview: the inside reads cream-grey and seats show, the outside is blue. No new palette colour was needed (I did not use `car_interior`; `mortar` is the existing light grey).

**Checks:** the build prints `R46B BUILD OK` (ran twice; second run after the room and lamp detail). `tools/blender/check_normals.py` on all 13: no inverted normals. Tube (48 open edges, 72 non-manifold) and room (15), crawl gap (2), door (2), train car (7) have edges where separate panels or ribs meet. These are visual shells, not closed solids; fine for render, noted only.

**Gate:** `tools/gate.sh --task tasks/R46b-02-models.md --quick` = QUICK PASS. Full gate: clippy PASS, tests PASS (1692), **checks FAIL: scope**. Cause: the `Files:` line in this task file lists `assets/models/props/subway_*.glb (new names below, and `subway_train_car.glb` re-exported)`. The gate splits on commas and does not expand globs with extra text, so the 14 `.glb` files show as outside scope. The gate reads `Files:` from the merge-base copy, so this branch cannot fix it. **Lead:** on main, change the line to plain comma-separated patterns with no extra text, e.g. `assets/models/props/subway_tunnel_*.glb, assets/models/props/subway_service_*.glb, assets/models/props/subway_wreck_car.glb, assets/models/props/subway_crawl_gap.glb, assets/models/props/subway_signal_light.glb, assets/models/props/subway_rubble_side_pile.glb, assets/models/props/subway_train_car.glb, assets/models/props/subway_train_door_open.glb` (`fnmatch` handles `*` in the path). Then re-run the gate on the branch.

**Differences from the brief:** the brief says "13 new names"; the list has 11 new names (plus the train car and door, both re-exported). The brief's list is what was built. `tunnel_wreck.py` is an extra file (split for size). The build writes previews to `/tmp/r46b-preview` (not `assets/models/_previews`).

**Open questions for the lead / owner:** none for the game feel. Layout (03) must put the walkway on Godot -Z for `walkway_side_z`, and keep clearance around the room exterior (see above). Models have no colliders (03 owns them).

## Gate report
- date: 2026-11-28
- base: main
- files changed (19): assets/models/props/subway_crawl_gap.glb, assets/models/props/subway_rubble_side_pile.glb, assets/models/props/subway_service_door.glb, assets/models/props/subway_service_room.glb, assets/models/props/subway_signal_light.glb, assets/models/props/subway_train_car.glb, assets/models/props/subway_tunnel_puddle.glb, assets/models/props/subway_tunnel_segment.glb, assets/models/props/subway_tunnel_track_segment.glb, assets/models/props/subway_tunnel_walkway_segment.glb, assets/models/props/subway_tunnel_wall_lamp_dead.glb, assets/models/props/subway_wreck_car.glb, tools/blender/build_r46b_models.py, tools/blender/subway/subway_train.py, tools/blender/subway/tunnel_geom.py, tools/blender/subway/tunnel_props.py, tools/blender/subway/tunnel_room.py, tools/blender/subway/tunnel_tube.py, tools/blender/subway/tunnel_wreck.py
- tests passed: 1692
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
