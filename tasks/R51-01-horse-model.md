# R51-01: horse model, own rig (`saddle` bone), 4 coats, animal contract

Wave 1. Read first: `tasks/R51-common.md`, `docs/ANIMAL_CONTRACT.md`, `tools/blender/animals/{wild_rig,wild_mesh,build_wild}.py`, `tools/blender/palette.py`.

Files: tools/blender/animals/horse_rig.py, tools/blender/animals/horse_mesh.py, tools/blender/animals/build_horse.py, assets/models/animals/horse_bay.glb, assets/models/animals/horse_chestnut.glb, assets/models/animals/horse_black.glb, assets/models/animals/horse_dapple.glb, docs/ANIMAL_CONTRACT.md, tasks/R51-01-horse-model.md

## Goal
Build one detailed low-poly horse mesh (~1.5 m at the withers, 2500-4000 tris, shaped parts, never plain boxes) with its own rig (23 contract bones + `saddle` bone on `spine`), export 4 coats (`bay`, `chestnut`, `black`, `dapple`) to `assets/models/animals/horse_<coat>.glb`, and update `docs/ANIMAL_CONTRACT.md`. Clips come in Wave 2 (R51-05).

## Do
1. `horse_rig.py`: Blender armature facing `+Y` (`-Z` in Godot), `+X` right, `_L` at `-X`, lowest point `z = 0`. Withers/chest height ~1.50 m, body length ~2.3 m, head top ~1.85 m.
   - Keep the 23 contract bone names (`root`, `hips`, `spine`, `chest`, `neck`, `head`, `jaw`, `ear_L`, `ear_R`, `tail_1`, `tail_2`, `upper_{FL,FR,BL,BR}`, `lower_{FL,FR,BL,BR}`, `paw_{FL,FR,BL,BR}`) with the same rolls (`(0,1,0)` for `root`, `ear_*`, legs; `(0,0,1)` for body/neck/head/jaw/tail).
   - Add bone `saddle` parented to `spine`, sitting on top of the back hollow (~y 0.0, z ~1.46 m), roll `(0,0,1)`. Bind at least one small saddle-blanket/pad or invisible-offset face or verify in the exported `.glb` (`gltf` `skin.joints`) that `saddle` is present in `skin.joints` (if Blender omits an unweighted bone, attach a tiny 2-tri concealed marker triangle inside the spine/withers or set a vertex group so `baker/src/skeleton.rs` always extracts `saddle`).
2. `horse_mesh.py`: shaped parts (`tube`, `ell`, `seg`, multi-station lofts — NO plain box limbs/body; budget 2500-4000 tris, cap 4000 in `data/budgets.json`):
   - Muzzle, nostrils, flared nose bridge, eyes, pointed ears, jaw, arched neck crest, mane strands along neck, forelock strand, muscled shoulder and rump, barrel ribs, knee/hock/fetlock joints, flared hooves resting cleanly at `z = 0.000`, multi-strand tail.
   - 4 coat recipes using existing `tools/blender/palette.py` colors (do NOT edit `palette.py` — Sheets A/B are frozen):
     - `bay`: `horse_brown` body, `tire_black` mane/tail/lower-legs/hooves, `white` star/blaze + sock markings.
     - `chestnut`: `rust` / `leaf_orange` reddish coat & mane/tail, `white` blaze/socks, `bark_dark` hooves.
     - `black`: `tire_black` / `horse_dark` coat, `hair_dark` mane/tail, `white` star/snip, `shoe_dark` hooves.
     - `dapple`: `rock_light` / `concrete_grey` body with `rock_mid` / `rock_dark` dapple patches, `white` mane/tail/blaze, `rock_dark` hooves.
3. `build_horse.py`: exports all 4 `.glb`s (`scene.render.fps = 60`, `fps_base = 1.0`, `export_yup=True`, `export_animation_mode="ACTIONS"`). Removes side palette PNGs (`_remove_side_textures` pattern from `build_wild.py:189`). Renders 3/4 + side rest previews (`assets/models/_previews/horse_<coat>.png`) and combines all 4 into `/tmp/r51-pics/horse_coats.jpg` via `tools/pic_sheet.py`.
4. Run under lock: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/animals/build_horse.py`. Check:
   - Triangles in 2500..=4000 for every coat; 0 floating parts > 1 cm (gap check); lowest mesh vertex `z == 0.000` (hooves not under/over ground); `saddle` bone present in exported `.glb` `skins[0].joints`.
   - Look at `/tmp/r51-pics/horse_coats.jpg` and confirm silhouette, markings, and detail.
5. Update `docs/ANIMAL_CONTRACT.md`: add the 4 horse `.glb` rows, `saddle` bone note, withers height (~1.50 m), 4000-tri budget, and 8 clip names (noting R51-05 adds the clips).

## Required checks
- Blender output: tri count (2500-4000), withers height (~1.50 m), rest lowest vertex (`0.000 m`), `saddle` joint index present in `.glb`.
- Preview sheet `/tmp/r51-pics/horse_coats.jpg` inspected.
- Full gate in FOREGROUND: `tools/gate.sh --task tasks/R51-01-horse-model.md` -> `GATE: PASS`.

## Do NOT touch
`tools/blender/palette.py`, any Rust file, `data/*.json`, `assets/models.pack`, `LEAD.md`, `AGENTS.md`, `CLAUDE.md`, `.commandcode/`, `model`.

## LEAD FIXES (these win over the rest of this file)
- `R51-common.md` LEAD FIXES 7 (one bone per vertex) decides how you build the mesh. Give every vertex exactly one bone, with no blended weights.
- Extra picture `/tmp/r51-pics/horse_bend.jpg`: the bay horse with knees and hocks bent 60 degrees, the neck lowered to graze and the head turned. No holes or tears at any joint. Look at it and write what you see.
- It must read as a horse from the side, front and 3/4 view: long tapered head, deep chest, tucked belly, clear withers, slim lower legs, hind legs with a visible hock angle (not straight posts). Compare its proportions with real horses and redo what looks wrong.

## Worker notes
- Files changed:
  - `tools/blender/animals/horse_rig.py`: 24-bone horse armature facing `+Y` (23 contract bones + `saddle` parented to `spine` at `(0, -0.02, 1.46)` with roll `(0, 0, 1)`), hind hocks under buttock (`(±0.175, -0.82, 0.54)`), near-vertical hind cannons to fetlock `(±0.175, -0.80, 0.14)` and hoof `(±0.175, -0.75, 0.00)`, contract bone rolls.
  - `tools/blender/animals/horse_mesh.py`: shaped asymmetric lofted horse mesh (`3050` tris bay/chestnut/black; `3730` tris dapple with `85` varied 4-9 cm grey dapple spots, `<=4` tris each, no `white` on spots, dense on rump/barrel and thinning toward edges; buried internal end-caps removed). Rigid single-bone weights (100% on 1 bone/vertex); seamless torso joins (`hips<->spine`, `spine<->chest`); chest breast swellings and groove sculpted directly on `bm_chest` (smooth side curve, no added pectoral knobs); eyes set in shallow sockets under brow ridges with flat white highlight on eye face; flush dark nostrils set into muzzle pockets below raised rims; continuous upper mane sheet + 12 wide overlapping draped locks (`>30%` root overlap, `<=2` cm off neck, varied hair tips) on `neck`; 6-strand tapered tail; flat hooves at `z = 0.000`; concealed 2-tri `saddle` marker inside `spine`.
  - `tools/blender/animals/build_horse.py`: exports `assets/models/animals/horse_{bay,chestnut,black,dapple}.glb` at 60 fps (`fps_base=1.0`, `export_yup=True`, `export_animation_mode="ACTIONS"`), strips side palette PNGs, verifies triangle budget (2500-4000), `>=50` dapple spots (`85`), single-bone skinning, AABB overlap (< 1 cm gap), `_verify_torso_joins` cross-section checks (`hips->spine` and `spine->chest` at rest and `+/-15°` bends), lowest vertex `z = 0.000`, and `saddle` in GLB `skins[0].joints`. Renders previews and `/tmp/r51-pics/horse_{coats,views,bend,close,spine}.jpg` with all 4 hooves in frame.
  - `assets/models/animals/horse_{bay,chestnut,black,dapple}.glb`: exported models (`3050` tris bay/chestnut/black, `3730` tris dapple; withers `1.498 m`, head top `1.891 m`, length `2.381 m`, min_z `0.0000 m`, `joints=24`, `saddle=True`).
  - `docs/ANIMAL_CONTRACT.md`: added horse rows, `saddle` bone note, sizes/budget, hind fetlock height, 8 R51-05 clip names, and `±3°` per-joint spine bend limit.
- Torso join cross-section check (`_verify_torso_joins`):
  - Before fix (initial model): FAILED all 6 checks (`hips->spine@+0deg: max_diff=0.0621m misses=73`, `@+15deg: 0.0498m misses=24`, `@-15deg: 0.0530m misses=21`; `spine->chest@+0deg: 0.1023m misses=56`, `@+15deg: 0.0523m misses=21`, `@-15deg: 0.0556m misses=22`).
  - After fix (final model): PASSED all 6 checks on all 4 coats (`hips->spine@+0deg: max_diff<=0.0015m misses=0`, `@+15deg: <=0.0231m misses=0`, `@-15deg: <=0.0225m misses=0`; `spine->chest@+0deg: <=0.0096m misses=0`, `@+15deg: <=0.0223m misses=0`, `@-15deg: <=0.0229m misses=0`).
- Spine bend measurement (`/tmp/r51-pics/horse_spine.jpg`, `hips/spine` and `spine/chest` each bent `±3°`, `±6°`, `±9°`):
  - **`±3°` per joint** is the largest bend with no visible back/belly steps; `±6°` shows faint upper-back creases (`-6°`) and a slight belly break (`+6°`); `±9°` shows clear steps. R51-05 should cap `spine` and `chest` pitch bends at `±3°` per joint.
- Visual inspection:
  - `horse_coats.jpg` & `horse_views.jpg`: all 4 hooves in frame with margin; smooth chest curve, twin low chest swellings + shallow groove, upright hind cannons with hocks under buttocks, continuous flat mane with no bare neck gaps.
  - `horse_bend.jpg`: knees `-60°`, hocks `+60°`, neck `-92°`, head `+48°/+26°`, spine `±15°`, close-ups of shoulder L/R, belly, withers/mane, hip; joins sealed; in `03_spine_plus15` (`+30°` combined), a ~1 cm inner-sleeve step shows under the belly while staying closed (`misses=0`).
  - `horse_close.jpg`: chest side/front show one smooth curve and broad low breast swellings with shallow groove; eyes sit in shallow sockets with flat white highlights; dark angled nostrils sit cleanly inside muzzle pockets below raised rims; `dapple_rump` shows `85` small grey spots (no white); 6-strand tapered tail.
- Wiring notes for R51-05 / R52:
  - Import `horse_rig`, `horse_mesh`, and `build_horse` helpers; R51-05 adds the 8 clips (`idle`, `graze`, `walk`, `trot`, `gallop`, `rear`, `hurt`, `die`) at 60 fps and keeps `spine`/`chest` pitch within `±3°` per joint.
  - `saddle` bone sits at `(0.0, -0.02, 1.46)` in Blender (`(0.0, 1.46, 0.02)` in Godot/wgpu coordinates) parented to `spine` and is present in `skins[0].joints`.
- Known issues / unproven:
  - R51-05 still needs to add the 8 animation clips; `assets/models.pack` is not baked in this task (per Do NOT touch); unweighted `saddle` without the 2-tri concealed marker was not tested separately.

- Final polish (round 2, helper on branch t3/38f310eb; fixes eyes, dapples, chest front only):
  - Eyes (`horse_mesh.py` `_make_head_and_neck`): dark almond eye (`tire_black`) with a lighter eyelid rim (`COATS[*]["eyelid"]`: bay `horse_brown`, chestnut `rust`, black `rock_dark`, dapple `rock_light`), and ONE tiny white highlight (about 4% of the eye) in the upper front. Eye sits 4 mm proud of the rim, under the brow, under 1 cm. Black coat eye is now `tire_black`.
  - Dapples (`_apply_dapple_spots`, `_place_spot`, `_band_tris`, `_band_is_valid`, `_emit_band`): each chosen quad becomes a 5- or 6-sided grey spot (`rock_dark`/`rock_mid`, never white), 4.4-9 cm across, random centre (+/-0.06 of the cell), rotation, radius and angles. Seed `DAPPLE_SEED = 5151` plus a per-part tag, so every build is the same. Spot points are bilinear on their own quad, and each band is checked in (u, v) space before any vertex is made, so spots never fold, overlap or float. A quad that fails the check is left unchanged. Result: `67` spots on dapple (target >= 50).
  - Chest front (`_make_torso_and_tail` profile, `chest` stations): the steep taper to a point at `y 0.59` became two closing rows (`y 0.575`, `0.590`) with a wider final ring, so the front no longer converges into one fan point. Side outline is unchanged.
  - Pictures: added `/tmp/r51-pics/horse_eyes.jpg` (all 4 coats: eye from side, front and 3/4; dapple body from both sides). Compared with `before/` copies.
  - Counts now: bay, chestnut, black `3210` tris each; dapple `3950` tris (budget 2500-4000), `67` spots. Withers `1.498 m`, lowest z `0.0000 m`, `joints=24`, `saddle=True` on all 4. Torso join check: PASS on all 4 coats (`misses=0` on all six checks).
  - Known limits: the dapple sits close to the 4000 cap (3950). The chest front still has a small rounded closing cap at its very front tip (one small ring of 12 faces), so it is not a perfectly flat set of rows.
  - Not done: this file (~760 lines) is still over the ~300-line rule; splitting `horse_mesh.py` was out of scope for this polish.
- Lead fix after the polish: the dapples had come out DARKER than the coat. `_apply_dapple_spots` now uses `rock_light` / `concrete_grey`, which are lighter than the coat (same 67 spots, shapes and places; only `horse_dapple.glb` changed). Checked in pictures of both sides. This replaces any older note that calls the spots dark.

## Gate report
- date: 2026-12-01
- base: main
- files changed (9): assets/models/animals/horse_bay.glb, assets/models/animals/horse_black.glb, assets/models/animals/horse_chestnut.glb, assets/models/animals/horse_dapple.glb, docs/ANIMAL_CONTRACT.md, tasks/R51-01-horse-model.md, tools/blender/animals/build_horse.py, tools/blender/animals/horse_mesh.py, tools/blender/animals/horse_rig.py
- tests passed: 2031
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
