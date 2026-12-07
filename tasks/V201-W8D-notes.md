# V2.0.1 Wave 8-D notes: long functions in camp/zombie/core/humanoid

Pure moves only. No test added or removed, no number changed.

## Functions split (old length -> new longest piece)

- `humanoid/src/animator/update.rs::update` (186) -> helpers `take_step`, `tick_held_or_dying`, `update_mount`, `update_air`, `advance_layers`, `update_ik` (longest 45).
- `game_camp/src/building/siege/system.rs::tick` (167) -> helpers in child `system/helpers.rs`: `gather_candidates`, `fill_targets`, `cadence_due`, `apply_hit` (tick now 78, longest helper 62).
- `game_camp/src/guild/companion/smart_step.rs::execute_smart_intent` (145) -> per-intent helpers in child `smart_step/execute.rs`: `retreat`, `heal`, `reload`, `take_cover`, `protect` (longest 44).
- `game_camp/src/building/plan.rs::check` (126) -> `cell_bounds`, `overlap_invalid`, `support_invalid`, `slope_invalid`, `placement_transform`.
- `game_camp/src/camp/npc.rs::default_settlement_npcs` (124) -> `push_npc` (now 52).
- `humanoid/src/full_body.rs::advance` (112) -> helpers in child `full_body/advance.rs`: `advance_prev`, `advance_current_time`, `apply_stop_fade`, `update_playback_weight` (longest 47).

## Child files (hub keeps its path)

- `game_camp/src/building/siege/system/helpers.rs` (declared by `system.rs`)
- `game_camp/src/guild/companion/smart_step/execute.rs` (declared by `smart_step.rs`)
- `humanoid/src/full_body/advance.rs` (declared by `full_body.rs`)

## Left unchanged

- `smart_step.rs::plan_smart_intent` (89) and `maybe_speak` (81) were already below the six longest and are outside this task's list.
- No behaviour, ordering, floating-point expression or constant was changed; each arm/block was copied verbatim into its helper.
