# V2.0.1 wave 5-B — split rotland files (pure move)

Branch: t3/6d4db0b3
Commit: v2.0.1 wave 5-B: split rotland files (pure move)

## New files (line counts)

| Hub | New child | Lines |
|---|---|---|
| rotland/src/explosion_view.rs | explosion_view/config.rs | 71 |
| | explosion_view/mesh.rs | 102 |
| | explosion_view/view.rs | 317 |
| rotland/src/app/anim_shot.rs | app/anim_shot/apply.rs | 79 |
| | app/anim_shot/pose.rs | 125 |
| | app/anim_shot/state.rs | 71 |
| rotland/src/camp_upgrade_view.rs | camp_upgrade_view/cli_levels.rs | 63 |
| | camp_upgrade_view/view.rs | 161 |
| rotland/src/streaming_metro.rs | streaming_metro/camp_model.rs | 37 |
| | streaming_metro/chunk_upload.rs | 172 |
| | streaming_metro/collider_shapes.rs | 150 |
| | streaming_metro/metro_chunk.rs | 113 |
| rotland/src/app/minimap_draw.rs | app/minimap_draw/features.rs | 165 |
| | app/minimap_draw/markers.rs | 137 |
| | app/minimap_draw/streets.rs | 109 |
| rotland/src/region_banner.rs | region_banner/state.rs | 60 |
| | region_banner/tracker.rs | 116 |
| rotland/src/app/bench.rs | app/bench/state.rs | 169 |
| | app/bench/stats.rs | 125 |
| | app/bench/types.rs | 22 |
| rotland/src/app/frame_sim_zombies.rs | app/frame_sim_zombies/poi.rs | 150 |
| | app/frame_sim_zombies/step.rs | 238 |
| | app/frame_sim_zombies/voices.rs | 32 |
| rotland/src/car_visuals.rs | car_visuals/markers.rs | 67 |
| | car_visuals/mesh.rs | 160 |
| | car_visuals/smoke.rs | 186 |
| rotland/src/boat_world.rs | boat_world/boat_state.rs | 190 |
| | boat_world/world_tests.rs | 203 |
| rotland/src/storage_play.rs | storage_play/demo.rs | 108 |
| | storage_play/rules.rs | 129 |

Every file is under 300 lines except explosion_view/view.rs (317), which stays one
file because moving `draw` to a sibling module would need extra field visibility only
to satisfy module privacy; 317 is inside the 400 max.

## Files left unchanged

None. All 11 files were split.

## Notes on the move

- `camp_upgrade_view.rs` and `streaming_metro.rs` are loaded through `#[path]` from
  their parents, so their children are declared with an explicit `#[path]` in the hub
  (`#[path = "<hub>/<child>.rs"]`). Without it, Rust looks for the child next to the
  hub's parent directory instead of in the hub folder.
- Public names are re-exported from each hub. Re-exports that the binary itself never
  uses carry `#[allow(unused_imports)]` so the original public surface is preserved
  and clippy stays clean.
- A few items needed the same visibility they had inside the old single module:
  `BoatWorld` fields `cfg`/`motor_cfg`/`hold_cfg` are `pub(super)` (other files in the
  boat_world folder read them), and the streaming helpers are `pub(crate)` where the
  old `pub(super)` was effectively crate-wide.

## Test count

- `#[test]` attributes: 3304 before (git HEAD) / 3304 after.
- Full gate run: 3282 passed, 0 failed.

## Gate

GATE: PASS
