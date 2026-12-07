# v2.0.1 wave 9-A notes

Pure code-quality split of the six longest non-test functions in
`rotland/src/app/frame_world/`, `rotland/src/play/` and `rotland/src/build_mode/`.
No gameplay, look or behaviour change; every number and the order of operations stay the same.

## Split functions (file:function, old lines -> new longest function in that file/family)

- `build_mode/ui.rs:draw_build_mode_ui`: 199 -> 58 (`ghost_screen_rect`). Helpers: `draw_ghost_overlay`, `ghost_colors`, `ghost_screen_rect`, `paint_ghost_overlay`, `draw_bottom_panel`, `draw_cost_line`, `draw_status_messages`.
- `app/frame_world/car_interact.rs:car_block`: 196 -> 77 (`drivable_car_prompt`). Helpers: `car_and_trunk_prompt`, `parked_trunk_prompt`, `drivable_car_prompt`, `motor_boat_prompt`, `boat_enter_prompt` (moved to `car_interact/prompts.rs`).
- `app/frame_world/world_prompts.rs:world_block`: 183 -> 63 (`world_props_interact`). Helpers: `rescue_radio_ticks`, `apply_safe_house_effect`, `safe_house_frame`, `world_props_interact`, `farm_interact`, `apply_world_prompts` (moved to `world_prompts/interact.rs`).
- `play/spawn.rs:spawn_tick`: 179 -> 73 (`spawn_tick`); the largest extracted helper is 80 (`spawn_wave`). Helpers: `active_non_herd`, `director_frame`, `steer_hordes`, `handle_director_events`, `spawn_wave` (moved to `spawn/waves.rs`).
- `app/frame_world/npc_prompts.rs:npc_block`: 161 -> 72 (`npc_block`). Helpers: `dog_breeder_prompt`, `camp_npc_prompt`, `gunsmith_prompt`, `camp_service_prompt`, `ladder_prompt`, `dealer_block` (the existing dealer helper moved too) in `npc_prompts/prompts.rs`.
- `app/frame_world/gun.rs:gun_block`: 155 -> 71 (`apply_shot_feedback`). Helpers: `run_shoot`, `apply_shot_feedback`.

## Child files (hubs kept their path)

The hubs that passed ~300 lines now declare a child module and keep only their public entry points:
`car_interact/prompts.rs`, `world_prompts/interact.rs`, `npc_prompts/prompts.rs`, `spawn/waves.rs`.
Parent `mod.rs` files were not edited; each hub declares `mod <child>;` itself.

## Left unchanged

- `play/spawn.rs:spawn_camp_night_attack` (86 lines) was already long before this wave but is not one
  of the six longest and was outside the task's list, so it stays as it is.
- `play/spawn.rs:spawn_test_horde` and `pick_core_zombie_kind` were already short and stay unchanged.

## Checks

- Test count before/after: 3288 / 3288 (no test added or removed).
- `tools/gate.sh` (full): clippy PASS, test PASS (3288), scope SKIP (no task Files: line), numbers PASS, unused PASS, `GATE: PASS`.
