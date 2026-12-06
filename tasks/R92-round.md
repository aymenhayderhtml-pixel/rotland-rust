# R92: Furnished houses A (CC0 furniture + enter and loot)

Plan: `docs/PLAN_2.0.md` (R92 row).
Rules: `AGENTS.md`.

Files: LICENSES.txt, assets/models/buildings/adobe_house.glb, assets/models/buildings/cabin.glb, assets/models/buildings/house_small.glb, assets/models/kenney/kenney_furn_bedDouble.glb, assets/models/kenney/kenney_furn_bedSingle.glb, assets/models/kenney/kenney_furn_bookcaseClosedDoors.glb, assets/models/kenney/kenney_furn_bookcaseOpen.glb, assets/models/kenney/kenney_furn_cabinetBedDrawer.glb, assets/models/kenney/kenney_furn_cardboardBoxClosed.glb, assets/models/kenney/kenney_furn_chair.glb, assets/models/kenney/kenney_furn_desk.glb, assets/models/kenney/kenney_furn_kitchenCabinet.glb, assets/models/kenney/kenney_furn_kitchenFridge.glb, assets/models/kenney/kenney_furn_kitchenSink.glb, assets/models/kenney/kenney_furn_kitchenStove.glb, assets/models/kenney/kenney_furn_loungeChair.glb, assets/models/kenney/kenney_furn_loungeSofa.glb, assets/models/kenney/kenney_furn_pottedPlant.glb, assets/models/kenney/kenney_furn_rugRectangle.glb, assets/models/kenney/kenney_furn_rugRound.glb, assets/models/kenney/kenney_furn_table.glb, assets/models/kenney/kenney_furn_tableCoffee.glb, data/house_interiors.json, data/scenes/cabin_inside.json, data/scenes/house_small_inside.json, docs/DECISIONS.md, docs/STATUS.md, docs/archive/STATUS_HISTORY.md, rotland/src/crates.rs, rotland/src/streaming_metro.rs, tasks/R92-round.md, tools/blender/buildings/adobe_house.py, tools/blender/buildings/cabin.py, tools/blender/buildings/house_small.py, world/src/city/place_tests.rs, world/src/generator_contents.rs, world/src/house_interiors.rs, world/src/lib.rs

Test: house_interiors

## Worker notes
- Downloaded Kenney Furniture Kit 2.0 (CC0 1.0) and normalized 19 `.glb` models (`kenney_furn_*.glb`) in `assets/models/kenney/` (scaled 2x to 1:1 metre scale, bottom-center pivot), checked on `tools/model_sheets.sh --group kenney`, baked into `assets/models.pack` (709 models), and recorded in `LICENSES.txt`.
- Removed old blocky interior solids from `tools/blender/buildings/house_small.py`, `cabin.py`, and `adobe_house.py` and re-exported their `.glb`s.
- Added `data/house_interiors.json` and `world/src/house_interiors.rs` furnishing `house_small`, `cabin`, and `adobe_house` across wild POIs, city, lake village, island, and towns, with searchable `LootSpot` containers inside `house_small` (3) and `adobe_house` (2) using the `house` loot table (`cabin` keeps its existing `cabin_crates` / `island_cabin_loot` spots).
- Wired `house_interiors::place_for_pois` and `loot_for_pois` in `world/src/generator_contents.rs` (skipping `towns::interior::place` when `house_interiors::has_building` is true), and added AABB colliders for `kenney_furn_*` (excluding rugs) in `rotland/src/streaming_metro.rs`.
- Added unit tests in `world/src/house_interiors.rs` and end-to-end loot test `house_small_interior_container_can_be_looted` in `rotland/src/crates.rs`, plus interior scene files `data/scenes/house_small_inside.json` and `data/scenes/cabin_inside.json`.

## Gate report
- date: 2026-12-06
- base: main
- files changed (42): assets/models/buildings/adobe_house.glb, assets/models/buildings/cabin.glb, assets/models/buildings/house_small.glb, assets/models/kenney/kenney_furn_bedDouble.glb, assets/models/kenney/kenney_furn_bedSingle.glb, assets/models/kenney/kenney_furn_bookcaseClosedDoors.glb, assets/models/kenney/kenney_furn_bookcaseOpen.glb, assets/models/kenney/kenney_furn_cabinetBedDrawer.glb, assets/models/kenney/kenney_furn_cardboardBoxClosed.glb, assets/models/kenney/kenney_furn_chair.glb, assets/models/kenney/kenney_furn_desk.glb, assets/models/kenney/kenney_furn_kitchenCabinet.glb, assets/models/kenney/kenney_furn_kitchenFridge.glb, assets/models/kenney/kenney_furn_kitchenSink.glb, assets/models/kenney/kenney_furn_kitchenStove.glb, assets/models/kenney/kenney_furn_loungeChair.glb, assets/models/kenney/kenney_furn_loungeSofa.glb, assets/models/kenney/kenney_furn_pottedPlant.glb, assets/models/kenney/kenney_furn_rugRectangle.glb, assets/models/kenney/kenney_furn_rugRound.glb, assets/models/kenney/kenney_furn_tableCoffee.glb, assets/models/kenney/kenney_furn_table.glb, .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/house_interiors.json, data/scenes/cabin_inside.json, data/scenes/house_small_inside.json, docs/archive/STATUS_HISTORY.md, docs/DECISIONS.md, docs/STATUS.md, LICENSES.txt, model, rotland/src/crates.rs, rotland/src/streaming_metro.rs, tasks/R92-round.md, tools/blender/buildings/adobe_house.py, tools/blender/buildings/cabin.py, tools/blender/buildings/house_small.py, world/src/city/place_tests.rs, world/src/generator_contents.rs, world/src/house_interiors.rs, world/src/lib.rs
- tests passed: 3224
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
