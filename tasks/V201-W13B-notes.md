# V201-W13B notes: finish long functions outside rotland

Pure moves only: same logic, same order of operations, same numbers and float maths.
No tests added or removed; test count stays 3288 passing. Nothing under `rotland/` or
`rotland_ui/` was touched and no `.wgsl` shader code was changed.

## Job 1: the 12 longest non-test functions over 80 lines

| file:function | old lines | new longest |
|---|---|---|
| `game_zombie/src/horde_tactics/pile/tracker.rs:step_existing_climbers` | 105 | 48 (`step_rising`); helpers `step_climber`, `step_crossing`, `step_descending`, `ClimbStep` |
| `game_camp/src/guild/companion/utility.rs:evaluate_utility` | 105 | 32 (`evaluate_utility`); one scorer per intention (`retreat_score`, `protect_score`, `heal_score`, `reload_score`, `cover_score`, `combat_score`) over `ScoreInputs` |
| `game_camp/src/camp_guards/guards.rs:update` | 104 | 63 (`step_guard`); `step_guard` was then split again with `step_fire` (47) |
| `game_zombie/src/director/config.rs:default` | 102 | 49 (`default_states`); also `default_rules`, `default_special_zombies`, `default_horde` |
| `engine/src/render/particles.rs:new` | 101 | 61 (`create_pipelines`); `create_shader_module`, `create_buffers`, `create_bind_group`, `create_pipeline_layout` |
| `game_player/src/vehicles/car.rs:step` | 100 | 40 (`step`); `apply_controls`, `apply_crash`, `update_drive_state`, `update_doors`, `update_engine_noise` (moved to `car/step.rs` in Job 2) |
| `engine/src/render/weather.rs:new` | 100 | 50 (`create_pipeline`); `create_shader_module`, `create_uniform_buffer`, `create_quad_buffer`, `create_bind_group_layout`, `create_bind_group`, `create_pipeline_layout` |
| `humanoid/src/layers.rs:new` | 99 | 23 (`make_layer`); `default_layers`, `base_layers`, `upper_layers` |
| `world/src/metro/curbs.rs:build_strip` | 98 | 63 (`build_strip`); `emit_top_surface`, `emit_kerb_top`, `emit_curb_face`, `emit_ramps` (moved to `curbs/emit.rs` in Job 2) |
| `humanoid/src/foot_ik/apply.rs:apply` | 97 | 35 (`apply`); `compute_targets` (33), `apply_hip_drop`, `solve_legs`, `smooth_targets`, `FootTargets` |
| `engine/src/render/water/renderer.rs:with_style` | 97 | 45 (`create_pipeline`); `create_shader_module`, `create_uniform_buffer`, `create_bind_group_layout`, `create_pipeline_layout` |
| `game_zombie/src/horde_tactics/tactics/routing.rs:plan_attacker_route` | 95 | 40 (`plan_flank_route`); `plan_weak_wall_route` (38), `plan_main_route`, `RouteGeom` |

## Job 2: non-test files over 400 lines (hub + child files)

- `world/src/metro/rooftops.rs` 431 -> hub 159 + `rooftops/candidate.rs` 261 + `rooftops/geometry.rs` 30.
- `game_player/src/vehicles/body/substep.rs` 420 -> hub 108 + `substep/wheel.rs` 207 + `substep/motion.rs` 81 + `substep/drive.rs` 43.
- `world/src/metro/curbs.rs` 484 (grown by Job 1) -> hub 342 + `curbs/emit.rs` 149.
- `game_player/src/vehicles/car.rs` 403 (grown by Job 1) -> hub 319 + `car/step.rs` 91.

Children use the folder-with-hub's-name pattern; each hub declares its own `mod` lines,
no parent `mod.rs` was edited. Methods a hub still calls are `pub(super)`.

## Left unchanged / notes

- 26 functions still exceed 80 lines but are outside the 12-longest cap of this task
  (next ones: `engine/src/ui.rs:draw` 95, `game_zombie/src/director/system.rs:update` 92,
  `world/src/lake/place.rs:place_lake_props` 91, `world/src/metro/curbs.rs` has none,
  `game_zombie/src/horde_tactics/pile/tracker.rs:try_promote_climbers` 91, ...).
- Helper signatures with many parameters carry `#[allow(clippy::too_many_arguments)]`,
  the same pattern the original functions already used.
