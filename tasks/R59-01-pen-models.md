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
(fill: files, the two `.glb` file sizes, the 6 data values and why, preview list with one line per picture, any shared lines)
