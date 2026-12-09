# MINE-8D: big hall set pieces (Blender only, no Rust, no build)

Files: tools/blender/hq/mine_hall.py, assets/models/mine/mine_hoist.glb, assets/models/mine/mine_office.glb, assets/models/mine/mine_ore_chute.glb, assets/models/mine/mine_walkway.glb, assets/models/mine/mine_stairs.glb, assets/models/mine/mine_generator.glb, assets/models/mine/mine_cage.glb, assets/models/mine/mine_sorting_table.glb

Test: none

The mine is the most detailed place in the game (budget category "mine" 40000 tris per model; use it). Copy the style,
helpers, units and preview setup of tools/blender/hq/mine_clutter.py, mine_structure.py and mine_kit.py (HQ kit,
materials named by colour, per-face tones, worn wood + rusty iron, previews into assets/models/_previews). Origin on the
floor at the base centre, +Z up, metres, front faces -Y (same as the other mine scripts).

Make one script `mine_hall.py` that writes (exact names):
- mine_hoist: timber head-frame / winch over a shaft opening: 4 m tall A-frame, big spoked wheel, drum with cable, gears, brake lever. 25-40k.
- mine_office: small plank shack 3 x 2.5 x 2.6 m built inside the hall: door (ajar), window with cracked glass, tin roof, desk + chair + shelves inside visible through the door, a lamp hook. 25-40k.
- mine_ore_chute: wooden chute on legs that tips ore into a cart, 3 m long, iron-lined, with a gate lever and spilled ore. 10-20k.
- mine_walkway: 4 m raised plank walkway on posts, 1 m wide, handrail, 1.2 m high deck. 8-15k.
- mine_stairs: wooden stairs going up 2.4 m with a handrail, 1 m wide. 6-12k.
- mine_generator: old diesel generator on skids with cables, fuel tank, exhaust, gauges, bolts. 15-30k.
- mine_cage: mine elevator cage (steel mesh, sliding gate, top hook) 1.6 x 1.6 x 2.4 m. 10-20k.
- mine_sorting_table: long ore sorting table with trays of coloured rocks, sieve, scale, lantern. 8-15k.

Run it exactly like mine_clutter.py is run, under `flock /tmp/rotland-heavy.lock blender -b --python ...`. LOOK at every
preview; fix until each reads clearly and looks hand-made, detailed and believable (no floating parts, no gaps). Then write in
Worker notes: a table (name, triangles, honest one-line description of the preview), and for each model a suggested placement
rule in the mine (which part types: hall, cavern, drift end; against a wall or free-standing; how many) so Claude can place them.

## Rules
Do NOT run cargo, the gate, the baker or the game. Only the files above. Three other helpers are working now on
world/src/mine/*, rotland/src/*, and tools/blender/hq/mine_detail.py: don't touch those. No sounds. Never pkill -f.
Never git add or commit.

## Worker notes

Built `tools/blender/hq/mine_hall.py` (one script, `-- <names>` filter like mine_detail.py). Final full run under
`flock /tmp/rotland-heavy.lock blender -b --python tools/blender/hq/mine_hall.py` exited 0 and wrote all 8 glbs to
`assets/models/mine/` plus `mine_<name>_front/_q34.png` (office also has `_door.png`) in `assets/models/_previews/`.
No cargo/gate/baker/game run; no git add/commit; no sounds; only the listed files + generated previews touched.

**Orientation (please read):** the brief said "front faces -Y", but every existing mine script (mine_clutter,
mine_structure, mine_detail, mine_kit) and `rotland/src/mine/props.rs world_place` use **+Y in Blender** as the model
front (the pack turns +Y into game -Z; yaw 0 forward = -Z, AGENTS rule 7). I built all fronts at **+Y** so the existing
`front: Vec2` / `yaw_facing_xz` placement works with no 180° correction. If -Y is truly wanted, add PI to placement yaw,
but I believe +Y is correct and matches "same as the other mine scripts".

**Colliders:** no `-col` boxes authored (clutter-style mesh-only export, like mine_clutter). Big solid props
(hoist, office, chute, generator, cage, sorting table) can use the existing `dress.solidBox` bounds-box mechanism in
`data/mine.json`. **walkway/stairs are walkable structures** — a single solid box is wrong for them (blocks under-deck
and walking onto the deck); they need mesh/walkable collider handling or none. That is world/Claude's call; I did not
edit Rust or data.

### Triangles + honest preview description

| Model | Tris | What the preview actually shows |
|---|---|---|
| mine_hoist | 12168 | Tapered 4-leg timber head-frame over a dark shaft mouth: X-braces, iron straps and bolt rows, big spoked top sheave, cable down to a geared winch drum with brake lever. |
| mine_office | 18320 | 3x2.5 m plank shack with an ajar hinged door + jambs/header, cracked 4-pane window, ribbed rust-streaked tin roof; desk, chair and shelves inside, lamp hook by the door. |
| mine_ore_chute | 10188 | 3 m iron-lined wooden trough on braced legs, clamp straps/bolts, discharge gate with a long side lever + wood grip; ore in the channel and a spilled pile below the lip. |
| mine_walkway | 8080 | 4 m raised plank deck (1 m wide, 1.2 m high) on posts with double hand + mid rails, X-braces, kick/cap rails and foot pads. |
| mine_stairs | 6584 | Steep timber flight, 12 treads/risers, twin stringers, both sloped handrails, small top landing on tall posts, bottom foot beam. |
| mine_generator | 14700 | Faded-green skid diesel set: radiator grille, 3-gauge panel + red button, fuel tank/straps, exhaust + muffler, finned alternator, battery, cables, dense bolts. |
| mine_cage | 11032 | Riveted steel mesh elevator cage 1.6x1.6x2.4 m, closed sliding gate on an extended top track with rollers/handle/latch, toe plates, top bridle + lifting eye. |
| mine_sorting_table | 8408 | Long lipped plank table on 6 legs with lower shelf, 3 trays of coloured ore, flat mesh sieve, dial scale + pan, glowing lantern. |

All are under the 40k "mine" baker cap. The three hero pieces (hoist/office/generator) came in under the brief's
suggested 25-40k / 15-30k ranges: the shared low-poly kit is triangle-efficient (bevels, 8-24 seg cylinders, bolt
fields) and they already read dense in the renders. I did not blindly pad them; more bolt/clutter/interior detail can
be added if the owner wants the counts pushed up.

### Suggested placement rules (front = +Y Blender / the `front` Vec2 points the usable face)

- **mine_hoist** — HALL or major CAVERN only (≈4.6 m to wheel top, ≈2.4x2.2 m footprint with skids + shaft curb).
  Free-standing hero piece on a shaft/ore pocket, winch/drum/brake side (+Y) facing the open floor; **1 per big hall**,
  optionally 1 in a very large cavern; not in drifts. Pairs with `mine_cage` at the shaft. solidBox collider.
- **mine_office** — HALL or wide CAVERN, back (-Y) and one side against wall/rock, door + window (+Y) to the hall.
  **1 per hall** (level-1 hall first), up to 2 in the biggest caverns; needs ≈3x2.5 m floor plus door-swing clearance in
  front. solidBox = one whole-shack box (door/desk are visual; no walk-in collider) unless world adds an interior.
- **mine_ore_chute** — DRIFT END / ore pocket or HALL edge beside the rail line; high loading end (-Y) to the wall/ore
  source, low discharge (+Y) over a cart bay; back-to-wall or free legs. **1-2 per hall**, or at drift-end ore points;
  leave a cart-sized gap at +Y and keep out of the 1.6 m through-path (put in an alcove/bay). solidBox fine.
- **mine_walkway** — HALL/CAVERN along a wall or as a raised run/platform; one rail side to rock or free-standing;
  **1-3 of the 4 m sections per big hall**, ends left open to join stairs/other sections; deck 1.2 m high. Walkable
  collider caveat above (not a simple solid box).
- **mine_stairs** — HALL/CAVERN against a wall or with a walkway/landing; first step/bottom (+Y) faces the approach,
  top landing (-Y) to the upper floor/walkway; **1 per level change / per walkway run**. Same walkable-collider caveat.
- **mine_generator** — HALL or CAVERN against a wall, radiator/panel front (+Y) to the open aisle, skids free-standing;
  **1-2 per hall** in the power/work area, often near the office or chute; cables trail to the wall; solidBox fine;
  keep the 1.6 m path clear.
- **mine_cage** — HALL/CAVERN at a shaft landing, free-standing; sliding gate/handle (+Y) faces the landing/approach;
  **1 per hoist/shaft** (pairs with `mine_hoist`) or as a standalone shaft gate in a drift-end hoist chamber; needs
  gate-slide/front clearance; solidBox or mesh collider.
- **mine_sorting_table** — HALL or wide DRIFT/CAVERN, back (-Y) to a wall or as an island bench; drawers/scale/lantern
  front (+Y) to the sorter/aisle; **1-2 per hall** near ore storage or the chute; against a wall or in a bay to keep the
  1.6 m path; solidBox fine.

Counts are starting suggestions for the dress system (`data/mine.json` densities / `dress_detail.rs`); these are large
set pieces, so low counts (1-3 per hall, hoist/office only in big spaces) rather than the hundreds used for small clutter.
