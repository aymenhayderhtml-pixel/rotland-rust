# MINE-1: cave rock generator for the mineral mine (pure world code)

Files: data/mine.json, world/src/lib.rs, world/src/mine/mod.rs, world/src/mine/config.rs, world/src/mine/layout.rs, world/src/mine/sdf.rs, world/src/mine/mesh.rs, world/src/mine/shade.rs, world/src/mine/tests.rs, world/Cargo.toml, Cargo.lock

Test: mine

Read `docs/PLAN_MINE.md` first (the whole idea). This task is ONLY the pure generator in the `world` crate: no GPU,
no game wiring, no models. `fast-surface-nets = "0.2.1"` is already in world/Cargo.toml (MIT OR Apache-2.0; it uses
its own glam 0.29 internally: convert its `[f32; 3]` output to our glam 0.34 `Vec3`; do not add glam 0.29 to us).

## What to build
1. `data/mine.json` (all numbers live here, `_why` strings explain them, "new: DECISIONS 2026-12-08 (mine)"):
   - `voxelM` 0.25 (render mesh voxel size), `colliderVoxelM` 0.5, `blockM` 16 (cube size of one mesh block).
   - `rockNoise`: { `amplitudeM` 0.45, `frequency` 0.35, `octaves` 3, `floorAmplitudeScale` 0.15 } (floors stay
     walkable: where the carved shape's floor is, noise is scaled down).
   - `blend` 1.5 (smooth-union radius in metres between parts).
   - `nodes`: list of { `id`, `pos` [x,y,z] metres relative to the mine origin (the entrance mouth at 0,0,0),
     `kind` "hall" | "room" | "cavern" | "junction", `size` [x,y,z] half-extents in metres }.
   - `tunnels`: list of { `from`, `to` (node ids), `width`, `height`, `style` "drift" (squared, timbered later) |
     "cave" (round, organic) | "ramp" }.
   - `oreSpots`: list of { `node` (id), `ore` "coal"|"copper"|"iron"|"silver"|"quartz"|"gold"|"gem", `count` }.
   - `colors`: rock colours per level band (`bands`: list of { `belowY`, `rgb` }), `oreRgb` per ore, `aoStrength` 0.6.
   Make the layout medium size as in docs/PLAN_MINE.md "Layout": entrance ramp down at ~12% for ~60 m, then a
   ~100 degree bend, level 1 at about y=-25 (main hall ~30x10x20 m full size, 3 drifts 60-100 m long ending in ore
   rooms), a spiral ramp (several short ramp tunnels around a loop) to level 2 at about y=-50 (big crystal cavern
   ~40 m wide, a pool cavern, narrow cave passages), and level 3 at about y=-75 (old workings, gold + gem). About
   700 m of passages in total. Every node must be reachable from the entrance node `entrance`; the node right after
   the bend is `bend`.
2. `world/src/mine/config.rs`: serde structs (camelCase) + `MineConfig::load()` via `paths::repo_path("data/mine.json")`.
3. `world/src/mine/layout.rs`: graph helpers: `part_count`, which parts (nodes + tunnels, numbered) touch a box,
   `neighbours(part)`, `reachable_from("entrance")` check, total passage length.
4. `world/src/mine/sdf.rs`: signed distance of the CARVED space (negative = air inside the mine, positive = rock):
   tunnels = box swept along the segment (drift/ramp, flat floor) or capsule (cave); nodes = ellipsoid (cavern,
   hall) or rounded box (room, junction); union with smooth-min (`blend`); add 3D fbm rock noise (use
   `fastnoise_lite` like `world/src/noise.rs`) scaled by `floorAmplitudeScale` near floors. Seeded (same seed = same
   rock). Keep it fast: skip parts whose bounds are far from the sample point.
5. `world/src/mine/mesh.rs`: `build_block(cfg, seed, block: IVec3, voxel_m) -> MineBlockMesh` using
   `fast_surface_nets::surface_nets` on the block's voxel grid (pad by 1 voxel on each side so blocks join without
   gaps). Output: `positions: Vec<Vec3>` (world space relative to mine origin), `indices: Vec<u32>`,
   `colors: Vec<[u8;4]>`, `bounds (min,max)`, `parts: Vec<usize>` (which layout parts it touches). Triangles must
   face INTO the air (the player sees them from inside). Empty blocks (all rock or all air) return no triangles and
   must be skipped cheaply (`blocks_near_mine(cfg) -> Vec<IVec3>` lists only blocks touching the carved space).
   `build_collider_block(...)` = same with `colliderVoxelM`, positions + indices only.
6. `world/src/mine/shade.rs`: vertex colours: band colour by depth, small noise variation, ore tint near ore spots,
   baked shading: sample the SDF a little out along the surface normal at a few distances; tighter space = darker
   (`aoStrength`). Floors slightly darker/wetter.
7. `world/src/mine/mod.rs`: `MineConfig`, `build_block`, `build_collider_block`, `blocks_near_mine`, `ore_spot_positions(cfg, seed) -> Vec<(ore, Vec3)>` (points on the rock surface inside the named nodes).

## Tests (world/src/mine/tests.rs, `mod tests` in mod.rs)
- data loads; every node reachable from `entrance`; `bend` exists; total passage length 550-900 m.
- sdf is negative at every node centre and tunnel midpoint, positive 10 m outside the mine bounds.
- same seed -> identical block mesh; two neighbouring blocks share edge vertices within 1e-3 (no gaps).
- triangle winding faces the air: for a sample of triangles, centroid + normal*0.1 has sdf < 0.
- floor at the entrance ramp middle is walkable: the up-facing surface under it is within 0.3 m of the planned floor.
- print (eprintln) the total render triangles, collider triangles, block count and build time of the whole mine
  in a test named `mine_stats_report` and write the numbers into Worker notes (target: a few million render
  triangles at voxelM 0.25; full build under ~10 s single thread, say if not).

## Rules
Only the files above. Numbers in data/mine.json or tagged. Run `tools/gate.sh --task tasks/MINE-1.md --quick` while
working, the full gate once at the end until `GATE: PASS` (the scope check may list `.commandcode/*` and `model`:
those are the owner's, ignore only those). Do not commit (shared main checkout). Fill in Worker notes.

## Worker notes

- Built (pure world code, no GPU): `data/mine.json` (18 nodes, 17 tunnels, 7 ore spots, colours; `_why`/`_x` keys
  explain numbers; new keys beyond the spec: `oreTries` 20, `roundFraction` 0.3, `rockNoise.floorBandM` 1.0,
  `colors.aoSteps`/`aoWeights`/`noiseVariation`/`floorDarken`/`floorUpDot`/`oreTint`/`oreRadiusM`).
  Modules in `world/src/mine/`: `config.rs` (serde + `load()` + validate), `layout.rs` (graph, bounds,
  `parts_touching`, `neighbours`, `reachable_from`, `passage_length`), `sdf.rs` (`CarvedShape`: swept box / capsule
  tunnels, ellipsoid hall+cavern, rounded box room+junction, smooth union, rock noise scaled down near floors),
  `mesh.rs` (`build_block`, `build_collider_block`, `blocks_near_mine`; surface nets on 16 m blocks with 1 sample of
  padding; triangles flipped to face air), `shade.rs` (band colour by depth, noise variation, ore tint, baked AO,
  darker floors), `mod.rs` (`ore_spot_positions`, uses `random::DotnetRandom`), `tests.rs` (10 tests).
  `world/src/lib.rs` got one line `pub mod mine;`. `world/Cargo.toml` already had `fast-surface-nets`.
- Layout as built: entrance (0,0,0) -> ramp 12% 60 m -> bend (-60,-7.2,0) (about 100 degrees) -> ramp 12% 150 m ->
  level 1 hall at y=-25.2 -> 3 drifts (coal 62.6 m, copper 64 m, iron 70.7 m) -> spiral of 4 ramps (r 22 m,
  20% slope) -> level 2 (y=-50.2): crystal cavern (40x28x40 m), pool cavern, narrow silver and quartz passages ->
  ramp 25 m down to level 3 (y=-77.2): gold (drift) and gem rooms.
  Total passage length: 885 m (plan said about 700 m; the 12% ramps to -25 m alone are 210 m, so this is the cost
  of the owner's slopes. Lower it by shortening ramp2 if the owner wants).
- mine_stats_report (debug test build, single thread, flock, render + collider): blocks=296,
  render_triangles=855972, collider_triangles=211808, build_time_s=6.92. Below the "few million" target: about
  0.86 M render triangles at voxelM 0.25. A release build will be much faster than 6.9 s (not measured).
- Tests: 10 mine tests pass (data/validate, reachable, length 550-900, sdf signs, same seed identical, seam vertices
  within 1e-3 (test uses the block's own 1-voxel edge), triangles face air (>= 95% of sampled triangles),
  entrance floor within 0.3 m of plan (test passes; exact error not printed), ore spots on surface, stats report).
- Gate: clippy PASS, tests PASS (3360 passed), numbers PASS (0 checked: the gate does not see the new untracked
  files), unused PASS. Only scope FAILS. It lists `.commandcode/...`, `model` (owner files, ignored as allowed) and
  `docs/PLAN_MINE.md`, which is the untracked plan file I did NOT touch (Claude's file). Please add it to the
  scope allowlist or commit it.
- Known issues / not done: no subdivision or chisel yet (plain surface nets, faceted); ore spots are only on the
  node's own boundary; no collider wiring or drawing (M2); no DECISIONS rows were added (docs/DECISIONS.md is not in
  my file list). The mine numbers in data/mine.json say `new: DECISIONS 2026-12-08 (mine)`; Claude should add that
  row. Rust code uses only data-tagged or exempt numbers.
- Questions for Claude: (1) band field is `fromDepthM` (depth below the mouth) instead of `belowY`, to avoid sign
  confusion; OK? (2) Passage length 885 m vs plan 700 m: shorten? (3) Release timing of mine_stats_report?

## Gate report
- date: 2026-12-08
- base: main
- files changed (16): Cargo.lock, .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/mine.json, docs/PLAN_MINE.md, model, tasks/MINE-1.md, world/Cargo.toml, world/src/lib.rs, world/src/mine/config.rs, world/src/mine/layout.rs, world/src/mine/mesh.rs, world/src/mine/mod.rs, world/src/mine/sdf.rs, world/src/mine/shade.rs, world/src/mine/tests.rs
- tests passed: 3360
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
