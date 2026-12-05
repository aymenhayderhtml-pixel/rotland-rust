# Code map

Where things live in the Rust workspace (`/home/aymen/Documents/rotland-rust`). Read this once, then open only the files your task needs. Folder names below were checked against the real layout on 2026-12-03 (after R54).

## 1. Boot and runtime

- **Entry point:** `rotland/src/main.rs` (`fn main`, `impl Game for R0`). `R0` is handed to `engine::run`.
- **Engine loop** (`engine/src/app.rs`): flags, window, GPU (`gpu.rs`), then per frame `Game::update`, `Game::render`, `Game::ui`. Screenshots and `--stats` JSON.
- **Frame steps** (`rotland/src/app/`): `frame_input.rs` (keys), `frame_sim.rs`, `frame_sim_player.rs`, `frame_sim_zombies.rs`, `frame_sim_actors.rs` (simulation), `frame_actors*.rs`, `frame_team*.rs`, `frame_siege.rs`, `frame_guild.rs`, `frame_cars.rs`, `frame_camp.rs`, `frame_water.rs`, `frame_warmth.rs`, `frame_boats.rs`, `frame_horses.rs`, `frame_audio.rs`. Folders: `frame_world/` (prompts, gun, focus, car and corpse interaction), `frame_ui/` (`hud/`, `camp/`, `hub/`). `render_frame.rs` + `render_frame/` (`prep`, `beds`, `campfire`, `cars`, `emissive`, `post`, `stream`, `boats`, `boat_pose`, `graphics`, `ride_pose`).
- **Startup and saves:** `startup.rs` (flags to start state), `start_world.rs` (new game), `save_load.rs` (save and load), `state.rs` (state groups), `stats.rs` (stats JSON), `spikes.rs`, `bench.rs`, `anim_shot.rs`.
- **Test flags:** `metro_flags*.rs` (one file per round's `--metro=` poses) and `test_flags/` (parse, pose, gear, tp, tunnel, subway, safehouse, recruits, `hit_feel.rs` for `--hit-feel=fight|gun|horde20`, `broken_loops.rs` for `--broken-loops=bounty|water|cars|ammo|pins`).
- **Runtime paths:** always find files with `paths::repo_path("data/...")` (`paths/src/lib.rs`). Never use `env!("CARGO_MANIFEST_DIR")`.
- **Graphics presets:** Low / Medium / High in `rotland_ui/src/graphics_presets.rs` (numbers in `data/graphics_presets.json`). Applied in `rotland/src/app/render_frame/graphics.rs` and `rotland/src/streaming.rs` (load radius). Flag `--graphics=` (`app/test_flags/graphics.rs`).
- **Saves:** default folder `~/.local/share/rotland-rust` (change with `--save-dir=`). Save format in `save/src/`.
- **Models:** `assets/models.pack` is made from the `.glb` files by `cargo run --release -p baker`.

## 2. Crate dependency order

Lowest first. A crate may only use crates above it.

1. `paths`: finds project folders.
2. `pack`: binary model format.
3. `baker`: turns `.glb` files into `assets/models.pack`.
4. `world`: pure procedural world (terrain, biomes, towns, roads, rivers, lakes, city, metro, POIs, weather).
5. `physics`: rapier3d physics and the character mover.
6. `save`: save file format and slots.
7. `audio`: sound library and mixer (kira).
8. `engine`: wgpu renderer, winit app, egui.
9. `humanoid`: skeleton animation, poses, grips, weapon holds, riding and boat poses.
10. `game_core`: items, loot, skills, weapons, hints, difficulty.
11. `game_zombie`: zombies, flow fields, hordes, director, spawner, metro and stadium spawns, horse targeting.
12. `game_camp`: camp, guards, upgrades, guild, economy, bounties, building, farming, crafting, gunsmith, map, rescue.
13. `game_player`: player controller, survival, ladders, fishing, trees, vehicles, boats, riding, downed, gun feel.
14. `game_world`: melee, gun fire, projectiles, grenades, animals, dogs, crows, horses, horse herds, radio, safe house.
15. `game`: thin facade that re-exports the `game_*` crates and adds `camera_rig.rs`, `input.rs`, `keybinds/`.
16. `rotland_ui`: all egui screens (HUD, menus, camp, hub, map, metro map, gunsmith).
17. `rotland`: the game executable. It wires everything together.

## 3. Folder map

### Engine, data and world crates

| Folder | What is inside |
|---|---|
| `engine/src/` | `app.rs` (loop), `gpu.rs`, `cli.rs` (flags), `input.rs`, `stats.rs`, `timing.rs`, `anim.rs`, `ui.rs`, `capture.rs`, `target.rs` |
| `engine/src/render/` | `lit.rs` + `lit.wgsl`, `shadow.rs`, `pipelines.rs`, `skinned.rs`, `sky.rs` + `sky.wgsl`, `water.rs`, `weather.rs`, `camera.rs`, `frustum.rs`, `mesh.rs` |
| `world/src/` | `generator*.rs` (`generator_world`, `generator_contents`, `generator_metro`), `biome/`, `city/`, `lake/`, `rivers/`, `roads/`, `towns/`, `camp_layout/` (`buildings.rs` = camp parts per level: towers, floodlight masts, trader stalls, gunsmith press/rack/canopy; tower and floodlight heights and offsets from `data/camp_layout.json`), `weather/`, `metro/` (subway, tunnel, towers, climb, rooftops, park, stadium, safehouse, traces, life, jam, highway, overgrowth, herds, places, loot, damage; each has `_tests.rs`), `scatter.rs`, `poi.rs`, `poi_pad.rs` (cabin ground pads), `poi_loot.rs` (cabin crates), `settlement.rs`, `daynight.rs`, `terrain_shape.rs`, `terrain_paint.rs`, `ground_paint.rs`, `ground_detail.rs`, `loot.rs` |
| `physics/src/` | `world.rs` (colliders, broad phase), `mover.rs` (character mover), `types.rs` |
| `humanoid/src/` | `animator.rs` (+ `animator/`: `actions`, `advance`, `apply`, `inputs`, `update`), `layers.rs`, `full_body.rs`, `stance.rs`, `aim.rs`, `swing.rs`, `foot_ik.rs`, `grip.rs`, `swim.rs`, `ladder_anim.rs`, `car_anim.rs`, `wound_anim.rs`, `posture.rs`, `incline.rs`, `motion.rs`, `action_anim.rs`, `airborne.rs`, `ride_anim.rs`, `boat_anim.rs` (each has a `_tests.rs` sibling where tested) |
| `audio/src/` | `library.rs` (sound catalog from `data/sounds.json`), `mix.rs` |
| `save/src/` | `file.rs`, `slots.rs`, `systems/*.rs` (one file per saved topic: base, inventory, player, settlements, weapons, world, worldstate, and more) |
| `pack/src/`, `baker/src/` | model pack format; baker steps (`bake.rs`, `mesh.rs`, `skeleton.rs`, `budget.rs`, `color.rs`) |

### Game logic crates (pure, no GPU)

| Folder | What is inside |
|---|---|
| `game_core/src/` | `items/` (registry, inventory, hotbar, stack, start), `loot/`, `skills/`, `weapons/` (data, attachments, wear), `hints/`, `difficulty/`, `profile_stats/`, `health.rs`, `damage.rs`, `armor.rs`, `hud_math.rs`, `dev_panel.rs` |
| `game_zombie/src/` | `zombie/` (brain, attack, senses, corpses, hideouts, specials: brute, crawler, screamer, biome), `horde/`, `director/`, `flowfield*.rs`, `spawner*.rs`, `poi_zombies/`, `zombie_voices/`, `street_herds.rs`, `metro_spawn.rs`, `stadium_horde.rs`, `chasing.rs`, `horse_target.rs` |
| `game_camp/src/` | `camp/` (resident, planner, chat, director, guard, watcher, `guard_posts.rs` = tower guard spots by guards level), `camp_guards/`, `camp_nights/` (rhythm, wall damage, breach, warning, repair maths), `camp_upgrades/`, `guild/` (board, companion/ + `guard_post.rs` for gate defense, shop, recruits, tasks), `economy/`, `bounties/` (`turn_in.rs` = turn-in takes items from the bag), `building/` (base build, siege), `farming/`, `crafting/`, `campfire/`, `gunsmith/`, `map/` (explore, tiles, minimap, markers; `parkedCars` save key in `state.rs` for the car pins), `rescue.rs`, `rescue_floor.rs`, `rescue_place.rs`, `team_anim.rs` |
| `game_player/src/` | `player.rs`, `survival/` (need, temperature, well_fed, boosts), `ladders/`, `vehicles/` (car, fuel, body, zombie damage, `poi_cars.rs` = parked cars at gas stations and houses), `trees/`, `fishing/`, `swimming.rs`, `boats/` (see Boats), `riding*.rs` (see Riding), `downed.rs`, `vault.rs`, `gun_feel.rs`, `melee_combo.rs`, `death_anim.rs`, `fp_motion.rs`, `hit_react.rs`, `hit_feel.rs`, `night_vision.rs` |
| `game_world/src/` | `melee.rs`, `guns_fire.rs`, `grenade.rs`, `projectiles/`, `animals/` (AI, herds, hunting, spawner), `dogs/` (companion, strays, breeder, growth), `crows/`, `horses/` and `horse_herds/` (see Horse), `radio.rs`, `safe_house.rs`, `melee_guard.rs` |
| `game/src/` | `camera_rig.rs`, `input.rs`, `keybinds/` (only glue; logic lives in the `game_*` crates) |
| `game/tests/all/` | one test program: `main.rs` lists the `mod` files (one per topic) |

### Game app crates

| Folder | What is inside |
|---|---|
| `rotland/src/` | `main.rs` (entry and `R0`), `app/` (section 1; `frame_camp_guards.rs` = tower guards follow the guards level, `frame_camp_nights.rs` = camp-night loop, `frame_world/wall_repair_prompt.rs` = E wall repair prompt, `test_flags/camp_pose.rs` = `--camp-pose`, `test_flags/camp_night.rs` = `--camp-night`/`--wall-hp`), `zombies/` (`mod.rs`, `spawning.rs`, `specials.rs`, `combat_glue.rs`, `rendering.rs`, `types.rs`), `play/` (access, equipped, hotbar, hud, interact, needs, shoot, spawn), `play.rs`, `play_metro.rs`, `camp/` (actions, `nights.rs`, persist, upgrades), `water_fill.rs` (E fills dirty water), `shooting/` (aim, events, targets, update, `tests_magazine.rs` = magazine save/restore tests), `build_mode/`, `dev_panel/` (`metro_spots.rs`), `props/`, `metro_render/`, `streaming.rs` and `streaming_metro.rs` (chunk loading), `metro_*.rs` (life, haze, subway, radio, play), `map_reveal.rs`, `light.rs`, `light_underground.rs`, `*_view.rs` / `*_play.rs` (one feature each, e.g. `camp_night_view.rs`, `gunsmith_play.rs`, `guild_play.rs`, `rescue_play.rs`, `safe_house_play.rs`, `stadium_horde_play.rs`, `backpack_view.rs`, `gun_feel_view.rs`), `blood_marks.rs` |
| `rotland_ui/src/` | `hud/` (one file per widget), `camp_ui/`, `hub_ui/` (bag, skills, bounties, profile, dog), `map_ui/`, `metro_ui/` (metro map, minimap, tunnels), `gunsmith_ui/`, `menus/` (`menus_draw/`, `theme.rs`), `settings.rs`, `graphics_presets.rs`, `keys_ui.rs`, `icons.rs`, `display.rs` |

Each `*_ui/` folder usually has `state.rs`, `view.rs`, `draw*.rs`, `action.rs`, and a `tests.rs`. Pure layout and state logic is tested there.

### Boats: motor boat, lake island, river boat (R49-R50)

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

Files present now: `action_anim`, `aim`, `airborne`, `animals`, `animation`, `armor`, `attachments`, `backpack`, `biomes`, `boat_hull`, `boats`, `boosts`, `bounties`, `budgets`, `build_parts`, `camp_layout`, `camp_life`, `camp_nights`, `camp_upgrades`, `car_anim`, `city`, `city_ground`, `climb_floors`, `companions`, `crows`, `death_anim`, `difficulty`, `director`, `dog`, `downed`, `economy`, `effects`, `farming`, `fishing`, `foot_ik`, `fp_motion`, `graphics_presets`, `grips`, `ground_detail`, `guild`, `gun_feel`, `gunsmith`, `hints`, `hit_feel`, `hit_react`, `horse`, `horse_care`, `horse_danger`, `horse_herds`, `horse_ride`, `horse_solids`, `horse_targeting`, `hud`, `incline`, `island_content`, `items`, `ladder_anim`, `lake`, `loot_tables`, `map`, `melee_guard`, `melee_moves`, `metro`, `minimap`, `motion`, `motor_boat`, `park`, `poi`, `poi_loot`, `poi_pad`, `posture`, `radio`, `recipes`, `rescue`, `riding_weapons`, `river_boat`, `rivers`, `roads`, `rooftop_trader`, `safe_house`, `scatter`, `settlements`, `siege`, `skills`, `sky`, `sounds`, `spawning`, `special_zombies`, `stadium`, `stadium_horde`, `stances`, `start_inventory`, `subway`, `subway_dark`, `survival`, `swim_anim`, `swimming`, `team_anim`, `temperature`, `towns`, `vault`, `vehicles`, `weapon_mounts`, `weapon_wear`, `weapons`, `weather`, `world_layout`, `wound_anim`, `zombie_anim`, `zombies`. Folder: `places/`. (All are `.json`.)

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
