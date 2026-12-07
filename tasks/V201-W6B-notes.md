# v2.0.1 wave 6-B: split long in-crate test files (pure move)

Six long test files were split into a hub at the same path plus topic child modules.
No test was changed, renamed, added or deleted. Parent `mod ...;` lines are untouched.

## Test count
- Before: 3288
- After: 3288

## New files (line counts)

### humanoid/src/core_tests.rs (hub, 63)
- humanoid/src/core_tests/animator_tests.rs (201)
- humanoid/src/core_tests/blend_tests.rs (67)
- humanoid/src/core_tests/golden_tests.rs (139)
- humanoid/src/core_tests/pose_tests.rs (79)

### world/src/camp_layout/tests.rs (hub, 4)
- world/src/camp_layout/tests/buildings_tests.rs (85)
- world/src/camp_layout/tests/layout_tests.rs (172)
- world/src/camp_layout/tests/overlap_tests.rs (139)
- world/src/camp_layout/tests/parts_tests.rs (133)

### rotland/src/horse_tame_play/tests.rs (hub, 200)
- rotland/src/horse_tame_play/tests/follow_tests.rs (101)
- rotland/src/horse_tame_play/tests/run_tests.rs (26)
- rotland/src/horse_tame_play/tests/scare_tests.rs (42)
- rotland/src/horse_tame_play/tests/trust_tests.rs (148)
- rotland/src/horse_tame_play/tests/world_tests.rs (52)

### rotland/src/boat_river_tests.rs (hub, 67)
- rotland/src/boat_river_tests/exit_tests.rs (75)
- rotland/src/boat_river_tests/misc_tests.rs (45)
- rotland/src/boat_river_tests/rider_tests.rs (43)
- rotland/src/boat_river_tests/rowing_tests.rs (97)
- rotland/src/boat_river_tests/save_tests.rs (40)
- rotland/src/boat_river_tests/stretch_tests.rs (97)

### world/src/metro/damage_tests.rs (hub, 94)
- world/src/metro/damage_tests/collider_tests.rs (131)
- world/src/metro/damage_tests/damage_props_tests.rs (46)
- world/src/metro/damage_tests/damage_sites_tests.rs (171)

### rotland_ui/src/hub_ui/tests.rs (hub, 9)
- rotland_ui/src/hub_ui/tests/format_tests.rs (77)
- rotland_ui/src/hub_ui/tests/overlay_tests.rs (58)
- rotland_ui/src/hub_ui/tests/state_tests.rs (79)
- rotland_ui/src/hub_ui/tests/tab_tests.rs (97)
- rotland_ui/src/hub_ui/tests/view_tests.rs (113)

## Wiring notes
- `world/src/metro/damage_tests.rs` is loaded through `#[path = "damage_tests.rs"] mod tests;`
  from `damage.rs`. With a `#[path]` module, Rust looks for child modules beside the file, so the
  hub declares its children with `#[path = "damage_tests/<name>.rs"] mod <name>;` to keep them in
  the `damage_tests/` folder.
- Hubs keep shared helpers; children import what they need (`use super::*;` where useful).
- `rotland/src/horse_tame_play/tests.rs` keeps `use super::follow;` and `use super::run;` so the
  moved tests' existing `super::follow::...` / `super::run::...` paths still resolve.

## GATE
GATE: PASS
