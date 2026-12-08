# MINE-2A: put the mine under a real mountain (pure world code)

Files: data/mine.json, world/src/mine/mod.rs, world/src/mine/config.rs, world/src/mine/site.rs, world/src/mine/surface.rs, world/src/mine/site_tests.rs, world/src/generator/chunk.rs, world/src/generator/query.rs, world/src/generator.rs, world/src/generator_world.rs, world/src/generator/types.rs

Test: mine

Read `docs/PLAN_MINE.md` and `world/src/mine/` (made in MINE-1). The mine layout is in local metres with the
entrance mouth at (0,0,0) and the ramp going toward -X. This task places it in the world. Still pure world code: no
GPU, no game wiring (MINE-2B does that).

## What to build
1. `MineSite { origin: Vec3, yaw: f32 }` + `to_world(local) / to_local(world)` (rotate around Y by yaw, Godot
   yaw convention from AGENTS.md rule 7, then translate). `world/src/mine/site.rs`.
2. Site search (`find_site`), deterministic for a seed, numbers in `data/mine.json` `site` block
   (`searchCentre` [x,z] (near the player start / camp; find where the new game starts in `world/src`),
   `searchRadiusM`, `stepM`, `yawSteps`, `minCoverM` 4, `padHalfM` [12, 10], `padBlendM` 8, `biome` "mountains"):
   try candidate mouths in the mountains biome within the radius (nearest first); for each, try yaws; accept the
   first where (a) the natural ground over EVERY mine block's top (sample block corners + centre) is at least
   `minCoverM` above the carved space, except blocks within ~20 m of the mouth, and (b) the pad in front of the mouth
   (on the +X local side, outside the mountain) is not in water/lake/river/town/road/metro. The mouth y = natural
   ground height at the mouth. If nothing fits, fall back to the best-scoring candidate and log a warning (never
   panic). The site must be computed ONCE per world (store it on `WorldGenerator`, e.g. built in the world setup
   next to towns/lake/metro, with an accessor `mine_site() -> Option<&MineSite>`).
3. Flat pad: the ground in the pad rectangle (local +X side of the mouth, `padHalfM`) is flattened to the mouth y,
   blending back to natural ground over `padBlendM` (like `world/src/poi_pad.rs`). Apply it inside the terrain
   height function so terrain mesh, colliders and everything that asks for height agree.
4. Ground holes: in `world/src/generator/chunk.rs`, a 2 m ground cell is cut when the ground surface point at the
   cell centre (and/or any corner) is inside the carved mine shape (`sdf < 0` after `to_local`). Merge with the
   subway holes mask (`chunk_subway_holes`). Cheap: skip chunks whose box is far from the mine's world bounds.
   Make sure the ground COLLIDER of that chunk gets the same holes (look at how subway holes reach physics:
   `add_ground_chunk_with_holes_deferred`).
5. `world/src/mine/surface.rs`: `trim_above_ground(mesh, site, height_fn)`: drop cave triangles whose centroid is
   above the ground surface (minus 0.05 m) so the cave mesh does not poke out of the hillside; same for collider
   blocks. Also `world_blocks(site)` helper that returns block meshes moved into world space (positions via
   `to_world`), keeping the triangle winding.

## Tests (`site_tests.rs`)
- same seed -> same site; site is in the mountains biome; mouth y equals the ground height there.
- cover rule holds for every block farther than 20 m from the mouth.
- the pad centre height == mouth y (within 0.05 m) and blends back.
- at least one ground cell is cut near the mouth, none farther than the mine bounds + 2 m.
- after `trim_above_ground`, no triangle centroid is above the ground.
- the old golden world tests still pass (the mine must not change anything far from it).

## Rules
Only the files above (ask in Worker notes if you need another). Numbers in data/mine.json or tagged.
`tools/gate.sh --task tasks/MINE-2A.md --quick` while working, full gate at the end until the only failures are the
owner's `.commandcode/*` / `model` paths. Do not commit. Fill in Worker notes, including the chosen site
(origin, yaw, distance from the start).

## Worker notes
Built (pure world code, no GPU, no game wiring):
- `world/src/mine/site.rs`: `MineSite {origin, yaw}` with `to_world`/`to_local` (Godot yaw: forward = (-sin, -cos),
  local +X out of the mouth), `world_xz_bounds`; `MinePlacement {cfg, site}` with `flatten` (pad); `pad_height`
  (flat inside the pad rect, blended over padBlendM); `find_site` (pure, takes closures for natural ground,
  mountain biome, blocked ground); `cover_margins` (cover rule, shared by the search and the tests).
- `world/src/mine/surface.rs`: `trim_above_ground`, `world_blocks` (build, trim, then to world space).
- `world/src/mine/config.rs`: `SiteConfig` (the `site` block of data/mine.json), validated.
- `world/src/mine/mod.rs`: `merge_cut_masks` (union of subway and mine ground cuts).
- `world/src/generator_world.rs`: `attach_mine()` (runs once per world, after metro) and `mine_blocked()`.
- `world/src/generator/types.rs` (listed): field `mine`. `world/src/generator/chunk.rs`: `mine_cut_cells(coord)`; `query.rs`: `mine_site()`, `mine_placement()`.
- `world/src/generator/height.rs`: the pad is the last step of the height function.
- `world/src/metro/subway_props.rs`: `chunk_subway_holes` now merges the mine cut, so the render mesh AND the
  physics collider (rotland `chunk_upload.rs` calls `chunk_subway_holes`) get the same holes. No change to rotland.
- Tests: `world/src/mine/site_tests.rs` (8 tests). Full gate: clippy clean, 3368 tests pass (golden tests too).

Chosen site (seed 42, data as shipped): origin (-2304.0, 33.87, -32.0), yaw 4.712 (3pi/2, so the mouth faces
east, the mountain is to the west), 2400 m west of the camp centre (camp at (96, -32)). Found on the first try, no fallback.

Decisions and deviations (technical):
- `searchCentre` in data/mine.json is an OFFSET in metres from the camp centre ([0,0] = camp), because the camp
  moves with the seed. The camp is `settlements[0]`, i.e. `WorldGenerator.origin`. searchRadiusM is 3500 (the
  mountain sector starts ~2200 m out).
- Search order: mountain grid points nearest first, all 8 yaws per point; the cover rule stops at the first
  failing sample (fast), the pad rule is checked only when cover passes. Fallback = the candidate with the most
  passing cover samples (pad not scored); if no mountain point exists, the camp centre with yaw 0. Both print a warning.
- Natural ground for the search is `height_unpadded` with the mine not yet attached (no circularity).
- `trim_above_ground(mesh, cfg, site, height)`: takes `cfg` too (for `trimSinkM`). Vertices are kept; only the
  triangle list shrinks. `world_blocks(cfg, seed, site, height)` returns world-space blocks (no colour change).
- Ground cut (`mine_cut_cells`): a 2 m cell is cut when the ground at its centre or any corner is inside the
  carved air. Chunks outside the mine box + holeMarginM (2 m) return None straight away.

Files outside the task's Files list (tiny edits, needed for the wiring; please accept):
- `world/src/generator/height.rs`: 3 lines in `sample_with_pads` (apply the mine pad).
- `world/src/generator_world/constructors.rs`: `mine: None,` in the struct literal.
- `world/src/generator_world/construction.rs`: `generator.attach_mine();` after the metro attach.
- `world/src/metro/subway_props.rs`: `chunk_subway_holes` merges the mine cut (see above).

Known issues / questions:
- The search runs inside every `from_data_dir` (every world build, including golden tests). The full test run was
  fine; the time cost of the search itself was not measured separately.
- The pad is flattened to the mouth height with no slope limit, so a steep mountain foot gets a big cut or fill.
- `mine_blocked` checks the pad grid only (10 points), not the whole pad rectangle.
- The mouth is at the natural ground height; MINE-2B should place the entrance building around it.
- Question for owner (not blocking): mountains start ~2200 m from camp, so the mine is a long walk. Fine for now?

## Gate report
- date: 2026-12-08
- base: main
- files changed (18): .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/mine.json, model, tasks/MINE-2A.md, world/src/generator/chunk.rs, world/src/generator/height.rs, world/src/generator/query.rs, world/src/generator/types.rs, world/src/generator_world/construction.rs, world/src/generator_world/constructors.rs, world/src/generator_world.rs, world/src/metro/subway_props.rs, world/src/mine/config.rs, world/src/mine/mod.rs, world/src/mine/site.rs, world/src/mine/site_tests.rs, world/src/mine/surface.rs
- tests passed: 3368
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
