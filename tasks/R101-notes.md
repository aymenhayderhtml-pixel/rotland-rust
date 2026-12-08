# R101 notes: passenger train, rail line and stations

Test: train

Files: world/src/rail/*, world/src/lib.rs, world/src/generator/types.rs, world/src/generator/height.rs, world/src/generator/query.rs, world/src/generator_world/construction.rs, world/src/generator_world/constructors.rs, world/src/generator_contents/contents.rs, world/src/generator_contents/props.rs, game_player/src/train/*, game_player/src/lib.rs, game_player/src/riding.rs, game/src/lib.rs, rotland/src/train_play.rs, rotland/src/train_play/*, rotland/src/train_save.rs, rotland/src/main.rs, rotland/src/app/frame_actors/update.rs, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/setup.rs, rotland/src/app/render_frame/train.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/save_load.rs, rotland/src/app/start_world/restore.rs, rotland/src/app/state/player.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/from_scene.rs, rotland/src/app/test_flags/from_scene/checks.rs, rotland/src/app/test_flags/apply/startup.rs, rotland/src/scene/setup.rs, rotland_ui/src/hud/mod.rs, rotland_ui/src/hud/train.rs, rotland_ui/src/map_ui/draw_city/streets.rs, rotland_ui/src/map_ui/draw_icons.rs, tools/blender/train/*, assets/models/train/*, data/train.json, data/scenes/train_station.json, data/scenes/train_ride.json, docs/DECISIONS.md, docs/screenshots/r101/*, tasks/R101-notes.md

## Pictures

- `docs/screenshots/r101/train_loco_front.jpg`, `train_loco_side.jpg`, `train_car_front.jpg`, `train_car_side.jpg`: 800 px Blender renders.
- `docs/screenshots/r101/train_station.jpg`: in-game, standing on the platform with the stopped train.
- `docs/screenshots/r101/train_ride.jpg`: in-game, riding on the carriage platform.
- Triangle counts: locomotive 12,940; carriage 12,188 (owner asked for 12,000+ per car).

## What it does

- **Rail line:** a closed loop through the four outer towns. Each station sits just outside its town; the route order is in `data/train.json`. The terrain under the track is graded with a smoothed height field (the same idea as roads), so rails sit on the ground rather than floating or sinking.
- **Track and stations in the world:** 8 m track pieces (rails, sleepers, spikes, ballast) and a platform, shelter and sign at every station are placed as normal chunk props, so they stream in and out like town buildings.
- **The train:** an armoured diesel locomotive and a passenger carriage run the loop on a timetable. It waits 20 s at each stop and runs at 12 m/s.
- **Riding:** press E at a station while the train is stopped, then press a number to pick a stop. You stand on the carriage's rear platform (the camera follows; you can look around and shoot). The ride ends automatically at the stop you picked; E while stopped also gets off early.
- **Danger:** while riding, a leg can be blocked by a zombie group (clear them) or a wreck (press E), and zombies can climb aboard at a stop. Chances and counts are in `data/train.json`.
- **Map:** the rail line and each station are drawn on the big map.
- **Save:** the train's distance, next stop, dwell time and your destination are saved under `systems.extra["train"]`. Old saves have no key and start a fresh train at station 0.

## Data (`data/train.json`)

- Geometry: `track_half_width_m`, `track_flatten_edge_m`, `point_spacing_m`, `smooth_window_m`, `station_margin_m`, `platform_offset_m`, `platform_length_m`, `track_piece_m`.
- Running: `speed_mps`, `stop_seconds`, `board_radius_m`, `car_spacing_m`, `car_seat_along_m`, `car_seat_up_m`, `ride_camera_back_m`, `ride_camera_up_m`.
- Danger: `block_chance`, `wreck_share`, `block_zombies`, `block_clear_radius_m`, `climb_chance`, `climb_zombies`.
- `stations` (town id + display name) and `route` (town ids in running order).

## How to test in game

1. Start the game normally, walk to an outer town, find the station platform beside the track and wait for the train. Press E while it is stopped, pick a stop with a number key, and ride.
2. Or use the two picture scenes:
   `target/debug/rotland --scene=data/scenes/train_station.json --save-dir=/tmp/r101-saves --out=/tmp/r101/station`
   `target/debug/rotland --scene=data/scenes/train_ride.json --save-dir=/tmp/r101-saves --out=/tmp/r101/ride`
3. Unit tests: `cargo test train` (rules) and `cargo test rail` (line, height field, props).

## Shared-file edits (other helpers work at the same time)

- `game_player/src/riding.rs`: added the `Riding::Train(String)` variant and `train_id()`.
- `game_player/src/lib.rs`, `game/src/lib.rs`: register and re-export the `train` module.
- `rotland/src/app/state/player.rs`: one `ActorsState.train` field (Option, defaults None).
- `rotland/src/app/frame_actors/update.rs`: one train step call, the walking lock while riding, and getting off on death/downed.
- `rotland/src/app/render_frame.rs` + `setup.rs`: register and call the train drawing.
- `rotland/src/app/frame_ui/hud.rs`: draws the stop picker and ride/block lines.
- `rotland/src/app/save_load.rs` and `start_world/restore.rs`: save/restore the train.
- `rotland/src/app/test_flags/*` and `rotland/src/scene/setup.rs`: the `setup.train = "station" | "ride"` picture flag.
- `rotland_ui/src/map_ui/*`: the rail line and station icons on the big map.
- `world/src/generator*`: the rail line and its height field are part of the world generator like roads.

## Known issues

- The station platform is a visual prop with no separate collider; the terrain itself is graded flat at the station, so walking up to the train works.
- "Zombies climb on" spawns boarders beside the carriage rather than animating a climb; they then chase and attack normally.
- The train is one locomotive plus one carriage (the task's model list), not a long consist.
- No sounds were added (the task forbids them).

## Questions

- Should the train have more than one carriage, or a second carriage for each stop of the loop?

## Gate report
- date: 2026-12-08
- base: main
- files changed (68): assets/models/train/train_car.glb, assets/models/train/train_loco.glb, assets/models/train/train_platform.glb, assets/models/train/train_shelter.glb, assets/models/train/train_sign.glb, assets/models/train/train_track.glb, assets/models/train/train_wreck.glb, data/scenes/train_ride.json, data/scenes/train_station.json, data/train.json, docs/DECISIONS.md, docs/screenshots/r101/train_car_front.jpg, docs/screenshots/r101/train_car_side.jpg, docs/screenshots/r101/train_loco_front.jpg, docs/screenshots/r101/train_loco_side.jpg, docs/screenshots/r101/train_ride.jpg, docs/screenshots/r101/train_station.jpg, game_player/src/lib.rs, game_player/src/riding.rs, game_player/src/train/config.rs, game_player/src/train/mod.rs, game_player/src/train/save.rs, game_player/src/train/state.rs, game_player/src/train/tests.rs, game/src/lib.rs, rotland/src/app/frame_actors/update.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/setup.rs, rotland/src/app/render_frame/train.rs, rotland/src/app/save_load.rs, rotland/src/app/start_world/restore.rs, rotland/src/app/state/player.rs, rotland/src/app/test_flags/apply/startup.rs, rotland/src/app/test_flags/from_scene/checks.rs, rotland/src/app/test_flags/from_scene.rs, rotland/src/app/test_flags/mod.rs, rotland/src/main.rs, rotland/src/scene/setup.rs, rotland/src/train_play/board.rs, rotland/src/train_play/events.rs, rotland/src/train_play/pose.rs, rotland/src/train_play.rs, rotland/src/train_save.rs, rotland_ui/src/hud/mod.rs, rotland_ui/src/hud/train.rs, rotland_ui/src/map_ui/draw_city/streets.rs, rotland_ui/src/map_ui/draw_icons.rs, tasks/R101-notes.md, tools/blender/train/build_train.py, tools/blender/train/render_previews.py, tools/blender/train/train_cars.py, tools/blender/train/train_geom.py, tools/blender/train/train_world.py, world/src/generator_contents/contents.rs, world/src/generator_contents/props.rs, world/src/generator/height.rs, world/src/generator/query.rs, world/src/generator/types.rs, world/src/generator_world/construction.rs, world/src/generator_world/constructors.rs, world/src/lib.rs, world/src/rail/data.rs, world/src/rail/height.rs, world/src/rail/line.rs, world/src/rail/mod.rs, world/src/rail/props.rs, world/src/rail/tests.rs
- tests passed: 3301
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
