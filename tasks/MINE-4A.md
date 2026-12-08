# MINE-4A: high-detail mine kit, part 1 (structure models)

Files: tools/blender/hq/mine_kit.py, tools/blender/hq/mine_structure.py, assets/models/mine/*.glb, assets/models/_previews/mine_*.png, data/budgets.json, baker/src/budget.rs, assets/models.pack

Test: budget

Read `docs/PLAN_MINE.md` and `tools/blender/hq/kit.py` + `tools/blender/hq/train.py` (the HQ model kit: real
Blender modelling, colours by material, per-face tones, `export()`; this is the style to use, NOT the old palette
pipeline in `.claude/skills/blender-art`). Blender 5.3 runs only as `blender -b --python <script>`.
The owner wants the mine to be THE most detailed place in the game: many small parts, clean shapes, rich
detail, low-poly faceted look (flat shading). Triangle budget per model is generous (see below).

## Models (Blender +Y forward, +Z up, metres, origin bottom-centre; output `assets/models/mine/<name>.glb`)
1. `mine_portal`: the entrance frame that covers the mouth of the tunnel in the hill face: two huge squared timber
   posts (with adze marks: chamfers, small notches), a header beam with iron strap plates and bolts, a dry-stone
   or rough-concrete retaining wall on each side angled back into the hill (individual stones!), a small sloped
   roof of planks over the header, a weathered wooden sign board "MINE" (letters as raised strips or carved
   grooves). Opening clear size 4.2 m wide x 3.8 m high (the tunnel is 4 m x 3.75 m). Total width ~12 m, height
   ~6 m, depth ~3 m. Target 20k-35k triangles.
2. `mine_support`: one timber support set for a 4 m x 3.75 m drift: two posts, a cap beam, wooden wedges, iron
   brackets with bolts, and lagging boards over the cap (planks, uneven lengths). ~6k-10k triangles. Variants
   `mine_support_old` (one post cracked/leaning, a board missing).
3. `mine_rail`: 4 m of narrow-gauge track (600 mm gauge): sleepers (8, slightly uneven), two rails with real
   profile (head, web, foot), spikes/tie plates, a few ballast stones. ~4k-6k triangles.
4. `mine_cart` and `mine_cart_ore` (filled with ore chunks): riveted steel tub on a frame, 4 flanged wheels with
   spokes or discs, axle boxes, couplers, dents. ~8k-12k triangles each.
5. `mine_lamp`: caged bulb lamp on a short bracket with a cable hook (the cave light points sit at the lamp's
   bulb: put an empty named `light` at the bulb centre if the kit's export keeps empties; else write the bulb
   offset in Worker notes). Glass bulb as faceted sphere, warm yellow emissive-looking colour. ~1.5k-3k.
6. `mine_cable`: 4 m of power cable sagging between two hooks (thin faceted tube). ~500-1k.
7. `mine_ladder`: 5 m wooden ladder with side rails and rungs, nailed. ~2k-3k.
Colliders: posts, walls, carts and the portal get simple box colliders the way the HQ models / baker expect
(check how `train.py` or other HQ models give colliders; cable, lamp and rail have none; rail can be walked on).

## Budget
Add `"mine": 40000` to `data/budgets.json` `models` and make the baker check models in `assets/models/mine/` against
it (look at `baker/src/budget.rs`; follow how the other folders are matched).

## Bake + checks
1. Run each script with `blender -b --python tools/blender/hq/mine_structure.py` (one script may build all 8;
   put shared helpers in `mine_kit.py`, keep each file ~400 lines max).
2. Render previews (`assets/models/_previews/mine_*.png`, the kit has a preview helper or copy the one from
   `train.py`/`preview_human.py`). LOOK at every preview with the Read tool: it must read clearly as the object,
   with visible small detail. Fix and re-render until good. Describe each honestly in Worker notes, with its
   triangle count.
3. Bake: `flock /tmp/rotland-heavy.lock tools/cargo.sh run --release -p baker` (rebuilds `assets/models.pack`).
4. `tools/gate.sh --task tasks/MINE-4A.md --quick` until it passes (do NOT run the full gate: Claude does it).

## Rules
Only these files. No downloads, no add-ons. Do not touch game code (another helper is editing `world/`, `engine/`
and `rotland/` right now). Do not commit. Fill in Worker notes (models, triangles, preview paths, collider notes,
light offset of the lamp).

## Worker notes
Done by the Haiku helper (mine kit part 1). Models are in `assets/models/mine/` (baked into `assets/models.pack`, all
under the new `"mine": 40000` cap in `data/budgets.json`; the baker already matches folders, so no Rust change was needed).

| model | tris | notes |
|---|---|---|
| mine_portal | 34860 | timber posts with bevel and adze notches, 4 iron strap plates with bolts, header with 2 straps, pitched plank roof with rafters and struts, raised "MINE" sign (pixel letters, mirrored so it reads from +Y), two dry-stone walls of individual rocks (front row 320 faces, back row fill) angled into the hill. Opening 4.2 m wide, 3.8 m high. Close to the 35k top of the range. |
| mine_support | 6236 | round timber posts (24 sides), cap log, 18 bark knots and rubble per post, iron collars, iron brackets with bolts, 10 lagging boards with uneven lengths and nails. |
| mine_support_old | 6072 | same set; the right post leans and has a crack, one lagging board is missing, a crack on the cap. |
| mine_rail | 4488 | 4 m, 600 mm gauge: 8 uneven sleepers, two rails with a real head/web/foot profile, tie plates, spikes, a fish-plated joint with bolts, 40 ballast stones. No collider (walkable). |
| mine_cart | 8656 | riveted tub with 10x10 grid side walls and a dent, rust patches, rivets, beads, chassis, 4 flanged wheels with spokes, bolts, bearings, couplers, push handle. Collider: one box. |
| mine_cart_ore | 12176 | same tub with 44 ore chunks (coal, iron, copper, gold, quartz). Collider: one box. |
| mine_lamp | 2172 | wall plate with bolts, arm, 10-wire cage plus 2 rings, faceted bulb (320 faces), socket, hook. Empty `light` at the bulb centre. No collider. |
| mine_cable | 620 | 4 m catenary cable (lowest point 0 m, hooks 0.9 m up at x = +-2), 2 insulators and plates. No collider. |
| mine_ladder | 2716 | 5 m ladder: 2 stiles, 16 rungs, 64 nails, 3 wall brackets. No collider. |

Previews (all looked at; the portal, sign, rail close-up, cart, lamp, ladder and cable read clearly as the object):
`assets/models/_previews/mine_portal_front.png`, `mine_portal_q34.png`, `mine_portal_sign.png`,
`mine_support_front.png`, `mine_support_q34.png`, `mine_support_old_front.png`, `mine_rail_q34.png`, `mine_rail_close.png`,
`mine_cart_q34.png`, `mine_cart_ore_q34.png`, `mine_lamp_front.png`, `mine_cable_side.png`, `mine_ladder_front.png`.

Coordinates and colliders: origin bottom-centre. Portal faces +Y, the tunnel goes into the hill at -Y. Portal colliders:
`post-col_L`, `post-col_R` (the posts, the 4.2 m opening stays clear) and `wall-col_L`, `wall-col_R` (the walls).
Support colliders: `post-col_L`, `post-col_R`. Cart colliders: one `cart-col_0` / `cart_ore-col_0` box over the tub
(0.72 x 1.0 x 0.42 m). Colliders are unjoined objects named with `-col`, which the baker reads; they are not drawn.
Rail top is 0.21 m above the rail model origin; a cart's origin is at rail top (its wheels touch z 0).
Lamp light: empty `light` at x 0, y 0.20, z 0.40 m (bulb centre) in the lamp's own space; the lamp origin is the
bottom of its wall plate.

Known issues / honest notes:
- The atlas (kit) gives each face its own pixel, so the big portal uses a larger texture; the look is flat-shaded.
- Detail is rich but not photographic: the dry-stone walls read as rock walls from the front; the cart's dent and
  rust patches are subtle at game distance.
- `tools/gate.sh --quick` currently FAILS in clippy, not in these files: `game_player/src/mining/tests.rs` (untracked,
  another helper's in-progress work) calls `roll_yield`, which does not exist yet. Not touched (outside this task).
- Triangle totals are the baker's count for the drawable mesh only; colliders are not counted.
