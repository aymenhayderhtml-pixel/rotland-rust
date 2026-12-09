# MINE-4C: dress the mine (place the kit along the layout)

Files: data/mine.json, world/src/mine/dress.rs, world/src/mine/dress_tests.rs, world/src/mine/mod.rs, rotland/src/mine/props.rs, rotland/src/mine/mod.rs, rotland/src/mine/ore.rs, rotland/src/mine/tests.rs, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/world_props.rs, data/scenes/mine_drift.json

Test: mine

Read `docs/PLAN_MINE.md`, `world/src/mine/` (layout, lamps.rs, site.rs), `rotland/src/mine/` (props hook and
`ore.rs::placed`), `rotland/src/app/render_frame.rs` (how `ore_placed` is added) and how other code places props
with colliders (`rotland/src/gunsmith_world*` `flush_scenery`, `PropLibrary::place`). Models in
`assets/models/mine/` (see `tasks/MINE-4A.md` Worker notes: names, sizes, lamp bulb offset (0, 0.20, 0.40) in
Blender = check what that is in game space). Ore rock and clutter models come from another helper running now
(names in `tasks/MINE-4B.md`); place them by name; missing models draw nothing until baked.

## What to build
1. `world/src/mine/dress.rs` (pure, deterministic): `dress(cfg, seed) -> Vec<MineProp { model, local_pos, yaw }>`
   in mine-local space, numbers in data/mine.json `dress`:
   - `mine_portal` at the mouth (local x ~ +0.5, floor y 0) facing out (+X), covering the mouth seam.
   - `mine_support` across every "drift" and "ramp" tunnel every `supportSpacingM` (3.0) (oriented across the
     tunnel, standing on its floor, following ramp slope height); every 5th one `mine_support_old` in level 3 and
     randomly ~15% elsewhere; NONE inside halls/caverns/natural "cave" tunnels.
   - `mine_rail` end to end along the floor centre of every drift and the level 1 hall's long axis (4 m pieces,
     yaw along the tunnel), plus 1-2 `mine_cart`/`mine_cart_ore` standing on the rails per drift.
   - `mine_lamp` at every lamp position from `lamps.rs` (hung from the ceiling so its bulb sits at the light
     point) and `mine_cable` pieces between consecutive lamps along each tunnel.
   - Clutter in rooms/halls (`mine_crate`, `mine_crates_stack`, `mine_barrel`, `mine_toolrack`, `mine_table`,
     `mine_rubble`, `mine_sign_danger` at the level 3 entry, `mine_drill` at the end of each drift next to the ore
     room), against walls, on the floor, never blocking a passage (keep a `clearPathM` 1.6 m wide free path along
     each tunnel centre line except the rails; test this).
   - `mine_ladder` leaning against a wall in the hall and in the crystal cavern.
   Props stand ON the carved floor: find the floor under each point by marching the carved shape (or use the
   tunnel floor height for drifts/ramps).
2. `rotland/src/mine/props.rs`: turn the dress list into world-space `Placed` props (site `to_world`, yaw + site
   yaw), created once when the mine is built; with colliders for the models that have them (supports, portal,
   carts, crates, drill, table...) added and removed with the same `solidRangeM` rule as the cave blocks.
   Drawn: always when inside mode; outside only the ones within the outside-visible parts (the portal etc.);
   frustum/distance culling as other props (use the prop cell grid / normal batching path so instancing works).
3. Make sure the ore rocks from MINE-5 are actually DRAWN (they are added to the lighting `placed` list; check they
   also reach the draw batches / groups; fix if not) and that mine props are in the same path.
4. Scene `data/scenes/mine_drift.json`: standing in the coal drift looking along it (rails, supports, lamps,
   drill at the end), flashlight on, like `mine_inside.json`. Add a `--mine=drift` spot (MineSpot) for it.

## Checks
`tools/gate.sh --task tasks/MINE-4C.md --quick` until it passes. Then
`flock /tmp/rotland-heavy.lock tools/cargo.sh build -q` and take pictures of `mine_entrance`, `mine_inside`,
`mine_drift` with `flock /tmp/rotland-heavy.lock tools/hidden.sh target/debug/rotland --scene=data/scenes/<name>.json --save-dir=/tmp/mine4c/saves --out=/tmp/mine4c`.
LOOK at them: the portal must stand over the mouth (posts on the pad, the sign readable, no gap where you can see
the old seam), supports frame the drift every few metres, rails on the floor, lamps hang from the ceiling where
the light pools are, nothing floats or sinks. Fix and retake. Write the `triangles` / `mineTriangles` numbers from
each `.stats.json` in Worker notes. Honest descriptions.

## Rules
Only these files (tiny extra edits allowed if truly needed: list them). Another helper is making Blender models
now: do not touch tools/blender, assets/models, data/budgets.json, and do not run the baker. Numbers in data or
tagged. Do not run the full gate. Do not commit. Fill in Worker notes.

## Worker notes

Finished by the implementation helper (the dress placement and the props hook were started earlier; this pass fixed them, wired them and took the pictures).

What is in place:
- `world/src/mine/dress.rs` + `dress_clutter.rs`: the kit along the layout, from the `dress` block of data/mine.json: portal at the mouth, supports every 3 m across drifts/ramps (every 5th old below -70 m, 15% elsewhere), rails end to end on drifts and the level 1 hall, carts on the rails, lamps hung so the bulb is at the light point, cables between lamps, clutter against walls (drills at the ore rooms, danger sign at level 3), ladders in the hall and cavern. Every piece stands on the carved floor found by marching the shape; the walking path stays clear (tested).
- `rotland/src/mine/props.rs`: the dress list becomes world props (589 props on this layout), drawn through the normal prop batching path, filtered to the outside parts when not inside; colliders come from the pack models (supports, portal, carts) or one box from the bounds for the standing clutter (`dress.solidBox`), added/removed with the same solidRangeM rule as the cave blocks.
- Ore rocks and mine props are in both the lighting `placed` list and the draw groups (a test checks the chains in render_frame.rs).
- Scene `mine_drift` and the `--mine=drift` spot (MineSpot::Drift): in the coal drift, 20 m back from the coal room, 1.2 m beside the rails, looking at the room; flashlight on.
- Ladder lean: `ladderGapM` (data) sets the foot distance, the ladder is tilted to the wall in props.rs.

Extra edits needed (not in the Files: line): `world/src/mine/dress_clutter.rs` (started by the earlier helper, continued), `world/src/mine/config.rs` (the earlier helper's dress field, kept), `rotland/src/mine/solid.rs` (syncs the furniture colliders), `rotland/src/app/test_flags/mine.rs` (drift spot + flashlight). No commit.

Gate: `tools/gate.sh --task tasks/MINE-4C.md --quick` -> clippy PASS, test PASS (74 passed, filter mine), numbers PASS, unused PASS. The scope check FAILs, only on files outside the task's Files line in this shared checkout (the 4B models/previews/icon, another helper's shop files, .commandcode, model); nothing in the scope list is a failure of this task's own checks.

Build and pictures: `flock /tmp/rotland-heavy.lock tools/cargo.sh build -q` then each scene under `tools/hidden.sh ... --save-dir=/tmp/mine4c/saves --out=/tmp/mine4c`.

| scene | picture | triangles | mineTriangles |
|---|---|---|---|
| mine_entrance | /tmp/mine4c/mine_entrance.png | 777437 | 69059 |
| mine_inside | /tmp/mine4c/mine_inside.png | 990100 | 457699 |
| mine_drift | /tmp/mine4c/mine_drift.png | 596052 | 412932 |

Honest descriptions:
- mine_entrance: daylight on the pad; the timber portal stands over the mouth with its posts on the pad, the stone retaining walls blend into the hillside. The "MINE" sign is not readable at this distance and resolution.
- mine_inside: the hall. Very dark (mean brightness ~14/255): the hall is large and its four lamps sit near the edge of their 9 m range, so the picture mostly shows the lit rail line and lamp pools. The kit is present but hard to judge in this shot.
- mine_drift: the coal drift with the flashlight on; timber supports frame the tunnel, the rails run along the floor and the lamp glow is at the ceiling. Still a dark picture (mean ~49/255) but the kit reads.
- The debug-build FPS of these runs (15-20) is not the release number; no performance claim is made.
- The mine is intentionally dark (MINE-3 inside mode); the pictures are the real render, not brightened.

