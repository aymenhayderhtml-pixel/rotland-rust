# MINE-8A: mine detail kit 2 (Blender only, no Rust, no build)

Files: tools/blender/hq/mine_detail.py, assets/models/mine/mine_stalactites.glb, assets/models/mine/mine_lagging.glb, assets/models/mine/mine_vent_pipe.glb, assets/models/mine/mine_chain.glb, assets/models/mine/mine_bucket.glb, assets/models/mine/mine_puddle.glb, assets/models/mine/mine_rocks_small.glb, assets/models/mine/mine_brace.glb, assets/models/mine/mine_lantern_floor.glb

Test: none

Copy the style and helpers of tools/blender/hq/mine_clutter.py and mine_kit.py (HQ kit, materials named by colour,
per-face tones, previews into assets/models/_previews). Read the `blender-art` skill notes in .claude/skills if present.
The mine is the most detailed place in the game: be generous (budget category "mine" 40000 tris per model).

Make one script `mine_detail.py` that writes these models (exact names; another helper places them by these names):
- mine_stalactites: cluster of 5-9 rock spikes hanging DOWN from origin (origin = ceiling point), 0.3-1.2 m long. 6-12k tris.
- mine_lagging: wall panel of 6-8 rough horizontal planks between two posts, 2.4 m wide x 1.8 m high, back face at y=0 (goes against a wall), nails, cracks, one broken plank. 4-8k.
- mine_vent_pipe: 4 m long ventilation duct (canvas/metal, ribbed every 0.5 m), along +X, hung by two straps from origin height. 4-8k.
- mine_chain: 1.5 m hanging chain of links with a hook, origin at top. 2-5k.
- mine_bucket: metal bucket with handle, dents. 1.5-3k.
- mine_puddle: flat irregular water puddle 1.5 x 1 m, 1 cm thick, dark blue-grey glossy colour, with a few small pebbles. 1-3k.
- mine_rocks_small: scatter of 10-20 small fallen rocks/gravel in a 1.5 m circle, on the floor. 4-8k.
- mine_brace: diagonal wooden brace (corner prop) 1.6 m, with iron plates and bolts. 2-4k.
- mine_lantern_floor: old oil lantern standing on the floor, glass + metal cage. 2-4k.
Origins: on the floor at the base centre unless said otherwise. Units metres, +Z up in Blender (same as other mine scripts).

Run: `flock /tmp/rotland-heavy.lock blender -b --python tools/blender/hq/mine_detail.py` (check how mine_clutter.py is run
and copy that exactly). LOOK at every preview image and fix until each reads clearly as the object. Write in Worker notes a
table: name, triangles, honest one-line description of the preview.

## Rules
Do NOT run cargo, the gate, the baker or the game (Claude bakes once at the end). Only these files. No sounds. Never pkill -f,
never git add/commit. Two other helpers are editing Rust files now; don't touch them.

## Worker notes

Script: `tools/blender/hq/mine_detail.py` (one script, all nine models; rebuild only some with
`flock /tmp/rotland-heavy.lock blender -b --python tools/blender/hq/mine_detail.py -- mine_chain mine_bucket`).
All nine previews were rendered and looked at; each reads clearly as its object.

| model | tris | honest preview description |
|---|---|---|
| mine_stalactites | 6760 | Dense cluster of grey rock spikes of different lengths hanging from a jagged ceiling lump, plus thin soda straws and wet drip bulbs; reads clearly as hanging stalactites. |
| mine_lagging | 5236 | Wall panel of rough horizontal boards between two timber posts, with nails, knots, cracks, one sagging broken board with splinters and a pulled nail; reads as old lagging. |
| mine_vent_pipe | 5728 | 4 m ribbed canvas duct along X, two strap hangers going up to ceiling plates, bolted end flanges, rivet rows and stitched canvas patches; reads as a ventilation duct. |
| mine_chain | 2140 | 1.5 m chain of interlocking oval links, an eye at the top and a J hook with barb and collar at the bottom; reads as a hanging chain (thin, like a real chain). |
| mine_bucket | 1694 | Dented metal bucket with two hoops, rim and foot rings, a riveted side seam and a wire handle on mounts; reads clearly as a bucket. |
| mine_puddle | 1354 | Flat irregular dark blue-grey water patch with two smaller overlapping pools and a few pebbles along the rim; reads as a puddle, best from above. |
| mine_rocks_small | 6128 | Scatter of 12 lumpy rocks, 20 gravel bits, 8 flat chips and dust patches inside a 1.5 m circle; reads as fallen rubble. |
| mine_brace | 2048 | Corner prop: post, top beam, big diagonal and a knee brace, iron plates with bolts, band straps, split end with wedges and a foot stone; reads as a timber corner brace. |
| mine_lantern_floor | 2444 | Old oil lantern: round foot, fuel tank with knurled wick knob, warm glass globe inside an iron cage, hood, chimney and bail handle with ring; reads clearly as a lantern. |

Wiring notes for Claude:
- Origins: floor at the base centre for lagging, bucket, puddle, rocks_small, brace and lantern
  (the lagging's back face is at y = 0, so it sits against a wall). mine_stalactites has its origin at
  the ceiling point and hangs down (z <= 0). mine_chain has its origin at the top eye. mine_vent_pipe
  has its origin at hanger height (z = 0 = ceiling plate top; the duct axis is at z = -0.55).
- No colliders and no marker empties were added (none were asked for). If the lantern should carry a
  `light` empty like mine_lamp, say so and I'll add it.
- All models are single joined meshes exported to assets/models/mine/mine_<name>.glb; previews in
  assets/models/_previews/mine_<name>_<view>.png.
- The script has a BUDGET table with the task's triangle ranges and prints OK / OUTSIDE per model.
