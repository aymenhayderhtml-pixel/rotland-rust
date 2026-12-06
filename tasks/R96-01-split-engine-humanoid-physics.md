# R96-01: Split long files, group A (engine, humanoid, physics)

Plan: `docs/PLAN_2.0.md` (R96 row). Rules: `tasks/R96-common.md` (READ IT FIRST: pure move, hub keeps old path, no parent edits). Rules: `AGENTS.md`, `tasks/LEAD.md`.
No `Test:` line. No new tests, no new numbers, no data changes.

Files: engine/src/app.rs, engine/src/app/, engine/src/render/water.rs, engine/src/render/water/, humanoid/src/motion.rs, humanoid/src/motion/, humanoid/src/foot_ik.rs, humanoid/src/foot_ik/, physics/src/world.rs, physics/src/world/

## Start check
1. `git log --oneline -1` must show `96f45f53` or later. Else `git merge --ff-only main` on your branch.
2. Own git worktree. Run `tools/seed_target.sh` once. Never touch `main`. Never push. Never `git add -A`.

## Goal
Each file below becomes a hub (same path, keeps the `pub use` / `pub` surface) plus child files in a folder with the same name. Line numbers are from the current code (686, 629, 577, 547, 552 lines). Check them with `sed -n` before you cut; if a line is different, find the item with `grep -n` and move the item, not the line.

## 1. engine/src/app.rs (686 lines)
Hub `app.rs`: `mod` and `pub use` lines, `pub type GameStats` (line 21), and the `cli_*` tests (lines 621-656) if moving them is awkward.
- `app/display.rs`: `DisplayRequest` + impl (23-40), `DisplayChange` + impl (41-50), `check_display_change` (51-97), and the `display_change_*` tests (553-620, 657-end) go with it as `#[cfg(test)] mod tests`.
- `app/game_trait.rs`: `pub trait Game` (98-136).
- `app/runner.rs`: `pub fn run` (138-164), `struct App<G>` (165-185), `impl ApplicationHandler for App<G>` (439-541), `gpu_pass_json` (542-548).
- `app/frame.rs`: `impl<G: Game> App<G>` with `frame` (186-353), `quit` (354-367), `write_json` (368-413), `rebuild_target` (414-425), `apply_cursor_grab` (426-438).

## 2. engine/src/render/water.rs (629 lines)
Hub `water.rs`: `mod`, the old `pub use` lines, and the `water_*` tests (562-629) if they stay simpler there.
- `water/patch.rs`: `WaterPatch` (17-33), `WaterStyle` + Default (34-70), `WaterVertex` (71-93), `build_water_grid` (125-166), `water_patch_visible` (167-178).
- `water/uniforms.rs`: `WaterUniforms` (94-106), `VERTEX_LAYOUT` (107-124).
- `water/cache.rs`: `PatchKey` (179-198), `CachedMesh` (199-203), `DepthCopy` (204-211).
- `water/renderer.rs`: `WaterRenderer` struct, `new`, `with_style` (212-326), `draw`, `draw_all`, `draw_all_with_flow` (327-487). Keep `include_str!("water.wgsl")` (line 232) working: from the child file it is `include_str!("../water.wgsl")`.
- `water/depth_copy.rs`: `impl WaterRenderer` blocks `ensure_depth_copy` (488-532) and `write_uniforms` (533-561).
Every `pub` item must stay reachable at `engine::render::water::<name>` (check `grep -rn "render::water" --include=*.rs` outside the folder; those paths must still compile).

## 3. humanoid/src/motion.rs (577 lines)
Hub `motion.rs`: `mod`, `pub use` lines, the `const` block (18-26; children use them through `super::`, make them `pub(super)`), and `use` lines.
- `motion/config.rs`: `MotionConfig` struct, Default, `from_json`, `load_shared` (30-91).
- `motion/direction.rs`: `DirectionWeights`, `direction_weights`, `local_velocity` (92-135).
- `motion/joints.rs`: `MotionJoints` (136-156), `MotionClips` (157-198), `ClipSlots` (199-211), `LegSampleParams` (212-219).
- `motion/state.rs`: `MotionState` struct, `Default`, `new`, `with_config`, `set_input`, `tick` (220-381), and the getters `weights`, `directional_amount`, `turn_amount`, `lean_roll_deg`, `lean_pitch_deg`, `tempo_scale` (382-419).
- `motion/legs.rs`: `impl MotionState` with `apply_legs` and `apply_legs_sampled` (420-494).
- `motion/lean.rs`: `impl MotionState` with `apply_lean` (495-520).
- `motion/blend_list.rs`: `ClipBlendList` (521-577).
Rust allows several `impl MotionState` blocks in different files; use that.

## 4. humanoid/src/foot_ik.rs (547 lines)
Hub `foot_ik.rs`: `mod`, `pub use` lines, the `const` block for epsilons and `KNEE_POLE_DIR` (18-29), made `pub(super)`.
- `foot_ik/config.rs`: `FOOT_IK_JSON_PATH` and `EMBEDDED_FOOT_IK_JSON` (15-16), `FootIkConfig` struct, Default, `from_json`, `load_shared` (33-92). **Path fix:** from this folder the include is `include_str!("../../../data/foot_ik.json")` (one more `../`).
- `foot_ik/joints.rs`: `GroundHit` (93-99), `LegJoints` (100-122), `FootJoints` (123-160).
- `foot_ik/smoothing.rs`: `SmoothedFoot` (161-172), `LegTarget` (173-180), `exp_alpha` (502-508), `normalize_or_up` (509-516), `clamp_normal_tilt` (517-532), `smooth_normal` (533-540).
- `foot_ik/state.rs`: `FootIkState` struct, `Default`, `new`, `with_config`, `probe_points`, `set_ground`, `set_active`, `tick`, `weight` (181-285); `reset_smoothing`, `speed_weight`, `update_probe_points` (384-414).
- `foot_ik/apply.rs`: `impl FootIkState` with `apply` (286-383).
- `foot_ik/solve.rs`: `solve_leg` (415-484), `find_any` (485-488), `hit_to_model` (489-501), `matrix_rotation` (541-547).

## 5. physics/src/world.rs (552 lines)
Hub `world.rs`: `mod` lines, the pub consts `CHUNK_SIZE`, `CHUNK_CELL`, `CHUNK_SAMPLES`, `CHUNK_CELLS` (7-10), `PhysicsWorld` struct, Default, `new`, `update_broad_phase` (47-74), and the tests (458-552). `physics/src/lib.rs` re-exports these by name from `world`, so keep them in the hub.
- `physics/src/world/groups.rs`: `world_collision_groups` (14-19), `world_pose` (20-25), `push_convex_parts` (26-46). Make them `pub(super)`.
- `physics/src/world/ground.rs`: `impl PhysicsWorld` with `add_ground_chunk`, `add_ground_chunk_deferred`, `add_ground_chunk_with_holes_deferred` (75-191).
- `physics/src/world/statics.rs`: `add_static`, `add_static_deferred`, `add_static_tagged`, `add_static_tagged_deferred`, `add_static_compound_deferred` (192-293).
- `physics/src/world/query.rs`: `remove`, `remove_deferred`, `collider_count`, `is_empty`, `ground_height`, `raycast`, `raycast_except` (294-371).
- `physics/src/world/nav.rs`: `StaticNavShape` struct (372-377), `collect_static_nav_shapes` (378-413), `push_nav_subshape` (414-457).

## Checks before you commit
- The gate: `tools/gate.sh --task tasks/R96-01-split-engine-humanoid-physics.md --quick` while fixing, then the full run until `GATE: PASS`.
- Each new file under 400 lines (aim 300). Hubs get smaller. Report `wc -l` of all files in Worker notes.
- Item check (rule 15 in common): list the `fn|struct|enum|impl|const|trait|type` names of each old file and confirm each appears once in the new set.
- Commit once: `git add` only the files in `Files:` above. Message: `R96-01: split engine, humanoid, physics long files`.

## Worker notes
- Done: 5 of 5 files split as pure moves. Hubs and new files (wc -l):
  - engine/src/app.rs 92 (hub keeps `struct App`, so children see its fields); app/display.rs 176, app/game_trait.rs 42, app/runner.rs 138, app/frame.rs 254 (`gpu_pass_json` is `pub(super)` in runner.rs).
  - engine/src/render/water.rs 94; water/patch.rs 132, uniforms.rs 33, cache.rs 34, renderer.rs 279, depth_copy.rs 75. `include_str!` fixed to `"../water.wgsl"` in renderer.rs. Struct fields and `WaterUniforms`/`VERTEX_LAYOUT` made `pub(super)`.
  - humanoid/src/motion.rs 42; motion/config.rs 64, direction.rs 59, joints.rs 84, state.rs 202, legs.rs 79, lean.rs 29, blend_list.rs 45. Deviation: `exp_alpha` and `wrap_angle` went to direction.rs (not blend_list.rs). Hub has `pub(crate) use joints::{ClipSlots, LegSampleParams}` because motion_tests.rs imports them.
  - humanoid/src/foot_ik.rs 39; foot_ik/config.rs 64 (`include_str!("../../../data/foot_ik.json")`), joints.rs 70, smoothing.rs 59, state.rs 140, apply.rs 102, solve.rs 96.
  - physics/src/world.rs 141 (hub keeps PhysicsWorld, consts, tests); world/groups.rs 35, ground.rs 120, statics.rs 108, query.rs 79, nav.rs 88.
- Shared lines needed: none.
- Item check (rule 15): every fn/struct/enum/const/type/trait of the 5 old files appears exactly once in hub + children. Extra entries are only `impl` blocks (split across files) and none are missing.
- Gate `--task` (full): clippy PASS, test PASS (3261 passed; needed assets/models.pack copied into the worktree, which is git-ignored).
- Gate `scope`: FAIL, not a code problem. The check compares all changed files with this task's `Files:` line only. The 46 extra files are groups B and C (R96-02, R96-03). Lead merge covers them.
- Gate `numbers`: FAIL on lines that were already in HEAD unchanged: `.1` tuple indexes in foot_ik/solve.rs and motion/lean.rs (false positives), and `[...; 6]` / `[None; 6]` in motion/blend_list.rs tagged `DECISIONS 2026-11-23` (the DECISIONS row for that date is missing; pre-existing).
- Not committed: the gate is not GATE: PASS on this task alone (see above). Lead decides how to commit the combined round.

## Gate report
- date: 2026-12-06
- base: main
- files changed (79): engine/src/app/display.rs, engine/src/app/frame.rs, engine/src/app/game_trait.rs, engine/src/app.rs, engine/src/app/runner.rs, engine/src/render/water/cache.rs, engine/src/render/water/depth_copy.rs, engine/src/render/water/patch.rs, engine/src/render/water/renderer.rs, engine/src/render/water.rs, engine/src/render/water/uniforms.rs, game_zombie/src/wandering_herds/manager/goals.rs, game_zombie/src/wandering_herds/manager/noise.rs, game_zombie/src/wandering_herds/manager/rng.rs, game_zombie/src/wandering_herds/manager.rs, game_zombie/src/wandering_herds/manager/save.rs, game_zombie/src/wandering_herds/manager/spawn.rs, game_zombie/src/wandering_herds/manager/step.rs, humanoid/src/foot_ik/apply.rs, humanoid/src/foot_ik/config.rs, humanoid/src/foot_ik/joints.rs, humanoid/src/foot_ik.rs, humanoid/src/foot_ik/smoothing.rs, humanoid/src/foot_ik/solve.rs, humanoid/src/foot_ik/state.rs, humanoid/src/motion/blend_list.rs, humanoid/src/motion/config.rs, humanoid/src/motion/direction.rs, humanoid/src/motion/joints.rs, humanoid/src/motion/lean.rs, humanoid/src/motion/legs.rs, humanoid/src/motion.rs, humanoid/src/motion/state.rs, physics/src/world/ground.rs, physics/src/world/groups.rs, physics/src/world/nav.rs, physics/src/world/query.rs, physics/src/world.rs, physics/src/world/statics.rs, rotland/src/app/frame_actors_combat/guard.rs, rotland/src/app/frame_actors_combat/melee.rs, rotland/src/app/frame_actors_combat/ranged.rs, rotland/src/app/frame_actors_combat.rs, rotland/src/app/metro_flags/geometry.rs, rotland/src/app/metro_flags/pose.rs, rotland/src/app/metro_flags.rs, rotland/src/app/metro_flags/spot.rs, rotland/src/app/metro_flags/towers.rs, rotland/src/app/start_world/camp_setup.rs, rotland/src/app/start_world/entities.rs, rotland/src/app/start_world/finish.rs, rotland/src/app/start_world/reset.rs, rotland/src/app/start_world/restore.rs, rotland/src/app/start_world.rs, rotland/src/app/start_world/stream_start.rs, rotland/src/app/test_flags/apply/boat_tp.rs, rotland/src/app/test_flags/apply/care.rs, rotland/src/app/test_flags/apply/danger.rs, rotland/src/app/test_flags/apply/horse_tp.rs, rotland/src/app/test_flags/apply/noise.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/apply/startup.rs, rotland/src/horse_tame_play/run/consts.rs, rotland/src/horse_tame_play/run/helpers.rs, rotland/src/horse_tame_play/run/home_route.rs, rotland/src/horse_tame_play/run/input.rs, rotland/src/horse_tame_play/run/place.rs, rotland/src/horse_tame_play/run/plan.rs, rotland/src/horse_tame_play/run/report.rs, rotland/src/horse_tame_play/run.rs, rotland/src/horse_tame_play/run/tame_run.rs, rotland/src/horse_tame_play/run/update.rs, tasks/R96-01-split-engine-humanoid-physics.md, world/src/metro/climb/chunk.rs, world/src/metro/climb/config.rs, world/src/metro/climb.rs, world/src/metro/climb/stops.rs, world/src/metro/climb/towers.rs, world/src/metro/climb/types.rs
- tests passed: 3261
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
