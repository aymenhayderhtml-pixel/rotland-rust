# V201-W11B notes (wave 11-B, batch 3)

Pure moves only: same logic, same order of operations, same numbers and float maths.
The eight longest non-test functions over 80 lines in `world`, `engine`, `game_camp`,
`game_zombie`, `game_player`, `game_world`, `humanoid` and `physics` were split.
No tests were added or removed.

## Splits (file:function, old lines -> new longest)

- `physics/src/mover.rs:move_and_slide` 135 -> 76. New helpers: `capsule_at`, `controller`,
  `floor_normal` (39), `slide_along_walls`.
- `game_player/src/player.rs:update` 133 -> 31. New helpers: `update_crouch`,
  `wish_direction`, `update_sprint`, `plan_horizontal` (31), `apply_gravity_and_jump`,
  `move_body`.
- `world/src/metro/rooftops.rs:build_candidate` 125 -> 64. New private `Edge` and
  `PlankHeights` structs; helpers `best_edge`, `plank_heights`, `step_crates`, `make_ladder`.
- `engine/src/render/water/renderer.rs:draw_all_with_flow` 124 -> 69. New helpers:
  `visible_patch_indices`, `custom_mesh_visible`, `cache_visible_patches`,
  `cache_custom_mesh`, `draw_cached_meshes`.
- `engine/src/render/lit.rs:draw` 119 -> 41. New helpers: `write_item_offsets`,
  `update_bones`, `gather_instance_ranges`, `append_shadow_instances`,
  `record_shadow_pass`, `record_main_pass` (41).
- `world/src/lake/layout.rs:generate` 115 -> 71. New helpers: `lake_direction`,
  `build_shore`.
- `game_world/src/crows/flock.rs:update` 114 -> 31. New helpers: `update_perched`,
  `update_startled`, `update_flying`, `update_gone`, `update_returning`.
- `physics/examples/bench25.rs:main` 113 -> 56. New module-level `Character` struct and
  helpers `load_forest_world` (56), `spawn_characters`, `simulate`, `print_stats`;
  `FRAMES` is now a private const.

## Left unchanged / notes

- Nothing under `rotland/` or `rotland_ui/` was touched.
- No `.wgsl` shader code was touched (out of scope).
- All edited files stayed under ~300 lines, so every helper lives in the same file
  (no child files, no `mod.rs` edits).
- Pre-existing functions that were already over 80 lines but were not among the eight
  longest (e.g. `WaterRenderer::with_style` at 97) were left alone.
- Test count unchanged: 3288 passing.
