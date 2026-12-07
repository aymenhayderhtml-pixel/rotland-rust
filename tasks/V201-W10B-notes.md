# V201-W10B notes (wave 10-B, batch 3)

Pure moves only: same logic, same order of operations, same numbers and float maths.
The six longest non-test functions over 80 lines (measured at start of this task) were split.

## Splits (file:function, old lines -> new longest)

- `rotland_ui/src/hub_ui/draw_dog.rs`: `draw_dog_pack` 148 -> 57.
  New helpers: `dog_pack_bag_column` (42), `dog_pack_pack_column` (43), `dog_pack_footer` (32).
- `baker/src/mesh.rs`: `extract_geometry` 145 -> 51.
  New helpers: `extract_primitive` (78), `make_vertex` (46), `collect_scene_node_indices` (12).
- `rotland_ui/src/keys_ui.rs`: `draw_keys` 143 -> 52.
  New helpers: `draw_binding_row` (42), `draw_conflict_dialog` (32), `draw_binding_list` (24),
  `handle_pressed_key` (22).
- `world/src/generator_contents/contents.rs`: `chunk_contents` 141 -> 43.
  New helpers: `apply_metro_contents` (36), `apply_lake_pois` (19), `apply_city_pois` (16),
  `apply_island_cabin` (16), `apply_city_props` (15), `apply_lake_props` (15),
  `filter_scattered_props` (11).
- `rotland_ui/src/hud/compass.rs`: `draw_compass` 140 -> 43.
  New helpers: `draw_camp_marker` (54), `draw_degree_ticks` (39), `draw_waypoint_marker` (31),
  `draw_compass_chrome` (22). Colors are grouped in a private `CompassColors` struct to keep
  argument counts clippy-clean.
- `rotland_ui/src/hud/hotbar.rs`: `draw_hotbar` 139 -> 47.
  New helpers: `draw_slot_overlays` (39), `draw_slot_icon` (31), `draw_slot_background` (28),
  `draw_condition_bar` (25).

## Left unchanged / notes

- Nothing under `rotland/` was touched.
- No `.wgsl` shader code was touched (out of scope).
- All six files stayed under ~300 lines, so all helpers were added in the same file (no child
  files, no `mod.rs` edits).
- Test count unchanged: 3288 passing (no tests added or deleted).
- `baker/src/mesh.rs` `make_vertex` carries `#[allow(clippy::too_many_arguments)]` (8 arguments,
  a pure move of the per-corner vertex build); no clippy warnings remain.
