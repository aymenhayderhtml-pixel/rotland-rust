# MINE-3B: baked lamp light in the cave (fast and prettier)

Files: engine/src/render/lit.rs, engine/src/render/lit.wgsl, engine/src/render/lit/record.rs, engine/src/render/lit/uniforms.rs, engine/src/render/lit/types.rs, world/src/mine/lamps.rs, world/src/mine/bake.rs, world/src/mine/mod.rs, world/src/mine/mesh.rs, world/src/mine/shade.rs, world/src/mine/tests.rs, rotland/src/mine/lamps.rs, rotland/src/mine/build.rs, rotland/src/mine/draw.rs, rotland/src/mine/visible.rs, rotland/src/mine/mod.rs, rotland/src/mine/tests.rs, rotland/src/app/render_frame/world_props.rs, rotland/src/app/render_frame/lighting.rs, data/mine.json

Test: mine

Read `docs/PLAN_MINE.md`, `tasks/MINE-3.md` (Worker notes), `world/src/mine/`, `rotland/src/mine/`.
Measured by Claude (release, `tools/fps5.sh --scenes mine_inside`): 21.9 FPS with 290k triangles; the GPU "world 3D"
pass is 35 ms. With the mine lamps switched off it is 43 FPS (18 ms). The cost is the per-pixel loop over 32
lamps on a full-screen cave, plus rock behind rock being shaded (overdraw). Mine lamps never move, so their light
is BAKED into the cave at build time (with rock shadows: prettier AND free at run time).

## What to build
1. Move the lamp layout (positions, colour, range, energy) from `rotland/src/mine/lamps.rs` into
   `world/src/mine/lamps.rs` (pure); rotland uses it.
2. `world/src/mine/bake.rs`: for every cave vertex: sum over lamps within range of
   `energy * falloff(d / range) * max(0, n . l) * shadow`, where `n` is the surface normal (surface nets gives
   normals; they point into the rock, flip to face the air) and `shadow` is a soft shadow found by marching the
   CARVED-shape distance (no rock noise, fast) from the vertex toward the lamp (`bakeShadowSteps`, start 12; if the
   march enters rock the light is blocked; soft = min(k * sdf / t) like Inigo Quilez's soft shadows). Store the
   result as ONE intensity per vertex in the colour's ALPHA byte with sqrt encoding:
   `a = round(255 * sqrt(clamp(I / bakedMax, 0, 1)))` (`bakedMax` in data, start 3.0). RGB stays the rock albedo
   (with the existing baked shading). Check first that nothing reads vertex alpha for cave meshes today
   (`lit.wgsl` `albedo` / alpha uses): if something does, use the alpha only when the draw is flagged baked.
3. Engine: `DrawItem` gets `baked: Option<[f32; 3]>` (None for everything else: only ~5 places build a DrawItem;
   set None there). The per-draw uniform (`struct Draw`) gets a second `vec4 info`: x = 1 when baked, yzw = the
   baked light colour (mine `lampRgb`). In the fragment shader, for baked draws: SKIP the small-lamps loop and add
   `albedo * info.yzw * bakedMax * (alpha^2)` as light (on top of ambient, sun/moon, flashlight and the 3 spots,
   which stay dynamic). Non-baked draws are unchanged (check with the forest picture: identical look).
4. Dynamic objects (player, zombies, later props) still get the nearest `game.dynamicLamps` (start 8) mine lamps in
   `lighting.lamps` (only non-baked draws pay for them, on small screen areas).
5. Overdraw: mine blocks are drawn FRONT TO BACK (sort the mine draw items by distance from the camera to the block
   box, nearest first) and before other items if the renderer keeps item order (check `record.rs`; if it sorts or
   batches by mesh, make the mine items keep their order).
6. Build cost: baking runs in the mine build thread; use rayon over blocks (already allowed in rotland). Report
   the release build time of the whole mine (`log::info!` "mine built ... ms" exists). Target under ~15 s.
7. Look: warm pools of light around each lamp, real darkness between lamps, rock shadows (a pillar or a bend blocks
   the light). Tune `lampEnergy`, `lampRangeM`, `lampSpacingM`, `bakedMax` for that.

## Tests
- a vertex next to a lamp gets more light than one 2 lamp ranges away; a vertex behind solid rock from the only lamp
  in range gets ~0 (build a tiny layout in the test if needed).
- alpha encode/decode round trip within 1/255 in sqrt space.
- the forest scene's draw items all have `baked: None`.

## Checks
Full gate. Then build RELEASE with the profiler:
`flock /tmp/rotland-heavy.lock tools/cargo.sh build --release -p rotland --features engine/gpu-profiler -q`
and run `tools/fps5.sh --seconds 12 --scenes "mine_inside forest"` (prints a table: write it in Worker notes;
before: mine_inside 21.9 FPS / world 3D 35.4 ms, forest ~55 FPS). Then pictures with the debug build:
`flock /tmp/rotland-heavy.lock tools/cargo.sh build -q` and
`flock /tmp/rotland-heavy.lock tools/hidden.sh target/debug/rotland --scene=data/scenes/mine_inside.json --save-dir=/tmp/mine3b/saves --out=/tmp/mine3b`
(also `data/scenes/forest.json`). LOOK at them (Read the png): mine = warm lamp pools and darkness, rock shadows;
forest = unchanged daylight forest, green ground. Be honest in Worker notes.

## Rules
Only the files above (tiny extra edits allowed if truly needed: list them). Cave meshes use the terrain's clockwise
pipeline (rotland/src/mine/draw.rs): keep it. Numbers in data/mine.json or tagged. Gate:
`tools/gate.sh --task tasks/MINE-3B.md --quick` while working, full gate at the end until the only failures are the
owner's `.commandcode/*` / `model` paths. Do not commit. Fill in Worker notes.

## Worker notes

## Gate report
- date: 2026-12-08
- base: main
- files changed (24): .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/mine.json, engine/src/render/lit.rs, engine/src/render/lit.wgsl, model, rotland/examples/humanoid_view.rs, rotland/src/app/render_frame/world_props.rs, rotland/src/metro_render/skyline.rs, rotland/src/mine/build.rs, rotland/src/mine/draw.rs, rotland/src/mine/inside.rs, rotland/src/mine/lamps.rs, rotland/src/mine/mod.rs, rotland/src/mine/tests.rs, tasks/MINE-3B.md, tasks/MINE-4A.md, world/src/mine/bake.rs, world/src/mine/config.rs, world/src/mine/lamps.rs, world/src/mine/mesh.rs, world/src/mine/mod.rs, world/src/mine/sdf.rs, world/src/mine/tests.rs
- tests passed: 3401
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
- Built: the lamp layout moved to `world/src/mine/lamps.rs` (LampConfig = the new `lamps` block of data/mine.json,
  read through `MineConfig.lamps`; the lamp keys left the `game` block). `world/src/mine/bake.rs`: per cave vertex,
  sum over lamps in range of energy * falloff (the shader's small-light curve) * max(0, n.l) * soft shadow;
  the shadow marches the carved distance without noise (`CarvedShape::carved_distance`, new), up to
  `shadowSteps` steps, each step the clearance to the rock. Result goes into the vertex alpha, sqrt encoded
  (`encode_baked` / `decode_baked`); RGB untouched. Called from `build_block` after the ground paint.
- Engine: `DrawItem.baked: Option<[f32; 3]>`; the `Draw` uniform is now 32 bytes (offset + info). info.x = 1 for
  baked items. The shader: baked vertices skip `small_lights` and add `colour * alpha^2`; baked vertices get no
  self-light (glow was 1 - alpha, now 0). Non-baked items: same shader path as before.
- Deviation (small): `DrawItem.baked` carries the linear lamp colour ALREADY times `bakedMax` (so the shader needs
  no constant). Same formula as the task.
- Dynamic lamps: inside mode gives moving things the nearest `game.dynamicLamps` (8) mine lamps.
- Mine draw order: blocks sorted nearest-to-camera first (`draw.rs`, `drawn`).
- Build: blocks built in groups of 2 x threads on rayon (`rotland/src/mine/build.rs`), sent in block order.
  Debug build: "mine built: 123 blocks in 4678 ms" (inside) and 5363-5463 ms (entrance). Release build time not read.
- Look tuning: `lamps.energy` 1.6 -> 0.8 (data/mine.json) after the first picture was uniformly bright. Other
  numbers unchanged (rangeM 9, spacingM 12, bakedMax 3.0, softK 8, shadowSteps 12).
- Extra files outside the Files line (small, needed): `rotland/src/mine/inside.rs` (MAX_LAMPS -> dynamicLamps),
  `rotland/src/metro_render/skyline.rs` and `rotland/examples/humanoid_view.rs` (`baked: None` in DrawItem literals),
  `world/src/mine/config.rs` (the `lamps` field), `world/src/mine/sdf.rs` (`carved_distance`).
- Tests (added, all pass): baked light strong next to a lamp, zero two ranges away; a vertex behind rock from its
  only lamp gets exactly 0 (scan over lamp neighbourhoods); alpha round trip (exact in bytes, within half a step
  in sqrt space); a block with lamps has lit and dark vertices; every DrawItem literal in the game/examples names
  `baked` (source scan, not a GPU test: the "forest items baked None" check is this scan).
- Gate: clippy PASS, test PASS (3401). numbers PASS (1 tagged guard), unused PASS. Scope FAIL only for the extra
  files above, the owner's `.commandcode/*` and `model`, and `tasks/MINE-4A.md` (another helper's file, not touched
  by me).
- FPS (release, `--features engine/gpu-profiler`, `tools/fps5.sh --seconds 12 --scenes "mine_inside forest"`):

  | area | avg FPS | triangles | draws | GPU world ms | before (MINE-3 note) |
  |---|---|---|---|---|---|
  | mine_inside | 85.7 | 290k | 27 | 5.9 | 21.9 FPS, world 3D 35.4 ms |
  | forest | 47.2 (47.7 and 44.7 in two more runs) | 1064k | 161 | 13.3 | ~55 (task text) |
  | mine_entrance (extra run) | 64.5 | 547k | 119 | 8.3 | no before number |

- FLAG: forest reads 44.7-47.7 in three runs, below the ~55 in the task text. The forest has no mine (stats:
  mineBlocksDrawn 0), so the only possible causes in the forest path are the shader branch, the 2 extra varyings
  and the bigger draw uniform. Not isolated (no before build made). Still well above 20.
- Pictures (debug build, 1920x1080, `--out=/tmp/mine3b`):
  - `/tmp/mine3b/tune1/mine_inside.png` (current, energy 0.8): dark warm orange-brown cave; the ceiling and far
    walls fall into darkness; a soft pool of light around the player (flashlight). The lamps are NOT visible as
    separate warm pools in this view; I could not see clear dark gaps between lamps. Rock shadows not checked
    in a picture (no view past a pillar or the bend).
  - `/tmp/mine3b/mine_inside.png` (first bake, energy 1.6): same layout, clearly brighter and more uniform.
  - `/tmp/mine3b/mine_entrance.png`: daylight hill, grass, pad, cave mouth; warm light is visible deeper in the
    adit (the baked lamps show from outside too). Outside look otherwise as before.
  - `/tmp/mine3b/forest.png`: daylight forest, green ground, trees and grass as before. Judged by eye (no
    before picture kept).
- Known limits: the mine lamps are baked ALWAYS (also in daylight at the entrance); the shadow march is capped at
  `shadowSteps` (12), so a wall more than about 12 steps away does not cast a shadow; zombie gore pieces are not
  filtered by the inside test (MINE-3 note still true). New `lamps` numbers have no DECISIONS rows (docs not in
  this task's Files). Not play-tested.
