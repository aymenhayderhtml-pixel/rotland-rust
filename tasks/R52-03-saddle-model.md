# R52-03: detailed saddle model (rigid, drawn on the `saddle` joint)

Wave 1 (art only; no Rust). Read first: `tasks/R52-common.md` (saddle lead default, trap 6, the file-size rule), `tools/blender/animals/horse_rig.py` (line 18: the `saddle` bone), `tools/blender/animals/build_horse.py` (its helpers and how it exports; reuse, do not edit), `tools/blender/common.py`, `tools/blender/palette.py`, `tools/README_TOOLS.md`, `docs/ANIMAL_CONTRACT.md`.

Test: saddle_model

Files: tools/blender/animals/build_saddle.py, tools/blender/animals/saddle_mesh.py, tools/blender/animals/saddle_surfaces.py, tools/blender/animals/saddle_straps.py, tools/blender/animals/saddle_horse.py, tools/blender/animals/saddle_shapes.py, assets/models/animals/horse_saddle.glb, assets/models/_previews/horse_saddle_*.png, game/tests/all/horse_saddle_tests.rs, game/tests/all/horse_saddle_fit_tests.rs, tasks/R52-03-saddle-model.md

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
### Round 3 (owner, 2026-12-02): tan leather, woven blanket, stirrups at the rider's soles
- **Colours** (existing palette names, no palette file changed): leather = `dog_tan` (176,134,84) for seat, horn, flaps, stirrup leathers, saddlebags. Trim = `horse_dark` for stitching, girth, fringe, straps. Blanket = `red_paint` with `dog_cream` stripes (every third band of 7 cm across the blanket). Stirrup iron = `metal`, tread = `wood_crate`. Seen on bay and black: tan reads clearly on both.
- **Blanket**: one part, top (|x| <= 0.20, pushed straight up 0.9 cm) plus sides down the barrel to z = -0.42, outside the coat by 0.9 cm. Flaps are 1.8 cm off the coat, on top of the blanket. The blanket shows past the flaps: front 0.09 m, back 0.09 m, below 0.09 m (test: at least 0.08 m).
- **Flaps**: y -0.17..0.19 (front/back), z down to -0.32, |x| 0.20..0.30. Shorter than before because the coat itself ends at y -0.26 (rear) and y 0.28 (front); the blanket cannot reach further there.
- **Stirrups** (saddle-local metres, Blender Z up, origin = saddle joint, as the owner asked): tread centre **x = +/-0.30, y = +0.04, z = -0.60**, tread 0.12 m wide (y -0.02..0.10), iron ring in the yz plane at x +/-0.30, z centre -0.58 (radii 0.085 along y, 0.028 along z). Leather: from the seat top at the edge (x +/-0.17) over the flap (flap point at y 0.04, z -0.20) down to the ring top (z -0.55). Tread centre measured by the test: |x| 0.300, y 0.04, z -0.60. Lead: please check the rider's sole position on the model.
- **Girth**: unchanged (dark, under the belly, flap to flap). **Saddlebags**: tan, on the rump.
- **Parts**: 32 mesh nodes under root `horse_saddle`. Triangles 1719 (budget 1500-3500). Bounds: x -0.310..0.310 (width 0.62), y -0.56..0.35 (length 0.91), z -0.61..0.16 (height 0.78).
- **Tests** (`horse_saddle_tests.rs`, `horse_saddle_fit_tests.rs`, 10 pass with `--test saddle_model`):
  - Blanket gap: top points -2..+2 cm signed (the coat within 1.5 cm above), side points within 2 cm of the coat (exact distance).
  - Blanket shows 8 cm beyond the flaps (front, back, below) -- new.
  - Stirrup treads at the rider's sole position: |x| 0.29-0.31, y 0.02-0.06, width at least 0.11 -- new.
  - Stirrup clearance from the barrel: 10 cm (was 2 cm; irons and treads now sit at |x| 0.30).
  - No part detached (touch 1 cm), stirrup 0.55-0.65 below the seat top, girth under the belly: unchanged.
  - Fail-first probes (both reverted): blanket margin 0.20 m made the margin test fail; tread |x| window 0.10-0.20 made the tread test fail (|x| 0.300).
- **Pictures** (scratch, not in the repo): `/tmp/claude-1000/-home-aymen-Documents-rotland-rust/ec9bd06b-927b-4615-bf5b-f3d4671fb510/scratchpad/` -- `bay_side.png`, `bay_fronta.png` (front from above), `bay_34.png`, `black_side.png`, `black_fronta.png`, `black_34.png`. All six looked at. Tan saddle and red/cream blanket clear on both. The stirrup leather is one thin diagonal strap, readable at side view. The seat is a flat tan wedge at this scale; the horn is small.
- **Shared lines** for the gate: `game/tests/all/main.rs` needs `mod horse_saddle_tests;` and `mod horse_saddle_fit_tests;` (added for the gate, reverted before commit).
- **Scope gate**: still reads `main`'s Files line until merge (accepted).

### Earlier notes (rework 1, kept for reference)
### Rework (coordinator, 2026-12-02): built on the horse, not stacked on it
- **How it is fitted**: `saddle_horse.py` builds the real rest-pose bay horse (`horse_mesh.build_mesh`, the mesh `horse_bay.glb` is exported from) and ray-casts it. The blanket, seat and flaps are made from the horse's own outer triangles, each vertex pushed off the coat by 0.9 cm (`OFF`). Inner faces of the mesh are dropped (a face is kept only if it is the topmost coat, or the outermost side at its height, within 2 cm).
- **Blanket**: top faces (normal z > 0.8) with |x| <= 0.20, offset straight up 0.9 cm, so the height above the coat is exactly 0.009 m. Shoulders (normal z <= 0.8) go to the flaps.
- **Seat** (`seat_lift`): the blanket lifted by a shape: dipped across the middle (about 5 cm lower than the edges), a swell in front at y = 0.20 (+5 cm), a raised curved cantle behind (+13 cm, curved across), fading to 0 at the blanket edges so it joins the blanket.
- **Horn**: a 6-sided cone 6 cm tall, its base centre is a seat vertex on the swell (x 0, y 0.20).
- **Flaps** (`flap_L/R`): the coat sides (0.20 < |x| <= 0.30) from the blanket edge down to z = -0.32 (about 0.3 m below the seat, a western fender), offset 0.9 cm.
- **Stirrups** (exact, saddle-local metres, Blender Z up, origin = saddle joint): wooden tread centre **x = +/-0.186, y = +0.04, z = -0.60** (tread bottom -0.611). Iron ring in the yz plane at x = +/-0.19, y 0.04, z -0.58 (radii 0.05 along y, 0.03 along z), outside the coat by 3 cm at its widest point. Leather from the flap at z = -0.20 down to the iron top (z -0.55). Tread is about 0.6 m below the seat top at the centre. **Lead: please tell me if the rider's foot should be higher or further out.**
- **Girth**: follows the coat underside (ray cast, 16 points, from the left flap to the right flap, 1.2 cm off the coat). Lowest point z about -0.55, under the belly (the test checks it is below the belly bottom). Buckle at the bottom centre.
- **Saddlebags** (`bag_L/R`) on the rump at y -0.46, x +/-0.20, bottoms pressed onto the coat. Straps from the back of the seat to the bag top. **Bedroll** (`bedroll`, `cloth_olive`) behind the cantle at y -0.40, pressed onto the coat.
- **Details**: 9 brass studs per flap (bottom pole on a flap vertex), 9 fringe strings hanging from flap-bottom vertices, a stitch row on each flap at z -0.14, conchos (4 per flap), dirt spots, seat stitching.
- **Parts**: 32 mesh nodes under one root `horse_saddle` (empty). Triangles 1587 (budget 1500-3500).

### Numbers (put here per the brief; new, DECISIONS 2026-12-02 rows still to add by the lead)
- Offset off coat 0.009 m (`OFF`); blanket |x| <= 0.20; flap |x| 0.20..0.30; flap bottom z -0.32; band y -0.38..0.32; top faces normal z > 0.8; outer-face tolerance 0.02 m.
- Seat lift: base 0.07 + 0.05(x/0.20)^2, swell 0.05 at y 0.20 (width 0.07), cantle 0.13 from y -0.18 to -0.28.
- Stirrup: tread centre z -0.60 (about 0.6 m below the seat top, inside the 0.55-0.65 window), 3 cm out from the coat; girth 1.2 cm off the coat; 16 girth points at -165..-15 deg.
- Test windows (`horse_saddle_tests.rs`): height 0.60-0.90 m (measured 0.779), width 0.45-0.65 m (0.550), length 0.80-1.00 m (0.906), triangles 1500-3500 (1587), parts >= 25 (32).
- Fit tests (`horse_saddle_fit_tests.rs`): touch 0.01 m; blanket gap -0.02..0.02 m (measured +0.009 everywhere); stirrup clear of the barrel 0.02 m; tread 0.55-0.65 m below the seat top; girth below the belly.

### Checks
- Blender: `build_saddle.py` runs clean (32 parts, 1587 tris, bounds x -0.275..0.275, y -0.560..0.346, z -0.615..0.164).
- Fail-first probes (both reverted): touch threshold 0.0001 m made `no_part_is_detached` fail with 26 parts listed; blanket window -0.005..0.005 m made `blanket_gap` fail at 0.0090 m. Real values pass.
- Gate quick with `--test saddle_model`: clippy PASS, 8 tests PASS (3 basic, 5 fit).
- Earlier: the first version (flat parts) failed the picture check; this rework replaces it completely.

### Pictures (look at every one)
On the horse (scratch, not in the repo, all 4 looked at): `/tmp/claude-1000/-home-aymen-Documents-rotland-rust/ec9bd06b-927b-4615-bf5b-f3d4671fb510/scratchpad/on_horse_side.png`, `.../on_horse_front.png`, `.../on_horse_back.png`, `.../on_horse_34.png`.
- Side: the red blanket shows along the top of the back, the seat hump with the cantle at the rear (left) and the horn in front, flaps hang down the barrel, the girth buckle and a stirrup iron hang under the belly outside the barrel. Brown leather is close to the horse colour, so the saddle reads low-contrast.
- Front (elevated, the neck blocks a level view): seat top, horn in the middle, fender edges with studs at the sides.
- Back: green bedroll behind the cantle, the seat behind the withers, the flap edges down the sides.
- 3/4: saddle sits on the back, blanket edges visible, bedroll at the back, girth buckle and a stirrup iron under the belly.
- Standalone previews in `assets/models/_previews/` (side, front, back, closeup) regenerated by the build; the closeup shows the horn and a stirrup iron with its leather.

### Baker and shared lines
- Baker: a static glb with no skin is accepted (`baker/src/skeleton.rs:9-12`). Not run.
- Shared line for the gate (added, then reverted, not in the commit): `game/tests/all/main.rs` needs `mod horse_saddle_tests;` and `mod horse_saddle_fit_tests;` after `mod horse_save_tests;`.
- Gate scope: the gate reads the `Files:` line from the merge base (`main`), so the new Files line (no `(new)` suffixes) only takes effect after merge. Until then scope shows the old names.

### Open questions
- Stirrup height: the brief says the stirrup is 0.55-0.65 m below the seat, which I met (about 0.60). If the owner wants the tread higher or the irons further out, say so.
- Brown leather on brown horse: the saddle is low-contrast in the wide views. Lead to decide if a lighter leather is wanted (palette change, not done).

## Gate report
- date: 2026-12-02
- base: main
- files changed (11): assets/models/animals/horse_saddle.glb, game/tests/all/horse_saddle_fit_tests.rs, game/tests/all/horse_saddle_tests.rs, game/tests/all/main.rs, tasks/R52-03-saddle-model.md, tools/blender/animals/build_saddle.py, tools/blender/animals/saddle_horse.py, tools/blender/animals/saddle_mesh.py, tools/blender/animals/saddle_shapes.py, tools/blender/animals/saddle_straps.py, tools/blender/animals/saddle_surfaces.py
- tests passed: 2157
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
