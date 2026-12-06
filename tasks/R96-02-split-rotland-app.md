# R96-02: Split long files, group B (rotland app and horse run)

Plan: `docs/PLAN_2.0.md` (R96 row). Rules: `tasks/R96-common.md` (READ IT FIRST: pure move, hub keeps old path, no parent edits). Rules: `AGENTS.md`, `tasks/LEAD.md`.
No `Test:` line. No new tests, no new numbers, no data changes.

Files: rotland/src/app/render_frame.rs, rotland/src/app/render_frame/, rotland/src/app/metro_flags.rs, rotland/src/app/metro_flags/, rotland/src/app/frame_actors_combat.rs, rotland/src/app/frame_actors_combat/, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/apply/, rotland/src/app/start_world.rs, rotland/src/app/start_world/, rotland/src/horse_tame_play/run.rs, rotland/src/horse_tame_play/run/

## Start check
1. `git log --oneline -1` must show `96f45f53` or later. Else `git merge --ff-only main` on your branch.
2. Own git worktree. Run `tools/seed_target.sh` once. Never touch `main`. Never push. Never `git add -A`.

## Goal
Six files. Each stays as the hub at its old path. Children go in the folder with the hub's name. Line numbers are from the current code. Check them with `sed -n` before you cut; if a line differs, find the item with `grep -n` and move the item.

## Shared-name warning (test_flags/apply)
`rotland/src/app/test_flags/` already has `boat.rs`, `horse.rs`, `gear.rs`, `tp.rs`, `subway.rs`. Inside `apply/`, `super` means `apply`, not `test_flags`. So a child must write `super::super::boat` (or `crate::app::test_flags::boat`) for those. Check every `use super::` you copy.

## 1. render_frame.rs (625 lines, one big fn `render_frame` at line 25)
Hub keeps: the `use` lines, the existing `mod beds; ... mod torches;` lines (11-22), and `pub fn render_frame` as a short orchestration that calls phase functions. Phase cut points are the comment markers and blank lines near these lines:
- `render_frame/setup.rs`: quality, pose, bed and car lists, lines ~25-135 (`graphics::quality_name` ... `placed` list).
- `render_frame/lighting.rs`: sun, flashlight, weather light, lamp lights, zombie views, lines ~134-265.
- `render_frame/draw_items.rs`: main and shadow batches, car drive pose, people, zombies, animals, lines ~266-550.
- `render_frame/fx.rs`: car emissives, smoke, blood, holes, puddles, footprints, lines ~551-625.
Pass locals as parameters or a small struct. Keep the order of every read and write. If the borrow checker forces a logic change, STOP and write it under Worker notes.

## 2. metro_flags.rs (583 lines)
Hub keeps: `use` lines, the `const` block (21-47, `pub(super)` where children need them), the `#[path = "metro_flags_tests.rs"] mod tests;` lines (581-583, unchanged), `mod` lines, and every old `pub` item re-exported with `pub use` so the callers still compile.
- `metro_flags/spot.rs`: `MetroSpot` enum and `impl` with `parse` (50-233).
- `metro_flags/geometry.rs`: `TopView` (234-240), `MetroPose` (241-248), `yaw_facing` (249-254), `top_spring` (255-259), `nearest_avenue`, `nearest_street` (260-271), `edge_pose`, `core_pose` (272-283), `point_back_from_end`, `highway_pose` (284-308), `town_view_pose` (309-316), `top_pose` (317-323), `tower_front_dir` (324-328).
- `metro_flags/towers.rs`: `lobby_pose` (329-334), `point_on_segment_at_dist` (335-357), `landmark_pose` (358-377), `nearest_tower_of_style`, `style_pose` (378-397).
- `metro_flags/pose.rs`: `metro_pose` (398-582) with its `use super::metro_flags_r41::...` ... `r47` imports.

## 3. frame_actors_combat.rs (543 lines)
Hub keeps: `use` lines, `mod` lines, and the tests (487-543). Tests use `super::*`, so the hub must re-import anything they need.
- `frame_actors_combat/melee.rs`: `melee_hit_feels`, `keep_waiting_noises`, `step_melee_and_respawn` (14-165).
- `frame_actors_combat/guard.rs`: `step_guard` (166-234).
- `frame_actors_combat/ranged.rs`: `step_ranged_and_projectiles` (235-486).
All keep `pub(super)` where they are now.

## 4. test_flags/apply.rs (533 lines)
Hub `apply.rs` keeps `use` lines, `mod` lines, and `pub fn apply_startup` as a re-export or a short fn. `pub(super) use` for `fight_weapon_id` so `apply::fight_weapon_id` still resolves (check callers with grep).
- `test_flags/apply/startup.rs`: `apply_startup` (27-172).
- `test_flags/apply/noise.rs`: `apply_noise_demo` (173-185).
- `test_flags/apply/boat_tp.rs`: `apply_boat_tp` (186-272), `seat_in_first_boat` (273-289).
- `test_flags/apply/care.rs`: `apply_care_scene` (290-340).
- `test_flags/apply/horse_tp.rs`: `apply_horse_tp` (341-423).
- `test_flags/apply/danger.rs`: consts (424-434), `fight_weapon_id` (435-445), `apply_danger_pictures` (446-508), `ride_picture_for` (509-533).

## 5. start_world.rs (527 lines, ONE big fn `start_world` at line 21)
Hub keeps `use` lines, `mod` lines, `pub fn start_world` as the orchestration. Phase cut points (nearest comment or blank line):
- `start_world/generator.rs`: world load and config, spawn point, first setup, lines ~21-128.
- `start_world/restore.rs`: saved game restore (save file, horses, boats, camp save state), lines ~129-300.
- `start_world/camp_setup.rs`: camp car, beds, fire, scene flags (`--animals`, `--campfires`, `dog`, `drive`), lines ~300-414.
- `start_world/stream_start.rs`: streamer, first ring, zombies spawn, lines ~415-527.
Pass locals as parameters or a small struct. Keep the order of every step (order matters: streamer before first ring, ring before zombies).

## 6. horse_tame_play/run.rs (539 lines)
Hub `run.rs` keeps `use` lines, `mod` lines, and `pub use` for every old `pub` item (so `horse_tame_play::run::PASS_MIN_S`, `RunKind`, `TameRun`, `place_pose`, `script_input`, `aim_input`, etc. still resolve).
- `run/consts.rs`: all consts (19-68). `pub const` stays `pub`.
- `run/plan.rs`: `RunKind` (71-76), `RunPhase` (77-90), `Plan` (91-100).
- `run/tame_run.rs`: `TameRun` struct (101-132), `new` (133-165), `home` (166-177).
- `run/update.rs`: `impl TameRun` with `update` (178-201), `tame_plan` (202-244), `follow_plan` (245-267), `home_plan` (268-298).
- `run/report.rs`: `finish`, `abort`, `verdict`, `report` (299-362).
- `run/helpers.rs`: `yaw_facing` (363-367), `food_count` (368-372), `box_dist` (373-378).
- `run/home_route.rs`: `HomeRoute` (379-387), `home_route` (388-408), `start_home` (409-430).
- `run/place.rs`: `place_pose` (431-487).
- `run/input.rs`: `script_input` (488-530), `aim_input` (531-539).

## Checks before you commit
- The gate: `tools/gate.sh --task tasks/R96-02-split-rotland-app.md --quick` while fixing, then the full run until `GATE: PASS`.
- Each new file under 400 lines (aim 300). The two big fns (render_frame, start_world) must end under 300 lines each; their phase files must be under 400.
- Item check (rule 15 in common) for each of the six old files.
- Commit once: `git add` only the files in `Files:`. Message: `R96-02: split rotland app and horse run long files`.

## Worker notes
- Done (5 of 6 files split): hub line counts
  - metro_flags.rs 65; metro_flags/spot.rs 183, geometry.rs 97, towers.rs 69, pose.rs 186. `metro_pose` kept in pose.rs (not split further).
  - frame_actors_combat.rs 80; frame_actors_combat/melee.rs 153, guard.rs 69, ranged.rs 254. Items are `pub(in crate::app)` (same visibility as before via `pub(super)` on the hub).
  - test_flags/apply.rs 39; apply/startup.rs 146, noise.rs 16, boat_tp.rs 101, care.rs 55, horse_tp.rs 84, danger.rs 113. `fight_weapon_id` is `pub(in crate::app::test_flags)`. Body `super::` paths became `super::super::` (test_flags siblings).
  - start_world.rs 79 (hub keeps the signature and calls the phases in the original order); start_world/reset.rs 65, entities.rs 110, restore.rs 103, camp_setup.rs 126, stream_start.rs 73, finish.rs 65. Phase fns are new names (reset_world, spawn_entities, restore_saved_game, camp_setup, start_streaming, finish_world); bodies are the original lines. `spawn_entities` and `start_streaming` have `#[allow]` only if clippy needed it (clippy passes).
  - horse_tame_play/run.rs 38 (hub: consts re-exported, all `pub` items reachable at the old path); run/consts.rs 54, plan.rs 30, tame_run.rs 80, update.rs 124, report.rs 66, helpers.rs 16, home_route.rs 52, place.rs 59, input.rs 56. Body `super::` became `super::super::`.
- NOT SPLIT: rotland/src/app/render_frame.rs stays 625 lines, unchanged. Problem: `render_frame` is one ~600-line function. It holds `renderer` (from render) and `streamer` (from world) from the `let ... else { return; }` at line ~64 until the end, plus `items`, `main`, `shadow` and `lighting`. Cutting it into phase functions needs those borrows and the early return to change shape, which is a logic change. Per rule 7 I stopped. Lead decides (e.g. a context struct in a later round).
- Shared lines needed: none.
- Item check: all old items of the 5 split files appear exactly once (extra entries are only the new phase fns in start_world and split `impl` blocks).
- Gate `--quick` PASS. Full gate: clippy PASS, test PASS (3261). Scope/numbers: see R96-01 notes (per-task scope limit).
