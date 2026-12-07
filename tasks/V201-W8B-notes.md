# v2.0.1 wave 8-B notes

Task: split the 6 longest non-test functions in engine, world, game_player,
game_world, save, physics (excluding the out-of-scope city/lots* and city/place*
files). Pure moves only: same logic, order of operations, numbers and maths.

## Functions split

| file:function | old lines | new longest |
|---|---|---|
| game_player/src/vehicles/body/substep.rs:substep | 260 | 60 (substep); 58 (wheel_step) |
| game_world/src/animals/manager_update.rs:update | 217 | 72 (update_animal_ai) |
| world/src/city/streets.rs:generate_streets | 186 | 68 (build_segments) |
| engine/src/app/frame.rs:frame | 166 | 76 (render_present) |
| world/src/lake/mesh.rs:build_lake_water_mesh | 160 | 38 (build_lake_water_mesh); 33 (cell) |
| world/src/city/layout.rs:generate | 160 | 64 (find_origin) |

New helpers per file:

- substep.rs: update_steering, cast_wheels, anti_roll_forces,
  apply_wheel_forces, wheel_step, wheel_load, wheel_lateral,
  wheel_longitudinal, integrate_motion, drive_and_brake. Private structs
  WheelPass / WheelStep carry the per-wheel values.
- manager_update.rs: spawn_and_despawn, process_noises, flee_zombies,
  broadcast_alarms, update_animal, update_dead_animal, update_animal_ai.
  Private structs AnimalStep / AnimalEvents.
- streets.rs: vert_idx, is_present, build_segments, find_entry,
  build_adjacency, connect_present_blocks, bfs, find_unreachable_target.
- frame.rs: record_frame_stats, run_game_update, sync_cursor_grab,
  apply_display_settings, render_present, take_screenshot, save_screenshot,
  check_quit.
- mesh.rs: private struct MeshBuilder with node_pos, node_dist, node_vertex,
  h_crossing, v_crossing, cell, full_cell, saddle_02, saddle_13, perimeter,
  finish. find_shore_crossing is unchanged.
- layout.rs: find_origin, build_blocks, mark_industrial, place_parks.

## Left unchanged

- No shader (.wgsl) files touched.
- Nothing under rotland/, game_camp/, game_zombie/, rotland_ui/, humanoid/,
  world/src/city/lots* or world/src/city/place* was touched.
- Functions below the top 6 (e.g. engine write_json, world metro builders) were
  not split; the task only asked for the 6 longest.
- No tests added or removed; no gameplay, look or behaviour changes.
