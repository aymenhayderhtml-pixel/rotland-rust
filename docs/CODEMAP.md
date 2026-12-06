# Code map

Where things live in the Rust workspace (`/home/aymen/Documents/rotland-rust`). Read this once, then open only the files your task needs. The list of crates and files at the end is generated from the code by `tools/gen_codemap.py`; the rest is hand-written here.

## 1. Boot and runtime

- **Entry point:** `rotland/src/main.rs` (`fn main`, `impl Game for R0`). `R0` is handed to `engine::run`.
- **Engine loop** (`engine/src/app.rs`): flags, window, GPU (`gpu.rs`), then per frame `Game::update`, `Game::render`, `Game::ui`. Screenshots and `--stats` JSON.
- **Frame steps** (`rotland/src/app/`): `frame_input.rs` (keys), `frame_sim.rs`, `frame_sim_player.rs`, `frame_sim_zombies.rs`, `frame_sim_actors.rs` (simulation), `frame_actors*.rs`, `frame_team*.rs`, `frame_siege.rs`, `frame_guild.rs`, `frame_cars.rs`, `frame_camp.rs`, `frame_water.rs`, `frame_warmth.rs`, `frame_boats.rs`, `frame_horses.rs`, `frame_audio.rs`. Folders: `frame_world/` (prompts, gun, focus, car and corpse interaction), `frame_ui/` (`hud/`, `camp/`, `hub/`). `render_frame.rs` + `render_frame/` (`prep`, `beds`, `campfire`, `cars`, `emissive`, `post`, `stream`, `boats`, `boat_pose`, `graphics`, `ride_pose`).
- **Startup and saves:** `startup.rs` (flags to start state), `start_world.rs` (new game), `save_load.rs` (save and load), `state.rs` (state groups), `stats.rs` (stats JSON), `spikes.rs`, `bench.rs`, `anim_shot.rs`.
- **Test flags:** `metro_flags*.rs` (one file per round's `--metro=` poses) and `test_flags/` (parse, pose, gear, tp, tunnel, subway, safehouse, recruits, `hit_feel.rs` for `--hit-feel=fight|gun|horde20`, `broken_loops.rs` for `--broken-loops=bounty|water|cars|ammo|pins`).
- **Runtime paths:** always find files with `paths::repo_path("data/...")` (`paths/src/lib.rs`). Never use `env!("CARGO_MANIFEST_DIR")`.
- **Graphics presets:** Low / Medium / High in `rotland_ui/src/graphics_presets.rs` (numbers in `data/graphics_presets.json`). Applied in `rotland/src/app/render_frame/graphics.rs` and `rotland/src/streaming.rs` (load radius). Flag `--graphics=` (`app/test_flags/graphics.rs`).
- **Saves:** default folder `~/.local/share/rotland-rust` (change with `--save-dir=`). One file per slot, `slotN.json` (3 slots), written through `save/src/slots.rs`. Older good copies are kept as `slotN.json.bak1`, `.bak2`, ... (`save/src/backup.rs`, count in `data/save_backup.json`), and loading falls back to the newest good copy. Old saves still load.
- **Crash reports:** after a panic, a crash folder is written into the save folder (`crash_report/src/folder.rs`, the panic hook is in `rotland`).
- **Models:** `assets/models.pack` is made from the `.glb` files by `cargo run --release -p baker`.

## 2. Crate dependency order

Lowest first. A crate may only use crates above it.

1. `crash_report`: crash folder writer and log ring (std and serde_json only).
2. `paths`: finds project folders.
3. `pack`: binary model format.
4. `baker`: turns `.glb` files into `assets/models.pack`.
5. `world`: pure procedural world (terrain, biomes, towns, roads, rivers, lakes, city, metro, POIs, weather).
6. `physics`: rapier3d physics and the character mover.
7. `save`: save file format, slots and backup copies.
8. `audio`: sound library and mixer (kira).
9. `engine`: wgpu renderer, winit app, egui.
10. `humanoid`: skeleton animation, poses, grips, weapon holds, riding and boat poses.
11. `game_core`: items, loot, skills, weapons, hints, difficulty.
12. `game_zombie`: zombies, flow fields, hordes, director, spawner, metro and stadium spawns, horse targeting.
13. `game_camp`: camp, guards, upgrades, guild, economy, bounties, building, farming, crafting, gunsmith, map, rescue.
14. `game_player`: player controller, survival, ladders, fishing, trees, vehicles, boats, riding, downed, gun feel.
15. `game_world`: melee, gun fire, projectiles, grenades, animals, dogs, crows, horses, horse herds, radio, safe house.
16. `game`: thin facade that re-exports the `game_*` crates and adds `camera_rig.rs`, `input.rs`, `keybinds/`.
17. `rotland_ui`: all egui screens (HUD, menus, camp, hub, map, metro map, gunsmith).
18. `rotland`: the game executable. It wires everything together.

## 3. Boats: motor boat, lake island, river boat (R49-R50)

| Where | Files |
|---|---|
| Motor boat rules (`game_player/src/boats/`) | `kind.rs`, `motor_config.rs`, `motor_state.rs`, `motor_motion.rs`, `motor_noise.rs`, `motor_damage.rs`, `motor_repair.rs`, `hull_lid.rs`, `camera.rs`, `seat.rs`, `weapon_rule.rs`, `save.rs` |
| River boat rules (`game_player/src/boats/`) | `river_config.rs`, `river_motion.rs` |
| Island (`world/src/lake/`) | `island.rs`, `island_place.rs`, `island_spots.rs`, `island_content.rs`, `island_loot.rs` |
| World glue (`rotland/src/boat_world/`) | `motor_spots.rs` (wreck and float spots), `motor_repair_ui.rs` (E/T/F keys), `motor_ride.rs` and `motor_rider.rs` (the seated driver), `motor_hud.rs`, `noise_push.rs`, `seated_water.rs`, `river_glue.rs` |
| Rider and trips (`rotland/src/`) | `boat_ride.rs` (rowing and the shared get-in and get-out), `boat_river.rs`, `boat_river_ride.rs`, `boat_trip/motor_trip.rs` (`--boat=motortrip`), `boat_save.rs` |
| Hull lid (`rotland/src/`) | `boat_lid.rs`, `boat_lid_pass.rs`, `boat_lid.wgsl` (depth-only lid over the open hull) |
| Dev panel and HUD | `rotland/src/dev_panel/boat_spots.rs` (F1 boat row), `rotland_ui/src/hud/boat_motor.rs` |
| Data | `data/motor_boat.json`, `data/island_content.json`, `data/river_boat.json`, `data/boat_hull.json`, and the `island` block in `data/lake.json` |
| Models | `tools/blender/boats/*.py`, `tools/blender/build_r50_models.py` |

## 3b. Job board (R60)

| Where | Files |
|---|---|
| Radio Distress rules (`game_camp/src/distress/`) | `config.rs` (`offerCount`, `maxAccepted`), `pick.rs` (offers at dawn), `state.rs` (`DistressState`: offers, accept, abandon, prune), `save.rs` (save key `distress`) |
| One HUD tracker (`game_camp/src/jobs/`) | `mod.rs`, `tracker.rs` (`JobRow`, `job_rows`, `cap_rows`), `config.rs` (`trackerMaxRows`) |
| Map pins for jobs (`game_camp/src/map/job_pins.rs`) | Explore, Clear (nearest known building, or a note) and Radio pins; no pin for Kill and Fetch |
| Job Board screen (`rotland_ui/src/camp_ui/jobs/`) | `mod.rs`, `tabs.rs` (Quick / Field / Radio), `radio_ui.rs` (Radio rows), `tests.rs` |
| Radio wiring (`rotland/src/`) | `distress_play.rs` (dawn sync, NPC routes), `app/frame_ui/job_view.rs` (tracker rows, pin sources, screen info) |
| Job test flags | `rotland/src/app/test_flags/job_flags.rs` (`--job-tab`), `job_apply.rs` (`--job-demo`) |
| Data | `data/jobs.json` |

## 3c. Storage, heavy carry, noise rings, night stalker (R61)

| Where | Files |
|---|---|
| Storage target (car, saddlebags, boat hold) | `game_player/src/storage.rs` (key, title), `rotland/src/trunk_play.rs` (`apply_storage_action`), `rotland/src/storage_play.rs` (E prompt, close rule, `--storage=`), `rotland/src/storage_hold.rs` (hold E timer) |
| Saddlebags and boat hold rules | `game_world/src/horses/bags.rs`, `game_player/src/boats/hold.rs`; saves: `rotland/src/horse_save.rs` (`bags`), `rotland/src/boat_save.rs` (`hold`) |
| Heavy items slow walking | `game_player/src/heavy_carry.rs`, `rotland/src/heavy_carry_play.rs`; `heavy` flag in `game_core/src/items/def.rs` |
| Minimap noise rings | `game_camp/src/map/noise_rings.rs` (pool), `rotland/src/app/minimap_noise.rs` (draw, `--noise-demo`) |
| Night stalker | `game_zombie/src/zombie/stalker.rs` (rules), `brain_stalker.rs` (brain glue), `rotland/src/zombies/stalker_eyes.rs` (eye glow), `stalker_spawn.rs` (night cap), `tools/blender/characters/stalker_details.py` |
| Test flags | `rotland/src/app/test_flags/storage_flags.rs` (`--storage=`, `--noise-demo`) |
| Checks | `rotland/src/r61_checks_tests.rs` (every R61 data file loads; old saves load) |
| Data | `data/carry.json`, `data/noise_rings.json`, `data/stalker.json`; `data/horse_care.json` (`saddlebag*`), `data/motor_boat.json` (`hold*`, `storageHoldSeconds`), `data/items.json` (`heavy`), `data/zombies.json` and `data/spawning.json` (`stalker`) |

## 4. Data files (`data/*.json`)

Game numbers live in `data/`, not in Rust code. Each Rust module reads its own file with `paths::repo_path`. To find which code reads a file, search for its name, for example `grep -rn "weapons.json" game_core rotland`.


### Horse (R51)

- `game_world/src/horses/` — pure horse rules: `config.rs` (`HorseConfig`, `data/horse.json`), `state.rs` (`HorseCoat`, `HorseMode`, `TamedHorse`), `taming.rs` (trust, feeding, `scare`, `tame_tick`, `try_feed`), `follow.rs` (`follow_step`), `save.rs` (`HORSE_SAVE_ID`, `to_save`, `from_save`).
- `game_world/src/horse_herds/` — wild herds: `mod.rs` (`WildHorse`, `HorseHerds`, `HerdStepConfig`), `herd.rs` (sync, throttle, `step_herds`), `ai.rs` (calm, graze, wander, rear, flee), `motion.rs` (movement, `turn_towards`), `separation.rs` (minimum spacing), `solids.rs`.
- `world/src/horse_spots.rs` + `world/src/horse_spots/` — herd placement, deterministic from the seed (`HerdPlaceConfig`, `herd_spots_near`, `plains_trip_sight_rate`), numbers in `data/horse_herds.json`.
- `rotland/src/horse_view.rs` (+ `horse_view/`) — the drawn horses: `sim.rs` (`HorseSim`, `DrawHorse`), `clips.rs` (clip choice, loop time), `blend.rs` (clip blending), `coats.rs` / `clips_pose.rs` (`--horse=coats` and `--horse=clips` lines), `hit.rs` (gun and melee targets), `blocked.rs` (where horses may not stand), `tamed.rs`, `care_tick.rs`, `config.rs`.
- `rotland/src/horse_tame_play.rs` (+ `horse_tame_play/`) — taming in the game: `prompt.rs` (prompts, trust bar), `follow.rs` (the tamed horse's movement, `free_spot`, `slide_xz`), `run.rs` (the scripted `--horse=tame` and `--horse=home` runs, `script_input`), `scare_run.rs` and `scare_drive.rs` (the scripted `--horse=scare` run and its pass rules).
- `rotland/src/horse_save.rs` — the horse save section (`extra["horses"]`, tamed wild ids).
- `rotland/src/app/frame_horses.rs` — per-frame step of the herds and the tamed horse; places test poses.
- `rotland/src/app/test_flags/horse.rs` (+ `horse_tests.rs`) — the `--horse=` spot finder and flag names.
- `assets/models/animals/horse_{bay,chestnut,black,dapple}.glb`, `tools/blender/animals/build_horse.py`, `horse_mesh.py`, `horse_rig.py`, `horse_gaits.py`, `horse_ik.py`, `horse_poses.py`, `horse_clip_keys.py` (model, rig, clips).

### Danger and saddle fight (R53)
- `game_world/src/horses/danger.rs` — horse health (`HorseHealth`), hits, badly hurt, flee timer, throw, death, body timer, feed and bandage heals; numbers in `data/horse_danger.json`.
- `game_zombie/src/horse_target.rs` — pure zombie targeting for the owned horse (aggro 15 m, hit reach 2 m, never inside camp); numbers in `data/horse_targeting.json`.
- `game_player/src/riding_weapon.rs` — which weapons the rider may use from the saddle (not two-handed; no bows or grenades); notice texts in `data/riding_weapons.json`.
- `rotland/src/horse_danger/` — `zombie_pass.rs` (zombies hit the horse outside camp), `react.rs` (flee, throw the rider, death), `notice.rs` (health notices and prompt text).
- `rotland/src/horse_ride/weapon.rs` — the saddle weapon rule and the upper-body action (aim only while aimed or just fired; swing only while swinging).
- `humanoid/src/ride_anim.rs` — the upper-body riding clips `ride_aim_pistol` and `ride_swing_1h`; `tools/blender/characters/poses_ride_weapon.py` builds them.

### Riding (R52)
- `rotland/src/horse_ride/` — riding in the game: `mod.rs` (`is_busy`, the ride phases), `mount.rs` (E to mount and dismount, the 1.0 s and 1.2 s clips), `controls.rs` (W, Shift, C gaits via `keys.movement.*`), `motion.rs` and `drive.rs` (the ridden horse's movement and solids), `rider.rs` (the rider's pose and seat), `camera.rs` (chase camera, `--horse-cam`), `frame.rs` (per-frame step), `picture.rs` (`--horse=ride|mount|gaits|solid` pictures), `run.rs`, `run_route.rs`, `run_stats.rs` (the scripted `--horse=ride` run and its `horse ride:` line), `route_plan.rs`, `solid_scene.rs`, `weapon.rs` (saddle weapon, see Danger), tests in `tests*.rs`.
- `rotland/src/horse_care_play.rs` (+ `horse_care_play/tests.rs`) — the care in the game: feeding, saddling, the whistle (H), naming, the `--horse=care` pictures.
- `rotland/src/app/render_frame/ride_pose.rs` — draws the saddle on the horse's `saddle` joint and places the rider.
- `rotland/src/horse_view/solid_tests.rs` (+ `horse_view/` solids via `blocked.rs`) — tests that horses stop at trees, rocks, fences and cars.
- `game_world/src/horses/ride.rs` (`Gait`, `RideState`, gait/stamina/slope/water rules), `ride_run.rs` (the ride run's stats), `care.rs` (`HorseCare`, `try_feed`, `try_saddle`, `whistle_ready`, `pick_name`, `buy_horse`); save fields `fed` and `saddled` are in `save.rs` (`HorseRecord`).
- `world/src/towns/horse_dealer.rs` — the horse dealer NPC's spot and stock in its town.

### Pens and squad orders (R59)
- `tools/blender/buildings/camp_stable.py`, `camp_kennel.py`, `camp_pen_common.py` — the stable (horse) and kennel (dog) pen models (`camp_stable.glb`, `camp_kennel.glb`).
- `world/src/camp_layout/pens.rs` — pen placement (`camp_pen_place`, `camp_pen_props`); offsets and half sizes in `data/camp_layout.json` (`stableOffset`, `kennelOffset`, `*Half`).
- `game_world/src/pens/` — pure pen rules: `PenBox` (inside test), `pen_heal`; the dog's kennel mode and horse stable heal use them.
- `game_camp/src/guild/companion/order_hold.rs` (Hold here, Stay back) and `order_keys.rs` (the one-key order cycle and the order message); numbers `orderRangeM`, `stayBackDistance`, `recruitReviveReachM` in `data/companions.json`.
- `data/dog.json` `zombieBiteDamage`, `penHealPerSecond`; `data/horse_danger.json` `stableHealPerSecond`.
- `rotland/src/app/frame_pens.rs` — per-frame pen step (animals go in at a camp night attack, heal, come out).
- `rotland/src/app/frame_squad_keys.rs` — the squad order key and its HUD message.
- `rotland/src/app/frame_recruit_revive.rs` — recruits revive a downed player; the player's hold-E revive of a downed recruit.
- `rotland/src/app/test_flags/pen_run.rs` — the scripted `--pen-run=horse|dog` check (`pen run:` line).

## 5. Command-line flags

The engine parses the common flags in `engine/src/cli.rs` (`--shot`, `--shot-frame`, `--frames`, `--seconds`, `--warmup`, `--stats`, `--size`, `--scale`, `--vsync`). The game's own flags are read in `rotland/src/main.rs`, `rotland/src/app/startup.rs`, `rotland/src/app/test_flags/` and the `metro_flags*.rs` files (for example `--scene`, `--seed`, `--hour`, `--save-dir`, `--load`, `--at`, `--biome`, `--weather`, `--graphics=`, `--spawn-zombie`, `--gunsmith`, `--give`, `--metro=`, `--travel=`). Always pass `--save-dir=<scratch folder>` in tests and screenshot runs.

Stats JSON keys (written with `--stats`) are built in `rotland/src/app/stats.rs`.

## 6. Where to add things

- **New gameplay rule or number:** pure logic in the matching `game_*` crate (for example `game_camp/src/gunsmith/`). Data in `data/*.json`. Unit tests next to the code or in `game/tests/all/` (one test program per crate; add `mod <name>;` to `game/tests/all/main.rs`).
- **New world feature** (terrain, towns, roads, rivers, metro): `world/src/<topic>/`, with golden tests in `world/tests/`.
- **Wiring into the game:** the matching `rotland/src/app/frame_*.rs` step, plus a small helper in `rotland/src/<topic>*.rs`.
- **New screen or menu:** `rotland_ui/src/<name>_ui/` (state, view, draw, action, tests).
- **Rendering:** `engine/src/render/` (shaders are `.wgsl` files in the same folder).
- **Models and animation:** scripts in `tools/blender/` (run with `blender -b --python`), then `cargo run --release -p baker` to rebuild `assets/models.pack`.

## 7. Generated map: crates and public types

Generated by `python3 -I tools/gen_codemap.py`. Edit `tools/codemap/header.md` for prose; do not edit the generated part by hand.
One line per folder: its `pub struct|enum|trait|type|fn` names at column 0 (files named `*_tests.rs`, `tests.rs` and `tests/` folders are left out).

### `engine` (35 files, 3 folders with public types)

- `engine/src/`: Rig, GameStats, DisplayRequest, DisplayChange, check_display_change, Game, run, Blit, +40 more
- `engine/src/render/`: BloomPass, Camera, view_matrix, ortho, Curve, filmic, mul3, inverse3, +49 more
- `engine/src/render/lit/`: Lighting, SpotLight, SpotLightUniform

### `rotland` (355 files, 27 folders with public types)

- `rotland/src/`: AttachmentView, BackpackKind, BackpackAttach, BackpackConfig, backpack_local_matrix, backpack_world_matrix, select_backpack, BackpackView, +283 more
- `rotland/src/app/`: PoseSpec, PoseLayer, AnimShotState, weapon_hand_change, apply_pose, apply_pending_pose, BenchStepResult, BenchOutput, +131 more
- `rotland/src/app/frame_ui/`: distress_info, distress_names, tab_for_flag, apply_job_tab_flag, job_pins, pins_from_parts
- `rotland/src/app/test_flags/`: apply_startup, find_biome_point, BoatFlag, BoatFlagPose, boat_flag_pose, BrokenLoopFlag, CampNightFlag, start_wall_frac, +48 more
- `rotland/src/boat_trip/`: motor_trip_target, motor_trip_input, trip_keys
- `rotland/src/boat_world/`: motor_hud_info, motor_key_names, motor_key_help, MotorKeys, MotorOutcome, prompt_text, pour_result, motor_interact, +18 more
- `rotland/src/bug_snapshot/`: TimedLines, recent_since, init, push, recent_now, SnapshotState, snapshot_folder_name, create_snapshot_folder, +5 more
- `rotland/src/build_mode/`: push_breach_planks, sync_colliders, door_leaf_hull_points, update_raycast, try_place, try_remove, try_toggle_door, render_placed_and_ghost, +4 more
- `rotland/src/bullet_holes/`: HoleFx, HoleRenderer, disc_vertices
- `rotland/src/dev_panel/`: DevAction, apply_dev_actions, maintain_god_mode, maintain_landing, BoatSpot, boat_spots, seat_in_river_boat, draw_row, +9 more
- `rotland/src/fire_play/`: FirePlay, camp_xz, fuel_at
- `rotland/src/footprints/`: FootprintFx
- `rotland/src/ground_detail/`: BuildingFootprint, footprints, inside_any, changed, near_any
- `rotland/src/ground_discs/`: GroundDisc, GroundDiscs, disc_vertices
- `rotland/src/gunsmith_play/`: DealerProp, dealer_props, dealer_figure_shapes, dealer_prop_place, Scenery, GunsmithWorld
- `rotland/src/horse_care_play/`: try_bandage, feed, bandage
- `rotland/src/horse_danger/`: NoticeText, notices, notice_for, take_notices, run, push_events, flee_target, flee_move, +7 more
- `rotland/src/horse_ride/`: chase_camera, picture_camera, chase_for, RideControls, read, place_setup, finish_picture_setup, keep_alive, +41 more
- `rotland/src/horse_tame_play/`: tamed_blocked, surface_ok, free_spot, purchase_spot, drawn_clip, horse_mover, slide_xz, step_tamed, +33 more
- `rotland/src/horse_view/`: Local, blend_seconds, ease, blend_into, Pose, drawn_local, ClipBlend, step_blend, +18 more
- `rotland/src/metro_render/`: Detail, tower_mesh, to_world, spot_seed, mix, cut_by_holes, curb_chunk_vertices, curb_chunk_mesh, +22 more
- `rotland/src/particle_fx/`: FireEmitters, ParticleFx
- `rotland/src/props/`: recycle_batches, PropLibrary, LodFades, lod_fade, PropModel, Placed
- `rotland/src/puddles/`: PuddleFx
- `rotland/src/scene/`: BenchConfig, load_config, BenchRow, row_from_stats, summary_json, run_cli, SceneFile, GoldenConfig, +21 more
- `rotland/src/shooting/`: aim_fov, ShootInput, ShootEvents, ShotImpact, Shooting, TargetWorld
- `rotland/src/zombies/`: ViewFlags, InfluenceDot, ZombieDot, TacticRouteKind, TacticRouteLine, ZombieViews, ZombieGore, GoreEvent, +21 more

### `rotland_ui` (108 files, 12 folders with public types)

- `rotland_ui/src/`: base_fov, apply_fov, display_request, GraphicsPreset, GraphicsPresetsData, Preset, cached, preset_values, +20 more
- `rotland_ui/src/camp_ui/`: CampAction, GuildCampAction, parse_hex_color, draw, draw_bank, draw_bounties, draw_bounty_tracker, draw_crafting, +10 more
- `rotland_ui/src/camp_ui/guild/`: GuildLayout, calc_guild_layout, draw_guild, role_badge, state_label, draw_recruits_column, draw_shop_column, format_task_goal, +2 more
- `rotland_ui/src/camp_ui/jobs/`: field_list_height, draw_jobs, accepted_header, full_text, can_accept, draw_radio, JobTab, DistressRow, +1 more
- `rotland_ui/src/camp_ui/upgrades/`: draw_upgrade_card, draw_header, doctor_label, mechanic_label, draw_footer, CostRowState, cash_cost_state, item_cost_state, +25 more
- `rotland_ui/src/gunsmith_ui/`: GunsmithSlot, GunsmithAction, draw_buy, draw_repair, draw_sell, draw_upgrade, GunsmithView, GunsmithBuyItem, +12 more
- `rotland_ui/src/hub_ui/`: DogCommand, HubAction, parse_hex_color, draw, draw_bag, draw_details_panel, HubJobAction, hub_tab_allows_action, +27 more
- `rotland_ui/src/hud/`: format_ammo_text, draw_ammo, MotorHudInfo, MotorKeyNames, MotorNoticeFlags, MotorNotice, fuel_label, hull_label, +67 more
- `rotland_ui/src/map_ui/`: MapAction, map_height_for_screen, draw_map, MapStreetsConfig, draw_city_and_road, draw_camp_icon, draw_camp_warning, draw_pen_label, +13 more
- `rotland_ui/src/menus/`: draw, ButtonTone, ui_scale, radius, margin, with_menu_style, panel_frame, paint_top_accent, +5 more
- `rotland_ui/src/menus/menus_draw/`: draw_settings, format_play_time, format_saved_at, draw_slot_picker, draw_delete_confirm
- `rotland_ui/src/metro_ui/`: MetroMapConfig, R45MapLabels, r45_label_for, R46aMapLabels, r46a_label_for, RooftopMapLabels, rooftop_label_for, draw_metro_map, +14 more

### `pack` (5 files, 1 folders with public types)

- `pack/src/`: Marker, ConvexCollider, Model, ModelPack, Skeleton, Joint, Clip, Channel, +3 more

### `baker` (8 files, 1 folders with public types)

- `baker/src/`: bake_glb, FrameBudget, Budgets, parse_budgets_json, calculate_folder_cap, ModelBudgetReport, check_model_budget, sample_palette_nearest, +7 more

### `world` (135 files, 12 folders with public types)

- `world/src/`: Color, SkyColors, sun_angle, sun_elevation, sun_direction, sun_energy, day_factor, sky_at, +65 more
- `world/src/biome/`: ambient_temperature, SectorConfig, TierConfig, WorldLayoutData, BiomeSample, WorldLayout, BiomeId, BiomeGround, +3 more
- `world/src/camp_layout/`: camp_gunsmith_prop, camp_gunsmith_prop_with_config, camp_upgrade_props, camp_upgrade_props_with_config, camp_upgrade_props_night, PenKind, PenPlace, camp_pen_place, +7 more
- `world/src/city/`: District, BuildingWeight, CityDistrictsData, CityConfigData, CityConfig, CityGroundData, CityPlane, CityGround, +7 more
- `world/src/horse_spots/`: HerdPlaceConfig, TripStats, plains_trip_sight_rate, plains_trip_stats
- `world/src/lake/`: ShoreNoiseConfig, VillageConfig, DocksConfig, IslandConfig, LakeConfigData, LakeConfig, Island, island_centre, +33 more
- `world/src/metro/`: ArmyLineSite, army_line_yaw, army_line_site, army_line_spawn_offsets, army_line_blocked_points, army_line_in_chunk, ArmyProp, ArmyCrate, +246 more
- `world/src/rivers/`: RiverWaterMesh, build_river_water_mesh_near, RiverSeedSpec, RiversData, River, RiverNetwork
- `world/src/roads/`: RoadKind, Road, RoadsData, RoadNetwork
- `world/src/towns/`: ClutterData, place, place_in_chunk, HorseDealerSpot, HorseDealerPlace, horse_dealer_spawn, InteriorsConfig, InteriorBuilding, +16 more
- `world/src/weather/`: WeatherWeight, WeatherKindDef, WeatherData, WeatherKind, WeatherState
- `world/src/weather/front/`: FrontWeight, FrontKind, FrontConfig, FrontSample, unit_hash, smooth01, envelope, sample, +1 more

### `physics` (5 files, 1 folders with public types)

- `physics/src/`: CharacterMover, RagdollSeg, RagdollGround, RagdollId, RagdollWorld, Hit, MoveResult, PhysicsWorld, +1 more

### `game` (6 files, 2 folders with public types)

- `game/src/`: pulled_spring_length, body_hidden, CameraRig, InputBindings, actions_from_input, keyboard_look_delta
- `game/src/keybinds/`: BindableAction, find_action, godot_code_to_key, key_to_godot_code, describe_godot_code, KeyBindings

### `game_core` (82 files, 18 folders with public types)

- `game_core/src/`: Actions, ArmorItemDef, ArmorConfig, armor_reduction, apply_armor_damage, DamageInfo, FpsHistory, parse_at_flag, +31 more
- `game_core/src/difficulty/`: DifficultyPresetData, DeathRuleData, DifficultyConfigData, DeathRule, DeathPenaltyResult, tally_inventory, RunDifficulty, DifficultySettings
- `game_core/src/fire/`: FuelKind, FuelDef, FuelTable, FireDamage, MolotovFire, FireDraw, FireConfig, CellState, +7 more
- `game_core/src/footprints/`: FootprintConfig, Surface, Footprint, StepTrail, step_due, FootprintPool
- `game_core/src/gore/`: GoreConfigError, LimbDef, GoreConfig, LimbCut, LostLimb, LossOutcome, LimbState, pick_limb, +8 more
- `game_core/src/hints/`: HintConfigData, HintConfig, HintContext, HintDef, HintSystem, split, parse_number, split_npc, +1 more
- `game_core/src/items/`: DataError, load_world_generator, ItemCategory, ItemEffects, ItemDef, HotbarAction, Hotbar, Inventory, +12 more
- `game_core/src/loot/`: LootRoller, crate_seed, scale_rolls, roll, roll_cash, LootState, BiomeKey, LootLoadError, +6 more
- `game_core/src/marks/`: ImpactMarksConfig, BulletHole, BulletHoles, Ring
- `game_core/src/nav/`: NavTileCoord, NavConfig, world_to_tile, tile_bounds, tile_center, RotlandCoords, NavAgentOutput, NavPathFollower, +7 more
- `game_core/src/particles/`: PresetDef, Budgets, ParticleConfig, hash01, RateEmitter, spawn_burst, spawn_steady, Particle, +3 more
- `game_core/src/profile_stats/`: ProfileStats
- `game_core/src/ragdoll/`: joint_anchors, joint_offsets, joint_globals, RagdollConfigError, SegmentDef, RagdollConfig, SegmentPlan, plan_segments, +5 more
- `game_core/src/skills/`: SkillDef, SkillRegistry, combat_xp_for_kill, AgilityTracker, SkillProgress, SkillSystem
- `game_core/src/springs/`: SpringConfigError, SpringConfig, substeps, Spring1, Spring3, shove_kick, step_shove
- `game_core/src/weapons/`: AttachSlot, AttachEffects, AttachmentDef, AttachmentLoadError, AttachmentRegistry, can_fit, kick_mult, effective_stats, +18 more
- `game_core/src/wetness/`: PuddleConfig, WetnessConfig, rain_strength, Wetness, Puddle, fill, puddle_spots
- `game_core/src/wind_carry/`: WindCarryConfig

### `game_zombie` (71 files, 10 folders with public types)

- `game_zombie/src/`: count_chasing_near, CrowdConfig, Neighbour, spread_velocity, hold_pull, FlowField, cell_centre, ScanGrid, +46 more
- `game_zombie/src/director/`: DirectorStateConfig, DirectorRulesConfig, SpecialZombieConfig, HordeConfigData, DirectorConfig, PressureConfig, PressureMemory, blend, +8 more
- `game_zombie/src/far_lod/`: FarZombieConfig, FarStepDecision, FarMoveOutput, update_far_flag, throttle_stride, should_step_tick, advance_schedule, walk_direction_kinematic, +1 more
- `game_zombie/src/horde/`: flat_unit, steer_leader, steer_follower, Horde, HordeSaveState, HordeSet
- `game_zombie/src/horde_tactics/`: RunnerTacticsConfig, BruteTacticsConfig, CrawlerTacticsConfig, DefenceWeightsConfig, PileTacticsConfig, LearningTacticsConfig, HordeTacticsConfig, PileMember, +23 more
- `game_zombie/src/influence/`: GridNumbers, ScentNumbers, NoiseNumbers, KillZoneNumbers, CampSectorNumbers, HuntNumbers, InfluenceConfig, Grid, +3 more
- `game_zombie/src/poi_zombies/`: PoiZombies, to_save_visited_pois, from_save_visited_pois, PoiZombieSite, PoiSpawn
- `game_zombie/src/wandering_herds/`: TypeWeight, MegaHerdConfig, MegaHerdSpawn, MegaHerdOrders, MegaHerdWarning, MegaHerdManager, RouteGraph, MegaHerd, +4 more
- `game_zombie/src/zombie/`: ZombieAnimConfig, AnimFade, clip_key, locomotion_rate, death_clip, AttackHit, ZombieAttack, BrainInput, +53 more
- `game_zombie/src/zombie_voices/`: ActiveVoice, ZombieVoices, VoiceState, VoiceZombie, VoiceEvent

### `game_camp` (133 files, 18 folders with public types)

- `game_camp/src/`: RescueConfig, RescueLoadError, RescueBlocker, RescueState, RescueSave, FloorRescueSeed, is_climb_floor_poi, floor_rescue_spots, +17 more
- `game_camp/src/bounties/`: BountyBoard, BountyTemplateData, BountyConfigData, BountyLoadError, BountyConfig, BountyReward, BountyAcceptError, BountyClaimError, +9 more
- `game_camp/src/building/`: SnapTarget, BuildPartDef, BuildConfig, Invalid, PlacementError, Placement, rot_to_yaw, neighbor_cell, +11 more
- `game_camp/src/building/breach/`: max_hp, BreachError, BoardOutcome, RepairOutcome, board_up, remove_board, repair_with_wood, BoardVisual, +9 more
- `game_camp/src/camp/`: CampChatBubble, CampChat, CampLifeData, CampLifeConfig, CampLifeDirector, SettlementGuard, tower_indices_for_level, tower_guard_positions, +13 more
- `game_camp/src/camp_guards/`: CampGuardConfig, GuardState, CampGuards, GuardPost, GuardTarget, GuardShot, GuardFrame, GuardRifle
- `game_camp/src/camp_nights/`: CampNightsTestMode, CampNightsConfig, SiegeSide, SiegeLearningConfig, SiegeMemory, event_message, event_is_danger, is_night_hour, +21 more
- `game_camp/src/camp_upgrades/`: WallLevelDef, GuardLevelDef, WorkshopLevelDef, TraderLevelDef, GunsmithLevelDef, CampUpgradesConfig, CommonLevelDef, can_start, +14 more
- `game_camp/src/campfire/`: CampfireInteractResult, Campfire, near_campfire, find_lit_near, settlement_campfire_from_markers, CampfireManager, PlaceCampfireError, is_flat, +6 more
- `game_camp/src/crafting/`: RecipeItem, RecipeXp, RecipeDef, RecipeLoadError, RecipeRegistry, CraftProgress, CraftFinishResult, CancelReason, +3 more
- `game_camp/src/distress/`: DistressConfig, TrackerConfig, JobsLoadError, pick_offers, DistressCall, DistressAcceptError, DistressState
- `game_camp/src/economy/`: Bank, StockEntry, EconomyLoadError, EconomyConfigData, EconomyConfig, RooftopTraderConfig, BuyBlocker, WeaponUnloader, +8 more
- `game_camp/src/farming/`: FarmXpData, FarmConfigData, FarmLoadError, FarmConfig, CropStage, CropDef, PlotAction, TillError, +8 more
- `game_camp/src/guild/`: GuildAcceptError, GuildClaimError, GuildBoard, GuildRankDef, ItemRewardDef, TaskTemplateDef, RecruitDef, ShopItemDef, +31 more
- `game_camp/src/guild/companion/`: UtilityWeights, RoleMultipliers, CompanionAiConfig, CompanionBtAction, CompanionBtBlackboard, build_companion_bt, step_companion_bt, CompanionConfig, +27 more
- `game_camp/src/gunsmith/`: GunsmithError, BuyResult, SellResult, check_shop_offer, buy_check, buy, sell_value, sell, +23 more
- `game_camp/src/jobs/`: TrackerConfig, JobSource, JobRow, job_rows, cap_rows
- `game_camp/src/map/`: PoiSiteInfo, is_segment_explored, is_segment_any_explored, explored_segment_spans, is_road_discovered, city_center, is_city_center_revealed, is_district_revealed, +53 more

### `game_player` (75 files, 7 folders with public types)

- `game_player/src/`: DeathCause, DeathClipSpec, ZombieDeathClips, DeathAnimConfig, DeathChoice, DownedConfig, ReviveBy, DownedPhase, +58 more
- `game_player/src/boats/`: chase_camera, ZombieWade, BoatConfig, HoldConfig, can_open_hold, empty_hold_config, HullShape, BoatKind, +36 more
- `game_player/src/fishing/`: FishingConfig, can_fish_at, FishingInput, FishingEvent, FishingSession, FishingPhase, FishingMachine
- `game_player/src/ladders/`: ladders_from_markers, ClimbInput, ClimbPhase, LadderClimb, LadderEnd, nearest_ladder_end, ladder_prompt, LadderRail, +1 more
- `game_player/src/survival/`: AntibioticsConfig, AdrenalineConfig, SurgeryKitConfig, NightVisionConfig, BoostsConfig, Boosts, adrenaline_revive, NeedDef, +15 more
- `game_player/src/trees/`: FallingTree, TreeStrikeResult, TreeFelling, to_save_fallen_trees, from_save_fallen_trees, TreeHit, TreeCandidate, is_tree_kind, +3 more
- `game_player/src/vehicles/`: CarBody, CarCameraMode, CarCameraOutput, CarCamera, CarDrawState, CarStepEvents, Car, car_tag, +38 more

### `game_world` (67 files, 8 folders with public types)

- `game_world/src/`: GrenadeConfig, ActiveGrenade, GrenadeHit, step_grenade, compute_arc_points, compute_explosion_damage, compute_explosion_hits, GunRng, +28 more
- `game_world/src/animals/`: AnimalAIOutput, AnimalAI, AnimalButcher, AnimalAttackHit, AnimalCombat, AnimalSpeciesData, AnimalSpawnData, AnimalBehaviourData, +19 more
- `game_world/src/crows/`: Circlers, CrowModel, CrowPose, FlockState, CrowFlock, CrowsConfig, flap_frame
- `game_world/src/dogs/`: DogBreeder, DogBite, DogCombat, DogConfigData, Dog, DogFood, DogGrowth, Dogs, +9 more
- `game_world/src/horse_herds/`: WildHorseState, HorseHerds, WildHorse, HerdStepConfig, turn_towards, SolidsConfig
- `game_world/src/horses/`: SaddlebagConfig, can_open, bags_to_save, bags_from_save, FoodEffect, CareConfig, HorseCare, tick_fed, +39 more
- `game_world/src/pens/`: pen_heal, PenBox
- `game_world/src/projectiles/`: ProjectileSim, bow_shot, spear_throw, raycast_projectile, ProjectileKind, Hit, ProjectileEvent, Projectile

### `humanoid` (33 files, 1 folders with public types)

- `humanoid/src/`: ActionState, ActionCue, CueSpec, ActionCues, ActionAnimConfig, ActionAnimCommand, ActionAnimState, PitchBones, +101 more

### `paths` (1 files, 1 folders with public types)

- `paths/src/`: RepoNotFoundError, find_repo_root_from, try_repo_root, repo_root, repo_path, try_repo_path

### `save` (17 files, 2 folders with public types)

- `save/src/`: BackupConfig, backup_path, rotate, rotate_if_good, newest_good, remove_all, LoadedSave, SaveError, +15 more
- `save/src/systems/`: BasePartSaveData, BaseSaveData, DeathRule, DifficultySaveData, SavedSlot, InventorySaveData, Vec3Data, PlayerSaveData, +12 more

### `audio` (3 files, 1 folders with public types)

- `audio/src/`: Audio, SoundDef, EventDef, SoundData, distance_db, pan, linear_to_db

### `crash_report` (5 files, 1 folders with public types)

- `crash_report/src/`: CrashConfig, CrashInfo, crash_folder_name, write_crash_folder, panic_message, SharedLogRing

## 8. Data files (`data/`)

action_anim, aim, airborne, animals, animation, armor, attachments, backpack, biomes, boat_hull, boats, boosts, bounties, breaching, budgets, bug_snapshot, build_parts, camp_layout, camp_life,
camp_nights, camp_upgrades, car_anim, carry, city, city_ground, climb_floors, companion_ai, companion_lines, companions, crash, crows, death_anim, difficulty, director, dog, downed, economy, effects,
far_zombies, farming, fire, fishing, foot_ik, footprints, fp_motion, free_fly, golden_check, gore, graphics_presets, grips, ground_detail, guild, gun_feel, gunsmith, hints, hit_feel, hit_react,
horde_tactics, horse, horse_care, horse_danger, horse_herds, horse_ride, horse_solids, horse_targeting, hud, impact_marks, incline, influence, island_content, items, jobs, ladder_anim, lake, lamps,
loot_tables, map, mega_herds, melee_guard, melee_moves, metro, minimap, motion, motor_boat, navigation, noise_rings, park, particles, poi, poi_loot, poi_pad, post_look, posture, radio, ragdoll,
recipes, rescue, riding_weapons, river_boat, rivers, roads, rooftop_trader, safe_house, save_backup, scatter, scatter_clutter, scene_bench, settlements, siege, skills, sky, sounds, spawning,
special_zombies, springs, stadium, stadium_horde, stalker, stances, stars, start_inventory, subway, subway_dark, survival, swim_anim, swimming, team_anim, temperature, towns, upscale, vault, vehicles,
weapon_mounts, weapon_wear, weapons, weather, weather_fronts, wetness, wind, wind_carry, world_layout, wound_anim, zombie_anim, zombies, places/, scenes/
