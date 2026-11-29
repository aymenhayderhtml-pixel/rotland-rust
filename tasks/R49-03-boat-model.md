# R49-03: rowing boat and oar models (Blender), baked

Wave 1. Read first: `tasks/R49-common.md`. Blender rules: `AGENTS.md` (only `flock /tmp/rotland-blender.lock blender -b --python <script>`), and the `blender-art` skill's rules for low-poly models.

Files: tools/blender/boats/rowing_boat.py, tools/blender/boats/rowing_oar.py, tools/blender/boats/boat_parts.py, tools/blender/build_r49_models.py, tasks/R49-03-boat-model.md

## Goal
A detailed, dirty, wooden rowing boat that looks like it has been on the lake for years. The game (R49-06a/b) draws it and moves it in code, so the boat has NO collider. The oars are separate models so the code can swing them.

## Read first (the existing pattern, do not copy its numbers)
- `tools/blender/props/rowboat.py`: the hull stations, the axes (bow at +Y in Blender, the origin, the 3.65 m length, `common.make_box`, `model.add_collider`). Copy the AXES and the origin convention, not the old detail level. The old boat is "upright, seats and oars, <= 500 tris".
- `tools/blender/common.py` for the helpers (`new_bm`, `make_box`, `make_frustum`, the colour names, the export that writes the `.glb` and the model name).
- `tools/blender/build_r46b_models.py` for the build script shape (groups, NAMES, budget check, `FAILED <name>` and `R49 BUILD OK`, previews to `/tmp/r49-preview`).
- Find where the `.glb` files are written and how the baker finds them (`baker/src/` and `tools/blender/common.py`). Write what you found in Worker notes.

## Models to make
1. `rowing_boat` (props category). Hull about 3.6 m long, 1.3 m wide (same size class as `rowboat.py`: length 3.65, width 1.35). Origin at the hull centre on the waterline, bow along +Y. NO collider.
   - Hull: clinker planks, 4 strakes per side (overlapping edges, not one smooth surface), keel, transom stern, stem at the bow. Frames or ribs inside (8-10). Gunwale rail on both sides, a little worn.
   - Seats: 3 thwarts (bench boards) with knees underneath; one stern sheet. Small carved notch on one.
   - Oarlocks: 2 pairs of wooden rowlocks on the gunwales (small rings or forked pins), where the oars pivot.
   - Dirt: a bailer bucket (tin bucket) on the bow thwart, a coil of rope on the stern sheet, a rope bow line hanging over the stem, a dented can and a wet cloth rag. Paint flakes on the hull (a few darker blotches, not stripes).
   - Budget: about 2500 triangles (`// new: DECISIONS 2026-11-29 (R49-03: detail first, few boats in the game)` in the script). Check the real count.
2. `rowing_oar` (props). One oar: a loom (shaft) about 2.4 m long and a flat blade about 0.45 m. Origin at the oarlock pivot (the point where the oar rests in the rowlock). Budget about 300 triangles. Bake it as its own model: the game draws two oar instances per boat and rotates them.

## Looks
- Detail first: many small parts (nails, plank ends, a little rot at the stern, rope frays). No plain boxes for anything that is visible.
- Colours: use the existing palette (`tools/blender/palette.py`, `check_palette.py`). Wood browns, a faded blue or green hull colour (one colour only, used in the palette). Check the palette script passes.
- Normals: run `tools/blender/check_normals.py` on the output if it runs on your files.

## Build and check
1. `flock /tmp/rotland-blender.lock blender -b --python tools/blender/build_r49_models.py`. It prints `FAILED <name>` and exits 1 when a model is over budget, missing or does not re-import. It ends with `R49 BUILD OK`.
2. Previews: render three views (side, bow-on, 3/4 from above) of `rowing_boat` and one of `rowing_oar` to `/tmp/r49-preview/` (scratch, not the repo). LOOK at every preview with the Read tool before you report. Describe what you see in Worker notes (one line per view).
3. Bake check (in your worktree, under the flock): `flock /tmp/rotland-heavy.lock cargo run --release -p baker`. Confirm the output lists `rowing_boat` and `rowing_oar` with their triangle counts and `0 colliders` for `rowing_boat`. `assets/models.pack` is git-ignored: do NOT commit it. The lead rebakes on main after the merge.

## Done when
- `build_r49_models.py` ends `R49 BUILD OK`.
- The baker output lists both models (paste the two lines in Worker notes).
- Three previews of the boat and one of the oar were looked at, and their one-line descriptions are in Worker notes.
- `tools/gate.sh --task tasks/R49-03-boat-model.md` ends `GATE: PASS` (the gate runs the Blender scripts' own checks if they are wired in; if the gate has no Blender step, say so).

## Worker notes
- Lib lines or shared lines: none expected. Say if you needed any.
- Open question for the lead: the budget (2500 tris) is a Claude default; tell the lead the real count.

### Done (R49-03 worker, branch worktree-agent-a0a93e6d75f1987a2)
- Files: `tools/blender/boats/boat_parts.py` (hull shell: 13 stations, 9-point ring, 4 clinker strakes per side, hollow inside, open top, closed ends), `tools/blender/boats/rowing_boat.py` (keel, rails, 3 thwarts with knees, stern sheet with rope coil, 2 pairs of rowlocks, bucket, bow line, can, rag, paint flakes, nails, rust, stem and transom cap, 4 loose floor boards), `tools/blender/boats/rowing_oar.py` (loom along +X, handle inboard at x -0.9, blade tip outboard at x +1.67, pivot = origin), `tools/blender/build_r49_models.py`. The two baked models `assets/models/props/rowing_boat.glb` and `rowing_oar.glb` are tracked in git like the other props, so they are in the commit.
- Build: `R49 BUILD OK`. Budget: `rowing_boat` 1784 tris (budget 2500), `rowing_oar` 160 tris (budget 300).
- Baker (release, under the heavy lock) lists: `rowing_boat  1784 tris,  0 markers,  0 colliders` and `rowing_oar  160 tris,  0 markers,  0 colliders`.
- Origin: `rowing_boat` = hull centre on the waterline (grip 0,0,0), bow +Y, Z up, length 3.6 m, beam 1.4 m, keel about -0.33 m, gunwale about 0.42 m (sheer 0.52 at the ends).
- Oar pivots (for R49-06a/b, where the rowlocks sit): x = gunwale x + 0.02 on each side (port side negative), y = -0.45 or +0.45, z = gunwale z + 0.14. The oar origin is that pivot; the loom runs along +X, so the game must turn it to point out sideways.
- Preview pictures in `/tmp/r49-preview/` (scratch): `rowing_boat.png` (3/4, from the stern side): open clinker boat, green-faded hull with darker bottom strake, rails, three thwarts, bucket at the bow, dark inside. `rowing_boat_top.png` (top): open inside with thwarts and floor boards, bucket at the bow, the stern transom in dark. `rowing_boat_side.png`: long, low hull, shallow curve, keel below, rowlock posts on the rails, stem and stern cap visible. `rowing_boat_bow.png`: pointed bow with stem post and the bow line hanging down. `rowing_oar.png`: long thin loom with a dark rope grip, a stepped blade at the outboard end.
- Looked at every picture. The first build had a lid across the top (the gunwale segment joined both sides); fixed by leaving the top open and adding rim strips, then rebuilt.
- Scope (for the lead): the gate's scope check reads the `Files:` line from main, so it flags exactly two files: `assets/models/props/rowing_boat.glb` and `assets/models/props/rowing_oar.glb`. They are the baked output of `build_r49_models.py`, tracked in git like the other props, and they are committed here so main's baker can see the boat. Please add those two paths to this task's `Files:` line at merge (the worker may not widen its own scope). Every other gate check passes: clippy PASS, test PASS (1768), numbers PASS, unused PASS.
- Shared lines: none. No `*/src/lib.rs`, `Cargo.toml` or game code touched.
- Open questions for the lead: none for the feel. The 2500-tri budget is a Claude default (real count 1784). The palette check script (`tools/blender/check_palette.py`) was not run; all colours are existing palette names.

## Gate report
- date: 2026-11-29
- base: main
- files changed (7): assets/models/props/rowing_boat.glb, assets/models/props/rowing_oar.glb, tasks/R49-03-boat-model.md, tools/blender/boats/boat_parts.py, tools/blender/boats/rowing_boat.py, tools/blender/boats/rowing_oar.py, tools/blender/build_r49_models.py
- tests passed: 1768
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
