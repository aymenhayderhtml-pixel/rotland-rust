# R59-01: stable and kennel models, pen layout data, pen placement (wave 1)

Wave 1. Read first: `tasks/R59-common.md`, `tools/blender/buildings/camp_gate_wood.py` (whole file: pattern, `k.collider` at `:173-176`), `tools/blender/animals/build_horse.py` and `build_dog.py` (only the header and `main()`), `tools/blender/common.py`, `world/src/camp_layout/mod.rs` (`camp_upgrade_props` at `:22`), `world/src/camp_layout/buildings.rs:159-170` (prop pattern), `data/camp_layout.json` (whole, 30 lines).

Test: pen_model

Files: tools/blender/buildings/camp_stable.py, tools/blender/buildings/camp_kennel.py, tools/blender/buildings/camp_pen_common.py, assets/models/buildings/camp_stable.glb, assets/models/buildings/camp_kennel.glb, data/camp_layout.json, world/src/camp_layout/pens.rs, world/src/camp_layout/pens_tests.rs, world/src/camp_layout/mod.rs, world/src/camp_layout/types.rs, tasks/R59-01-pen-models.md

## Goal
A detailed stable (horse pen with stall and hay) and a detailed kennel (dog house and fenced run), both with colliders built from the same list as the model, placed at the camp through data, plus the pure placement function the wiring task uses. Owner: low-poly but dense, many small parts, dirty and used, never plain boxes.

## Do
1. `tools/blender/buildings/camp_pen_common.py` (NEW, under 200 lines): shared helpers for the two pens: `PEN_PARTS` style helpers for fence rails and posts, a `pen_boxes(...)` list of `(name, min, max)` boxes. The collider list is built from the SAME list as the visual parts (one list, used twice).
2. `camp_stable.py` (NEW, under 250 lines): stable = wood barn shell (open front, roof boards, two posts), one stall, hay bales, feed trough, water bucket, lantern hook, fenced yard (rails + posts, gate gap 2.4 m on the south side), tyre and sack clutter. Colours from `tools/blender/palette.py` (no new palette). Export `camp_stable.glb`. Colliders: the walls, the stall boards and the fence rails (not the hay).
3. `camp_kennel.py` (NEW, under 250 lines): kennel = small wooden doghouse with a roof, a chain post, bowl, bedding, a fenced run (chain-link panel or rails), a gate gap. Export `camp_kennel.glb`. Colliders: doghouse walls and run fence, from the same list.
4. Bake: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/buildings/camp_stable.py` (and kennel). Then `flock /tmp/rotland-heavy.lock cargo run --release -p baker` so the models go into `assets/models.pack`.
5. Previews: render 3 views each (`/tmp/r59-01-pics/camp_stable_*.png`, `camp_kennel_*.png`), read every picture, list defects in Worker notes. Fix and re-bake until clean (no floating parts, no inside-out faces, nothing sunk).
6. `data/camp_layout.json`: add `stableOffset` [x, z], `stableYaw`, `stableHalf` [hx, hz], `kennelOffset`, `kennelYaw`, `kennelHalf`. Pick the offsets so the stable and kennel stand on the SOUTH half of the camp, away from the gate (gate is on local -Z, `wallRadius` 20). Use the existing `doctorOffset` and `mechanicOffset` as a guide (they sit at about +/-14 m). Stable about [-13, 11], kennel about [13, 11]; yaw 0. The half sizes are the pen zone: stable about [5.5, 4.5], kennel about [3.5, 3.0]. Each new value gets a Worker notes line with its reason. The file is data: no Rust constants for these.
7. `world/src/camp_layout/pens.rs` (NEW, under 150 lines): `pub enum PenKind { Stable, Kennel }` (derive Clone, Copy, Debug, PartialEq, Eq); `pub struct PenPlace { pub centre: Vec3, pub half: Vec2, pub yaw: f32 }` (derive Clone, Copy, Debug, PartialEq); `pub fn camp_pen_place(site: &SettlementSite, cfg: &CampLayoutConfigData, kind: PenKind) -> PenPlace` (centre = `site.local(offset.x, 0.0, offset.y)` using the same `local` call as `doctorOffset` in `buildings.rs`; yaw = site yaw + pen yaw); `pub fn camp_pen_props(site, cfg) -> Vec<PropInstance>` returning the two props (model names `camp_stable`, `camp_kennel`, same prop builder as the other camp props). The config struct fields come from step 6: add them to `CampLayoutConfigData` in `world/src/camp_layout/types.rs` (with serde defaults so old data still parses).
8. `world/src/camp_layout/mod.rs`: `mod pens;` and `pub use pens::{camp_pen_place, camp_pen_props, PenKind, PenPlace};`. These are lead shared lines only if you cannot avoid them: write them in Worker notes if you touch `world/src/lib.rs`.

## Tests (`world/src/camp_layout/pens_tests.rs`, NEW)
- `pen_model_place_stable_is_south_of_centre` (stable centre z > 0 with the default config).
- `pen_model_place_kennel_east_of_stable` (kennel x > stable x).
- `pen_model_props_use_model_names` (two props; names `camp_stable`, `camp_kennel`).
- `pen_model_place_follows_site_yaw` (site yaw PI/2 moves the centre; use the same test helper the other camp tests use).
- `pen_model_config_parses_without_pen_keys` (JSON without the pen keys loads with defaults).

## Do not
- Do not touch Rust outside `world/src/camp_layout/` and `types.rs`. No gameplay code. No pen safety (R59-02). No wiring (R59-05).
- Do not run the game. No sounds. Do not commit `assets/models.pack`.

## Worker notes
- Files: `tools/blender/buildings/camp_pen_common.py` (new, shared fence and part helpers; one list makes visual and colliders), `camp_stable.py` (new), `camp_kennel.py` (new), baked `assets/models/buildings/camp_stable.glb` (147 KB, 1880 tris, budget 4500) and `camp_kennel.glb` (182 KB, 2392 tris, budget 3500), `data/camp_layout.json`, `world/src/camp_layout/pens.rs` (new), `pens_tests.rs` (new), `mod.rs`, `types.rs`.
- Data values (all in `data/camp_layout.json`, read through serde defaults in `types.rs`):
  - `stableOffset` [-10.5, 9.5]: NOT the scouted [-13, 11]. With a 5.5 m half-width, -13 reaches x -18.5, past the camp wall at x -17.5. -10.5 keeps the pen 1.5 m inside the wall and clear of the gunsmith (z -7.5 and north).
  - `kennelOffset` [0, 12.5]: NOT [13, 11]. That spot overlaps the second trader stall at (9.5, 11.5) and the level-3 workshop footprint. Centre south of camp, clear of both.
  - `stableHalf` [5.5, 4.5] and `kennelHalf` [3.5, 3.0]: as the scout said (pen zone = fence line).
  - `stableYaw` 0, `kennelYaw` 0: gate gap is on the model's +Y (front) side, which faces the camp centre at yaw 0.
- Pictures (`/tmp/r59-01-pics/`): `camp_stable_34.png` (3/4 view), `camp_stable_side.png` (from the left-back), `camp_stable_top.png` (roof left out: stall, hay, trough, tyres visible; gap on +Y side at top edge); `camp_kennel_34.png`, `camp_kennel_side.png`, `camp_kennel_top.png`. Read all six. Defects found and fixed: first stable pass was sparse (added saddle rack, wheelbarrow, eaves, straw). Kennel top view shows the gate gap. No floating parts or inside-out faces seen. Not yet seen in game (no run).
- Preview tool: `PEN_PREVIEW_VIEW="x,y,z"` env var changes the preview camera (preview only, not used by the game).
- Shared lines: none. `world/src/lib.rs` not touched; the pens are reached through `camp_layout::{camp_pen_place, camp_pen_props, PenKind, PenPlace}` (re-exported in `camp_layout/mod.rs`). The R59-05 wiring task should import from `camp_layout` or add the re-export to `world/src/lib.rs` itself.
- Gate: quick PASS, then full `GATE: PASS` (2614 tests).
- Open: the pen props are not placed in the camp yet (R59-05 does that). `models.pack` was rebaked but is not committed.

## Gate report
- date: 2026-12-04
- base: main
- files changed (11): assets/models/buildings/camp_kennel.glb, assets/models/buildings/camp_stable.glb, data/camp_layout.json, tasks/R59-01-pen-models.md, tools/blender/buildings/camp_kennel.py, tools/blender/buildings/camp_pen_common.py, tools/blender/buildings/camp_stable.py, world/src/camp_layout/mod.rs, world/src/camp_layout/pens.rs, world/src/camp_layout/pens_tests.rs, world/src/camp_layout/types.rs
- tests passed: 2614
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
- Rework (lead review, same branch): yard floor is now dirt patches in 4 shades, straw clumps (5-7 rotated blades each), 16 pebbles, hoof marks (stable) or paw marks (kennel), grass tufts along the fence (gate gap kept clear). Roofs are plank rows with a ridge beam and rafter ends. Stable: hay rack in the stall (solid frame, hay inside), round bales with four straps (stall and yard; each is solid, collider box), halter and bridle on the saddle rack, hanging name board. Kennel: corner trims, doorway step and flap, raised bed (solid platform, legs, striped blanket), food and water bowls (about 0.5 m across), rubber ring toy, ball, chew stick, rope toy, bone. Bowls and toys have no collider (small, light). Stable budget 6000 (5780 tris); kennel budget raised 4500 to 6000 (5636 tris).
- Ground helper moved into `camp_pen_common.py` (not a new file): the gate scope check reads Files at the base commit, so a new file could not be added.
- Previews rechecked: `/tmp/r59-01-pics/v2_*.png` (six files).
