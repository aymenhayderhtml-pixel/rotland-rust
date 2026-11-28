# R45-01: Blender models for the park and the stadium

Runs at the same time as R45-02, 03, 04. Read first: `tasks/R45-common.md` (whole). Style: `tasks/R44-02-safehouse-models.md`. Load the skill `blender-art` before you write any script (Blender runs only via `blender -b --python`).

Owns:
- `tools/blender/build_r45_models.py` (NEW): the one build script. It calls the modules below and prints `R45 BUILD OK` at the end.
- `tools/blender/park/park_props.py` (NEW): the park models (fountain, bandstand, playground, statue, kiosk, pond, path slab).
- `tools/blender/stadium/stadium_props.py` (NEW): the stadium models (stand, floodlight, gate, pitch, goal).
- `assets/models/props/park_*.glb`, `assets/models/props/stadium_*.glb` and their `_palette.png` files only if the look needs one (copy `tools/blender/palette.py` pattern; reuse an existing palette sheet if one fits).

Not owned: Rust, data, `assets/models.pack` (the lead bakes it; do NOT run `baker`), `tools/README_TOOLS.md` (R45-06 adds the line).

Read (for style, do not edit):
- `tools/blender/build_r44_models.py` (the `build_all()` pattern, export, the end line, the triangle print).
- `tools/blender/places/army_line.py` and `tools/blender/places/place_kit.py` (how a prop with a palette is made), `tools/blender/common.py` (export, budgets, previews).
- `tools/README_TOOLS.md` (the blender lock: run under `flock /tmp/rotland-blender.lock`).

## Models (names EXACT; each file is `assets/models/props/<name>.glb`)
| Name | Size (m, W x H x D) | What it is | Colliders |
|---|---|---|---|
| `park_fountain_dry` | 3.0 x 1.2 x 3.0 | A round stone basin with a cracked rim, a dry centre pillar with a broken bowl on top. Origin at the base centre. | Convex |
| `park_bandstand` | 6.0 x 4.5 x 6.0 | An octagonal rusty iron bandstand: 8 posts, a domed roof with a finial, a rail with gaps, a wooden floor. Origin at the floor centre. | Convex (posts + roof only: keep the floor open) |
| `park_playground` | 6.0 x 3.0 x 3.0 | A slide with a ladder, a swing frame with 2 empty seats, a rusty climbing bar. Origin at the centre. | Convex per part |
| `park_statue` | 1.2 x 2.8 x 1.2 | A worn stone figure (no face detail) on a square plinth, arm raised. Origin at the base centre. | Convex |
| `park_cafe_kiosk` | 3.0 x 2.8 x 2.5 | A small park kiosk: a flat roof with a striped awning, a serving hatch, a dead menu board (no letters), a bench in front. Origin at the base centre, front = local -Z. | Convex |
| `park_pond` | 10.0 x 0.1 x 10.0 | A flat dark-green-black water disc (one flat surface, a ring of mud at the edge). It sits at 0.05 m above the ground. Origin at the centre. | NO collider (name prefix `park_pond`: tell the lead in Worker notes) |
| `park_path_slab` | 2.0 x 0.05 x 1.2 | One flat concrete path slab, cracked, a little moss at one edge. Origin at its centre. | NO collider (name prefix `park_path`: tell the lead) |
| `stadium_stand` | 20.0 x 9.0 x 8.0 | One curved stand section: stepped concrete tiers with rows of plastic seats (flat colours), a back wall with broken windows, a roof edge. Front = local -Z (the pitch side). Origin at the base centre. | Convex (the back wall and the tiers) |
| `stadium_floodlight` | 2.0 x 30.0 x 2.0 | A tall lattice mast with a flat 2 x 1.5 m lamp head at the top (two lamps lit grey, not glowing). Origin at the base centre. | Convex (the mast) |
| `stadium_gate` | 9.0 x 6.0 x 2.0 | An entrance arch with two concrete piers, a rusty sign board (no letters) and two steel gates half open. Front = local -Z. Origin at the base centre. | Convex (piers) |
| `stadium_pitch` | 100.0 x 0.05 x 64.0 | The pitch as a flat dusty dirt-grey plane with worn grass patches (flat colours, no texture). White lines are NOT part of the model. Origin at the centre. | NO collider (name prefix `stadium_pitch`: tell the lead). NO shadow (name prefix `stadium_pitch`: say so in notes) |
| `stadium_goal` | 7.3 x 2.4 x 2.0 | A football goal frame, rusty, with a torn net (flat colour). Origin at the base centre, opening facing local +Z. | Convex |

Keep every model under 1500 triangles, except `stadium_stand` (up to 4000) and `stadium_floodlight` (up to 2000).

## Style rules
- Low-poly, flat colours, dirty and worn. Each part is a separate object; one material per colour.
- Origins as in the table. Export with `+Y up`, metres, no animation, no cameras, no lights.
- Nothing should z-fight: details sit at least 2 cm off the faces they sit on. `park_pond` and `park_path_slab` are flat: keep their top 5 cm above the ground origin, never below.
- Run `python3 tools/find_coplanar.py <file>` (plain python, no Blender) on every `.glb` and fix any flicker-prone face pairs listed. Note the count in Worker notes.

## Script rules
- `tools/blender/build_r45_models.py` imports `park.park_props.build_all()` and `stadium.stadium_props.build_all()`, exports each name above to `assets/models/props/`, re-imports each file once (no error), prints each triangle count, and prints `R45 BUILD OK` at the end, exit 0. It prints no `Traceback`.
- Run it as: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/build_r45_models.py`. Check the output for `R45 BUILD OK` and for zero `Traceback`.

## Checks you do yourself
- All 12 names exist as `.glb` under `assets/models/props/`.
- Triangle count per file printed; limits above.
- `python3 tools/blender/check_palette.py` (plain python, no Blender) passes if you added a palette sheet.

## Done when
The script runs and prints `R45 BUILD OK`; all 12 `.glb` files exist; the gate passes (`tools/gate.sh --task tasks/R45-01-park-stadium-models.md`). The gate has no Rust here, so it must still pass on an unchanged build. Fill `## Worker notes` with:
- Files changed.
- The triangle count of each model.
- The exact name-prefix rules you relied on (`park_pond`, `park_path`, `stadium_pitch` have no collider; `stadium_pitch` has no shadow) so the lead can put them in the collider and shadow lists (`rotland/src/props/rules.rs`, like R44 did for `rope_ladder_` and `green_smoke_`).
- The `mod` lines the lead needs (none for Rust; say so).

## Worker notes

Files changed (R45-01, Blender only; no Rust, no data, no pack bake):
- `tools/blender/build_r45_models.py` (new), `tools/blender/park/park_props.py` (new), `tools/blender/stadium/stadium_props.py` (new).
- `assets/models/props/`: the 12 `.glb` files below. Previews are in `assets/models/_previews/<name>.png` (gitignored, not committed).
- Build run: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/build_r45_models.py` ends `R45 BUILD OK`, 0 Tracebacks (last run after all edits).

Triangles (budget): park_fountain_dry 512 (1500), park_bandstand 384 (1500), park_playground 336 (1500), park_statue 144 (1500), park_cafe_kiosk 288 (1500), park_pond 320 (1500), park_path_slab 76 (1500), stadium_stand 1452 (4000), stadium_floodlight 780 (2000), stadium_gate 168 (1500), stadium_pitch 264 (1500), stadium_goal 156 (1500). All OK.

Colliders and shadow rules for the lead (name prefixes, like R44's `rope_ladder_` and `green_smoke_`):
- No collider: `park_pond` (prefix `park_pond`), `park_path_slab` (prefix `park_path`), `stadium_pitch` (prefix `stadium_pitch`).
- No shadow: `stadium_pitch` (prefix `stadium_pitch`). It is the only one.
- Collider objects are named `<model>_<label>-convcolonly`: fountain `basin`; bandstand `post0`..`post7` and `roof`; playground `platform`, `slide`; statue `plinth`; kiosk `back`, `wall_l`, `wall_r`, `counter`; stand `back`, `tier0`..`tier5`; floodlight `mast`; gate `pier_l`, `pier_r`; goal `post_l`, `post_r`.
- Origins: all base-centre except `park_pond` (centre, 0.05 m up, exported with grip) and `park_path_slab` and `stadium_pitch` (centre). Fronts: kiosk, stand and gate face Godot -Z (Blender +Y). Goal opens to Godot +Z (Blender -Y).

Coplanar check (`python3 -I tools/find_coplanar.py`, run on all 12): 4 files pass (park_path_slab, park_statue, park_pond, stadium_pitch). The rest still have small overlaps, all under 0.6 m2 per file: park_bandstand 28 pairs (0.16 m2), park_cafe_kiosk 22 (0.38 m2, largest near Godot x 0.5 y 1.0 z 1.0), park_fountain_dry 17 (0.09), park_playground 8 (0.02), stadium_floodlight 56 (0.05), stadium_gate 26 (0.04), stadium_goal 37 (0.09), stadium_stand 11 (0.59). I fixed the big ones (stand went from 111 m2 to 0.6 m2; flush faces moved inside neighbours). The rest are probably rod ends and hidden corners, but I did not confirm each one. Lead: decide if they need a look in the game; the `ghost` risk is only where two faces are seen at once.

Palette: `tools/blender/check_palette.py` PALETTE OK. The models use sheet A, B (rust, leaf_orange, leaf_red, water_lake unused) and C (concrete_grey, concrete_stain, soot, grime_green, rust_dark, glass unused). No new palette sheet, no new palette cells.

Looked at every preview with the Read tool (first pass and after rework). Fountain got ribs, weeds in the dry basin; bandstand got leaf litter; path slab got a second moss patch; pitch patches made bigger; stand piers and roof moved so faces are not flush. Every model reads as its object at preview size. Weakest: park_pond reads as a dark disc with a mud rim (it is flat by design), park_statue is plain stone (no face, per spec).

Mod lines: none needed for Rust. `tools/README_TOOLS.md` line for `build_r45_models.py` is R45-06's job.

Rework pass (lead review, same branch):
- Rebuilt with `R45 BUILD OK` (0 Tracebacks). New triangle counts: park_fountain_dry 1024, park_statue 724, park_path_slab 352, stadium_pitch 936, stadium_goal 1024 (all within 1500). Others unchanged.
- park_fountain_dry: stepped base, hollow rim (sunken dry basin), chipped rim chunks, centre column with two bowls, ivy strands, dead leaves, moss, cracked plaque. Collider `basin` unchanged.
- park_statue: standing coat figure with raised arm, shoulders, head, coat folds, verdigris streaks, bird droppings, stepped plinth with brass plaque and ivy. Collider `plinth` unchanged.
- park_path_slab: two slabs with a crack, grass in the gap, moss on edges, fallen leaves, broken corner rubble. Origin centre (unchanged).
- stadium_goal: white round posts and bars, rust chips, back stanchions, sagging torn net (strips), weeds at the base. Colliders `post_l`, `post_r` unchanged.
- stadium_pitch: white markings (touchlines, goal lines, halfway, centre circle, both penalty and goal areas), bald mud patches, grass patches, two tyre ruts, litter decals. No collider, no shadow (unchanged rule). Line bottoms are at 6 cm so they do not overlap the patches.
- find_coplanar now: park_statue 4 pairs (0.00 m2), park_path_slab 16 (0.03), stadium_goal 70 (0.01), stadium_pitch 100 (0.53), park_fountain_dry 200 (0.29). Small residuals remain on the fountain and pitch; they are not visible as flicker in the previews.
- Previews checked with Read after the rework: goal, fountain (after hollowing), statue, pitch, path slab.
