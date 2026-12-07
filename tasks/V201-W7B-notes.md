# V2.0.1 wave 7-B notes

Pure refactor: six long functions cut into phases, no behaviour change.
Branch: `t3/a5e1a0cb`.

## Functions

### generate_lots (`world/src/city/lots.rs`)
- `generate_lots` 42
- `block_usable_bounds` 44
- `choose_building` 16
- `place_block_lots` 56
- `lot_collides` 11 (unchanged helper, now shared with the child module)
- child `lots/sides.rs`: `try_side` 26, `lot` 16, `try_south` 49, `try_north` 49, `try_west` 49, `try_east` 49

### place_street_props (`world/src/city/place.rs`)
- `place_street_props` 11
- child `place/props.rs`: `pick_weighted` 10, `in_chunk` 5, `dir_yaw` 3, `street_segment_props` 21, `segment_lamps` 30, `segment_blockers` 57, `segment_bus_stop` 35, `segment_clutter` 67
- child `place/scatter.rs`: `outskirts_fences` 34, `road_wrecks` 35, `dedupe` 19

### step_ranged_and_projectiles (`rotland/src/app/frame_actors_combat/ranged.rs`)
- `step_ranged_and_projectiles` 46
- child `ranged/phases.rs`: `step_spear` 26, `step_bow_or_crossbow` 19, `step_crossbow` 46, `crossbow_shot` 27, `crossbow_reload_started` 9, `crossbow_reload_finished` 6, `crossbow_hud` 10, `step_bow` 21, `aim_bow_fov` 9, `bow_release` 34, `bow_hud` 7, `is_broken` 6, `broken_notice` 8
- child `ranged/projectiles.rs`: `step_projectiles` 58

### update_actors (`rotland/src/app/frame_actors.rs`)
- `update_actors` 31
- child `frame_actors/update.rs`: `step_frame` 5, `step_downed` 27, `step_incapacitated_vehicles` 58, `step_playing` 47
- child `frame_actors/update/rides.rs`: `prepare_actions` 16, `update_rig` 7, `step_boat_rider` 70, `step_horse` 19, `step_movement` 27
- child `frame_actors/update/combat.rs`: `step_combat` 48, `step_guard_and_weapons` 64

### init (`rotland/src/app/startup.rs`)
- `init` 23
- child `startup/args.rs`: `apply_scene_args` 38, `apply_session_args` 4, `muted` 8, `apply_audio` 5, `apply_menu_args` 26, `apply_dev_test_args` 63
- child `startup/setup.rs`: `create_renderer` 4, `setup_saves` 62, `load_model_pack` 6, `start_world_and_bench` 22, `apply_starting_hand` 39

### hub_panel (`rotland/src/app/frame_ui/hub.rs`)
- `hub_panel` 36
- child `hub/view.rs`: `build_view` 55, `draw_hub` 52, `build_map` 32, `gather_hub` 61
- child `hub/actions.rs`: `apply` 44, `trunk_move` 49, `craft` 18, `dog_command` 19, `rename_dog` 6, `cancel_craft` 11, `bag_action` 13

## Left unchanged
None. All six functions were split; no borrow-checker conflict forced a function to stay whole.

## Tests
- Before: 3288 passed (full gate on the untouched worktree)
- After: 3288 passed (full gate)

## Gate
GATE: PASS
