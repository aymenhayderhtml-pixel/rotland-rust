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

## Gate report
