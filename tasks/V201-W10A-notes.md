# v2.0.1 wave 10-A notes

Pure-move split of the 6 longest non-test functions in `rotland/src/`, skipping
`app/frame_world/`, `play/` and `build_mode/`. No logic, order, maths or numbers changed.

| file:function | old lines | new length | helpers |
|---|---|---|---|
| `app/frame_ui/camp.rs:camp_screens` | 155 | 61 | `doctor_heal`, `mechanic_repair`, `guild_hand_in`, `apply_camp_action` |
| `mega_herd_play.rs:tick` | 151 | 60 | moved to child `mega_herd_play/tick.rs`: `sync_active_centroids`, `despawn_herds`, `spawn_herds`, `steer_active_herds`, `update_horde_warnings` |
| `app/frame_sim_zombies/poi.rs:step_poi_zombies` | 145 | 16 | `rebuild_poi_sites`, `step_poi_spawns`, `despawn_and_credit_pois` |
| `streaming_metro/chunk_upload.rs:upload` | 142 | 52 | `base_colliders`, `chunk_models`, `place_models`, `add_static_prop_collider` |
| `app/render_frame/player_pose.rs:pose_on_foot` | 142 | 53 | child `player_pose/on_foot.rs`: `update_animator`, `push_third_person`, `push_first_person` |
| `app/frame_cars.rs:car_ramming` | 142 | 55 | child `frame_cars/ramming.rs`: `handle_tailgate`, `sync_car_chunks`, `set_trunk_targets`, `sync_car_solids`, `run_over_targets`, `update_car_audio`, `handle_flip_recovered` |

Files that passed ~300 lines got a child folder named after the hub (`mega_herd_play/`,
`frame_cars/`, `player_pose/`) and the hub declares its own child module; no parent `mod.rs` was edited.

Left unchanged: everything outside `rotland/src/`; the three excluded folders; all tests.
