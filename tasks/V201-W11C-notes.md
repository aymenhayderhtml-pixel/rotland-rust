# V201-W11C notes: long-function split, rotland batch 3

Pure moves only: no logic, order, maths or numbers changed; no tests added or removed.

| file:function | old lines | new longest |
|---|---|---|
| app/frame_actors_combat/melee.rs:step_melee_and_respawn | 139 | 77 (helpers: update_fp_view, play_melee_audio, apply_melee_hit_wear, respawn_player) |
| app/frame_team.rs:update | 135 | 36 (helpers in app/frame_team/update.rs, longest update_figures 56) |
| ground_detail.rs:update | 132 | 34 (helpers in ground_detail/update.rs, longest fill_cells 56) |
| app/metro_flags_r43.rs:r43_pose | 132 | 31 (one helper per spot arm) |
| dev_panel/zombie_views.rs:draw | 126 | 52 (one helper per view) |
| play_metro.rs:tick | 123 | 63 (helpers in play_metro/herd_tick.rs, longest update_active_route 50) |
| app/start_world/camp_setup.rs:camp_setup | 123 | 28 (helpers per setup step) |
| app/frame_world/horse_interact.rs:horse_block | 121 | 71 (helpers: tamed_slot, wild_slot, health_prompt) |

## Worker notes

- Files left unchanged: none; all 8 targets are now under 80 lines.
- `ground_detail.rs` passed ~300 lines after the first split (327), so its new helpers were moved to `ground_detail/update.rs` (it already had a `ground_detail/` child folder).
- `frame_team.rs` and `play_metro.rs` were already over ~300 lines, so their helpers live in `frame_team/update.rs` and `play_metro/herd_tick.rs`.
- Three helpers take more than 7 arguments and carry `#[allow(clippy::too_many_arguments)]` (same pattern as the existing `tick`).
