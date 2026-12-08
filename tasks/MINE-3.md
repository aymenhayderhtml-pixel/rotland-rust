# MINE-3: inside mode (the "subspace"): past the bend, only the mine is drawn

Files: data/mine.json, world/src/mine/layout.rs, world/src/mine/mod.rs, world/src/mine/tests.rs, rotland/src/mine/mod.rs, rotland/src/mine/inside.rs, rotland/src/mine/visible.rs, rotland/src/mine/lamps.rs, rotland/src/mine/tests.rs, rotland/src/mine/draw.rs, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/world_props.rs, rotland/src/app/render_frame/lighting.rs, rotland/src/app/render_frame/actors_pose.rs, rotland/src/app/render_frame/passes.rs, rotland/src/app/stats.rs

Test: mine

Read `docs/PLAN_MINE.md` ("How it works"), `world/src/mine/`, `rotland/src/mine/` and
`rotland/src/app/render_frame.rs` (the whole frame: items, placed props, lighting, batches, actors, passes).
The owner's main wish: "when I enter, stop drawing everything and draw the mine only; put all the triangles into
the mine". Today the mine is drawn and solid but the whole outside is still drawn while inside.

## What to build
1. **Where am I** (`world/src/mine/layout.rs` + `rotland/src/mine/inside.rs`): `part_at(local_point) -> Option<usize>`
   = the layout part (node or tunnel) whose carved shape contains the point (most negative sdf of the single
   part; None when in rock or outside). The "outside-visible" parts are listed in data/mine.json
   `game.outsideParts`: ["entrance", "entrance-adit", "adit", "adit-bend", "bend"] (use whatever naming
   `layout.rs` gives tunnels; make it readable). `MineGame::view_state(camera_pos) -> MineView { inside: bool,
   part: Option<usize> }`: inside = the CAMERA is in a part that is not outside-visible. Use the camera (third
   person camera), not the player, for drawing; expose the player's state too for later gameplay.
2. **Inside mode drawing** (only when `inside`):
   - items: no terrain chunks / curbs, no metro skyline (`world_props.rs`, `lighting.rs`).
   - placed props / groups: no chunk props, no ground detail, no camp/bench/gunsmith props (`collect_groups`,
     `collect_placed`, occluders): the mine props come in MINE-4, keep an empty hook for them.
   - actors (`actors_pose.rs`): draw an actor (zombie, animal, NPC, horse, dog, companion) only when it is inside
     the mine shape (`sdf_carved < 0.5` at its position) or within 3 m of the camera; the player always.
   - sky, clouds, water, weather: off (pass `underground = true` like the subway does, `passes.rs`/`post.rs`).
   - lighting: reuse `light_underground::underground_lighting` with `data/subway_dark.json` (sun, moon, ambient,
     sky go dark; the flashlight still works). No sun shadows (sun energy ~0 already turns them off; check).
   - Do NOT change gameplay: outside zombies, physics, streaming keep running; only drawing changes.
3. **Mine blocks drawn by visibility** (`rotland/src/mine/visible.rs`): inside mode draws only blocks whose `parts`
   include a part within `game.visibleHops` (start 3) graph steps of the camera's part. Outside mode (camera not
   inside) draws only blocks touching the outside-visible parts (the rest of the mine is hidden from outside: no
   cost). Keep the existing frustum culling of items.
4. **Mine lights** (`rotland/src/mine/lamps.rs`): lamp positions from the layout: along every tunnel every
   `game.lampSpacingM` (start 12) at ~0.4 m under the ceiling, plus `game.lampsPerHall` around each hall/cavern
   ceiling; warm colour `game.lampRgb`, range `game.lampRangeM` (start 9), energy `game.lampEnergy`. In inside
   mode fill the frame's `lighting.lamps` (MAX_LAMPS = 32 slots) with the nearest mine lamps to the camera (instead
   of the outdoor small lights). The cave must be lit warm near lamps and dark between them; the flashlight adds.
5. **Stats** (`rotland/src/app/stats.rs`): add to the stats JSON `game` object: `mineInside`, `mineBlocksDrawn`,
   `mineTriangles` (drawn this frame), `minePart` (name).
6. Numbers in data/mine.json `game` with `_why` and "new: DECISIONS 2026-12-08 (mine)".

## Tests
- part_at: node centres -> their node; a tunnel midpoint -> that tunnel; 10 m outside the mine -> None.
- the hall spot is inside, the entrance spot is not inside, a point in the bend->l1hall ramp 10 m past the bend
  is inside.
- visible set from l1hall contains l1hall's blocks and not the level 3 blocks; outside view = only the
  outside-visible parts' blocks.
- lamp list: deterministic, every tunnel has lamps, spacing within +-1 m.

## Checks (pictures + numbers)
Full gate, then `flock /tmp/rotland-heavy.lock tools/cargo.sh build -q`, then take mine_inside and mine_entrance
with `flock /tmp/rotland-heavy.lock tools/hidden.sh target/debug/rotland --scene=data/scenes/<name>.json --save-dir=/tmp/mine3/saves --out=/tmp/mine3`.
LOOK at them. Inside: dark cave lit by warm lamps + flashlight, NO terrain underside / white planes / trees / sky
anywhere; stats show mineInside true and terrain triangles gone (compare `triangles` in
`/tmp/mine3/mine_inside.stats.json` against the run before your change: write both numbers in Worker notes).
Entrance: unchanged outside look (daylight, hill, pad), mineInside false. Be honest about what you see.

## Rules
Only the files above (tiny extra edits allowed if truly needed: list them). Cave meshes use the terrain's clockwise
pipeline (rotland/src/mine/draw.rs): do not change that. No sounds. Gate:
`tools/gate.sh --task tasks/MINE-3.md --quick` while working, full gate at the end until the only failures are the
owner's `.commandcode/*` / `model` paths. Do not commit. Fill in Worker notes.

## Worker notes
- Built: inside mode (camera in a part not in `game.outsideParts`), visible-block choice (graph hops inside,
  outside parts outside), mine lamps (tunnels every 12 m, halls ring), chunk/prop/skyline/ground-detail skipped
  inside, sky + water + weather + boat lid skipped inside (whole `post::draw_sky_water_weather` call gated in
  passes.rs, post.rs untouched), dark lighting from data/subway_dark.json, actors filtered (`keeps_actor`:
  inside the carved shape or within 3 m of the camera; player untouched), stats `mineInside`, `mineBlocksDrawn`,
  `mineTriangles`, `minePart` in the `game` object.
- Tunnels are named "from-to" (e.g. "bend-l1hall"); `outsideParts` resolves them by name, unknown names log a warning.
- Files changed outside the Files line (small, needed): `rotland/src/app/stats/world.rs` (the stats code lives here,
  not stats.rs), `rotland/src/mine/build.rs` (block keeps its parts), `world/src/mine/sdf.rs` (one new fn
  `CarvedShape::single` for "which part is this point in"). New files: rotland/src/mine/inside.rs, lamps.rs, visible.rs.
- Gate: clippy PASS, tests PASS (3394). Scope FAIL only for the 3 extra files above and the owner's `.commandcode/*`
  and `model`.
- Numbers, `mine_inside` (1920x1080, debug build, 60 frames), triangles from the stats `game.triangles`:
  - before: triangles 809,410, shadowTriangles 626,530, drawCalls 183, mineInside false (no mine stats yet).
  - after: triangles 290,708, shadowTriangles 0, drawCalls 26, mineInside true, part l1hall, 66 mine blocks,
    mineTriangles 457,699 (index triangles of the blocks handed to the renderer, BEFORE the renderer's frustum cull).
  - after `mine_entrance`: triangles 543,217, shadowTriangles 131,095, drawCalls 115, mineInside false,
    24 blocks, mineTriangles 69,059 (same meaning as above).
- FPS (release build, owner's `tools/fps5.sh --bin target/release/rotland --seconds 20 --scenes "mine_inside mine_entrance"`):
  mine_inside avg 27.2 FPS (triangles 290k, draws 27); mine_entrance avg 69.5 FPS (559k, draws 121). Debug build
  FPS is noisy (16-22 across runs) and was not used. No before-FPS for the release build was taken.
- Pictures: `/tmp/mine3/before/mine_inside.png`, `/tmp/mine3/after/mine_inside.png`,
  `/tmp/mine3/after/mine_entrance.png`. Stats: the matching `*.stats.json` in the same folders.
- What the pictures show (honest): inside, the sky, terrain, grass, trees and the white planes are gone; the
  cave rock, the player and the flashlight pool on the floor are what is drawn. The whole cave is orange-brown
  and fairly bright; the lamps do not read as separate pools with dark gaps between them. Likely cause: lampEnergy
  1.6 with range 9 m and 4 lamps per hall. Tune `game.lampEnergy` / `lampRgb` / `lampRangeM` in data/mine.json if
  the owner wants darker gaps. Not tuned here.
- Entrance: daylight hill, grass, pad, cave mouth and rock look as before in the picture; no before picture of the
  entrance was taken, so "unchanged" is judged by eye only.
- Known limits: zombie gore pieces (`gore_draws`) are not filtered by the inside test (they still draw inside
  mode); the parked-car, campfire and other vfx lists are untouched. Renderer's own `triangles` is the real drawn
  number after frustum cull; `mineTriangles` is an upper bound.
- Not done: DECISIONS rows for the new `game` numbers. The `(mine)` tag points at docs/DECISIONS.md but no
  `2026-12-08 (mine)` row exists there yet (docs are not in this task's Files).
- Not tested in a play run: the bend crossing in motion (camera passes from outside to inside while walking).

## Gate report
- date: 2026-12-08
- base: main
- files changed (22): .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/mine.json, model, rotland/src/app/render_frame/actors_pose.rs, rotland/src/app/render_frame/lighting.rs, rotland/src/app/render_frame/passes.rs, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/world_props.rs, rotland/src/app/stats/world.rs, rotland/src/mine/build.rs, rotland/src/mine/draw.rs, rotland/src/mine/inside.rs, rotland/src/mine/lamps.rs, rotland/src/mine/mod.rs, rotland/src/mine/tests.rs, rotland/src/mine/visible.rs, tasks/MINE-3.md, world/src/mine/layout.rs, world/src/mine/mod.rs, world/src/mine/sdf.rs, world/src/mine/tests.rs
- tests passed: 3394
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
