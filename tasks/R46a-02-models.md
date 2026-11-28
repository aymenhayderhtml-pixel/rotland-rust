# R46a-02: Blender models for the subway (kiosk, ticket hall, platform, train)

Wave 1, runs at the same time as 01, 03, 04. Read first: `tasks/R46a-common.md` (whole). Style: `tasks/R45-01-park-stadium-models.md` and `tasks/R44-02-safehouse-models.md`. Load the skill `blender-art` before you write any script (Blender runs only via `blender -b --python`).

Files: tools/blender/build_r46a_models.py, tools/blender/subway/*.py, assets/models/props/subway_*.glb, assets/models/props/subway_*_palette.png, tasks/R46a-02-models.md

Owns:
- `tools/blender/build_r46a_models.py` (NEW): the one build script. It calls the modules below, checks each model (budget, re-import), and prints `R46A BUILD OK` at the end (print `FAILED <name>` lines and exit 1 on any failure).
- `tools/blender/subway/subway_kiosk.py`, `subway_hall.py`, `subway_platform.py`, `subway_train.py`, `subway_props.py` (NEW; split any file that passes ~300 lines).
- `assets/models/props/subway_*.glb` and a `_palette.png` only if the look needs one (reuse an existing palette sheet if one fits; see `tools/blender/palette.py`).

Not owned: Rust, data, `assets/models.pack` (the lead bakes it; do NOT run `baker`), `tools/README_TOOLS.md` (task 06), colliders in Rust (colliders are pure boxes from 03, see common decision 6). Visual models only; a few small collider parts are allowed through `add_collider` for the turnstile and the ticket booth.

## Models (names EXACT; each file is `assets/models/props/<name>.glb`)
Entrance and hall:
- `subway_kiosk_entrance`: stair kiosk, about 4 x 8 m, 3.2 m high. Open top; the top of the stairs is visible; steel railings on both sides of the stair opening; a roof canopy (corrugated, sagging, dirty) on posts; a station sign on the canopy front. Vines, grime, a tarp, cracked tiles. Stairs go down INSIDE the kiosk (the stair visual is `subway_stair_flight`).
- `subway_stair_flight`: one flight, 10 visual steps with nosing, 2 steel handrails, a worn yellow nosing strip. Length about 4.5 m, rise about 4 m (the rise is data in 03; this model is the visual of one flight, origin at the top step). Copy `tools/blender/towers/stairs.py` for the steps.
- `subway_station_sign`: the sign board (white/blue box, letters are a texture-free stripe set), dead (no emission), a bent corner, one dark light tube. Name of the station is NOT in the model (text comes from the map labels only).
- `subway_turnstile`: a waist-high steel turnstile with 3 arms, one arm broken/bent, a card reader off.
- `subway_ticket_booth`: glass booth with a counter, a shutter half down, a cash tray open, papers.
- `subway_bench_row`: 3-seat bench row bolted to a rail, one seat broken. (Use `bench_wood` for the single bench where a single one is wanted.)
- `subway_poster_board`: two framed posters on a board, half torn, one pasted over, faded colours.
- `subway_ceiling_tile_collapsed`: a ceiling tile panel 1.2 x 0.6 m, half fallen, with a dangling cable and a hole edge. Used many times in the hall.
- `subway_pillar`: round or square concrete pillar with a tile skin, cracked, stained.
- `subway_wall_tile_panel`: 2 x 2.4 m wall panel of white tiles with grime and one missing row (used for hall walls).
- `subway_hall_light_dead`: dead strip light fixture on a chain, cracked tube.
- `subway_litter_pile`: a small pile of cups, bags, paper, a shoe. Dirty, many small parts.
Platform and train:
- `subway_platform_slab`: a 4 x 2 m platform slab section, tiles, yellow edge strip at one long side, a drain grate, a worn crack.
- `subway_platform_edge_post`: a black-and-yellow safety post (short).
- `subway_track_bed`: a section of rails on sleepers, gravel, some litter. No collider.
- `subway_train_car`: ONE car, 17 m long, 3.2 m high, 2.8 m wide, metro style, blue/grey paint, rusty skirt, broken windows (dark glass with cracks), a front cab window, a side door that is OPEN (door leaf folded back, handrails), grab poles inside visible through the doors, 4 seats per row inside (simple). Origin at the car centre, the doorway axis is local +X. Interior lighting: dead.
- `subway_train_door_open`: a standalone open train door leaf (for the car's second door if the car model does not hold it).
- `subway_rubble_plug`: a tunnel mouth plug: a pile of broken concrete, rebar, fallen ceiling slab, the arch of the tunnel mouth around it. About 3 m wide, 3 m high. The tunnel behind is hidden (no tunnel geometry).
- `subway_grating_fallen`: a fallen steel grating section (1 x 2 m) with bent edges.

Scale: metres, Blender units = metres, the same as the other props.

## Style rules
- Low-poly stylized look, but dense and detailed close up: many small parts, rich clutter. Never plain boxes: every model has bevels, bolts, dirt, cracks, scratches, one or two plants or moss where it fits. Underground stays dark: use the existing palette family (grey, dirty brown, rust, muted yellow); no bright neon.
- Budgets: props 15k triangles each (see `data/budgets.json`); the train car 25k (vehicle cap). Check with `tools/blender/check_normals.py` and the budget report of `common.py`.
- Each `.glb` uses one visual mesh (merged) plus separate collider objects only where the model says so (`common.py` `add_collider`).
- Normals: outward; run `tools/blender/check_normals.py` on the output.

## Script rules
- Each module has `build_all()` returning the list of names it made. `build_r46a_models.py` runs every module, exports every name, re-imports each file to check it, and prints `R46A BUILD OK`.
- Run: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/build_r46a_models.py`.
- Make a preview PNG per model in `/tmp/r46a-preview/` (scratch) and LOOK at each one. Fix any plain box, floating part, z-fighting face or flat grey patch before exporting.

## Checks you do yourself
- Every name in the list exists as `assets/models/props/<name>.glb`.
- Each file stays under budget; the build prints the triangle count per model.
- Previews: every model looked at (kiosk, hall pieces, train car, rubble plug). Note the triangle count in Worker notes.
- No sound, no lights that emit (dead).

## Done when
`flock /tmp/rotland-blender.lock blender -b --python tools/blender/build_r46a_models.py` ends with `R46A BUILD OK`. Then `tools/gate.sh --task tasks/R46a-02-models.md` ends `GATE: PASS` (the gate checks scope and unused files; it does not bake). Fill `## Worker notes` with:
- The list of models made, their triangle counts, and the preview paths.
- Any name you could not make and why.
- The collider parts you added (names), so 03 knows which parts are not visual-only.
- Shared lines needed: none expected (no Rust).

## Worker notes
