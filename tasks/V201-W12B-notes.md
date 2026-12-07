# V201-W12B notes (wave 12-B, batch 4)

Pure moves only: same logic, same order of operations, same numbers and float maths.
The ten longest non-test functions over 80 lines in `world`, `engine`, `game_camp`,
`game_zombie`, `game_player`, `game_world`, `humanoid`, `physics`, `game_core`, `save`,
`baker`, `audio` and `pack` were split. No tests were added or removed.

## Splits (file:function, old lines -> new longest)

- `baker/src/main.rs:main` 129 -> 55 (`bake_models`). New helpers: `load_budgets`,
  `print_budget_report`, `print_bake_summary`.
- `baker/src/skeleton.rs:extract_skeleton_and_clips` 125 -> 49 (`extract_channel`).
  New helpers: `inverse_bind_matrices`, `build_joints`, `extract_clips`, `extract_clip`,
  `extract_channel`.
- `game_player/src/vault.rs:find_vault` 110 -> 39. New child `vault/probes.rs` with
  `probe_face`, `probe_top`, `probe_far_edge` (33), `probe_landing`.
- `game_core/src/nav/follower.rs:steer_towards` 110 -> 54. New helpers
  `fallback_output`, `update_path`, `smoothed_steer_target`, free `direct_output`.
- `game_camp/src/team_anim.rs:plan_npc_anim` 110 -> 56. New child `team_anim/companion.rs`
  with `plan_companion_anim` (70).
- `game_world/src/dogs/manager_update.rs:update` 109 -> 37. New helpers `tick_pet_dog`,
  `maybe_refresh_strays`, `tick_strays`, `collect_draws`.
- `world/src/metro/tower_parts.rs:tower_parts_inner` 107 -> 43. New child
  `tower_parts/build.rs` with `TowerBuild` and its `push_lobby_props` (26),
  `setback_points`, `push_floors` (43), `push_crown` methods.
- `game_zombie/src/wandering_herds/manager/step.rs:step` 107 -> 55 (`spawn_active_herds`).
  New helpers: `reconcile_active_herds`, `step_far_accum`, `decay_lure_timers`,
  `spawn_active_herds`.
- `game_player/src/vehicles/camera.rs:step_drive` 106 -> 38 (`chase_view` in the child).
  New child `vehicles/camera/view.rs` with `desired_view`, `hood_view`, `chase_view` (38);
  same file `ease_view`, `shaken_pose`.
- `humanoid/src/motion/state.rs:tick` 105 -> 36 (`update_pitch_settle`). New private
  `MotionSample` struct and helpers `sample_motion`, `update_weights`, `update_turn`,
  `update_lean_roll`, `update_pitch_settle`.

## Left unchanged / notes

- Nothing under `rotland/` or `rotland_ui/` was touched.
- No `.wgsl` shader code was touched (out of scope).
- Child files use the folder-with-hub's-name pattern (`vault/probes.rs`,
  `team_anim/companion.rs`, `tower_parts/build.rs`, `camera/view.rs`); no `mod.rs` edited.
- `game_core/src/nav/follower.rs` ends at 302 lines (~300) so its new helpers stayed in
  the same file; `world/src/metro/tower_parts.rs` passed 300 with its helpers, so they
  went to `tower_parts/build.rs`.
- Pre-existing functions already over 80 lines but not among the ten longest were left
  alone (the next ones are `game_player/src/vehicles/car.rs:step` at 100 and
  `engine/src/render/weather.rs:new` at 100).
- Test count unchanged: 3288 passing.
