# R61 common: storage, heavy loot, noise

Rules: `AGENTS.md`, `tasks/LEAD.md`. Plan: `docs/PLAN_1.3.md` (R61 row, Known traps 5-7). Audit: `docs/AUDIT_R59_R63.md` (R61 section). Decisions: the R61 row in `docs/DECISIONS.md`.
Round: `tasks/R61-round.md`. Worker rules as `tasks/R60-common.md` (gate, own worktree, `--save-dir=/tmp/<task>-saves`, no sounds, commit only your `Files:`).

## Owner scope (2026-12-05 choices + lead defaults)
- **Saddlebags** on the tamed horse (needs the saddle on it) and a **boat hold** (motor boat only, lead default: rowing boats have no hold). Both open the existing **trunk screen** (`HubScreen::Trunk`). No rank lock.
- **Heavy salvage**: items with `"heavy": true` in `data/items.json` (lead default: `car_parts`, `fuel_can`). Carrying at least one slows WALKING by `heavySpeedMul` (data/carry.json). Never zero. Applied after the water and crawl multipliers. Not applied while riding a horse, a boat or in a car.
- **Minimap noise rings**: guns, car (engine and horn), screamer scream. Pooled, capped and timed in `data/noise_rings.json`.
- **Night stalker** (`stalker`): rare, night only, quiet, creeps up behind the player (moves while not looked at, freezes while looked at), rushes when close. Glowing eyes give it away (vertex alpha 0 on the eye geometry, the same self-lit trick as `rotland/src/floodlight_glow.rs`). Own model (Blender), data row, night-only spawn rule.
- Old saves must load. Horse save is hand-written JSON. Every new save key is optional.

## Verified facts (scout pass on main at f231cf1c, 2026-12-05; grep again, line numbers drift)
Trunk and storage
- `game_player/src/vehicles/car.rs:57` `pub trunk: Inventory`; built at `:85` from `cfg.trunk_slots`, `cfg.trunk_max_weight`. Car save writes `"trunk"` (`car.rs` `to_record`, ~`:278`); read in `apply_record` (~`:316`, `load_save`).
- `data/vehicles.json`: `trunkSlots` 20, `trunkMaxWeight` 150.
- `game_core/src/items/inventory.rs:12` `Inventory` (slots, `max_weight` `:14`); `:55-56` `slots()`, `slots_mut()`; `:59` `max_weight()`; `:65` `total_weight()`; `:82` `count(id)`; `:130` weight cap is a hard check (no slowdown); `:336` `save()`; `:341` `load_save()`.
- Trunk screen: `rotland_ui/src/hub_ui/draw_trunk.rs:16` `draw_trunk` (192 lines). `rotland_ui/src/hub_ui/screen.rs:68-69` `HubScreen::Trunk`. `rotland_ui/src/hub_ui/action.rs:43` `HubAction::TrunkMove { from_trunk, slot, count }`.
- `rotland_ui/src/hub_ui/view.rs:69-70` `trunk_inventory: Option<&Inventory>`, `trunk_max_weight: f32`; `:108-109` defaults (40.0). `HubView` literal `rotland/src/app/frame_ui/hub.rs:65` ends with `..Default::default()` (`:128`), so a new view field with a default is safe.
- `rotland/src/app/frame_ui/hub.rs:53-55` `trunk_car` from `actors.open_trunk`; `:124-125` view fields; `:135` Close clears `open_trunk`; `:137-` `TrunkMove` applies to the car.
- `rotland/src/trunk_play.rs:27` `open_trunk_prompt()`; `:38` `trunk_in_front`; `:94` `apply_trunk_action(action, car: &mut Car, bag: &mut Inventory, items: &ItemRegistry) -> Option<String>` (takes `car.trunk`). Used at `:191`, `:200`, `:227` (tests) and by `hub.rs`.
- Open state: `rotland/src/app/state.rs:186` `pub open_trunk: Option<String>` (a CAR id today). Set at `rotland/src/app/frame_world/car_interact.rs:37-41` (E within 2.5 m). Close rule `rotland/src/app/frame_camp.rs:229-237` (car gone, driven, or > 3.5 m away, or hub not on Trunk). `frame_input.rs:257-258` also clears it. `frame_cars.rs:34,60` tailgate uses `open_trunk == car id`.
- Horse: `game_world/src/horses/care.rs:130-135` `HorseCare { fed, saddled, name }` (serde default); `:15` `SADDLE_ITEM = "saddle"`; `:183` `try_saddle`; `:30` `CareConfig`, `:88` `from_json`, `:103` `validate`. `data/horse_care.json` keys: `saddlePrice` 40, `saddleSeconds` 1.0, `feedRestore`, ...
- Horse save: `game_world/src/horses/save.rs:12` `HORSE_SAVE_ID = "horses"`; `:92-94` `HorseSaveData` (`#[serde(default)]`: horses, tamed_wild_ids); `:103` `to_save`, `to_save_with_health`. Rotland side: `rotland/src/horse_save.rs` `to_extra` (`:14`), `restore` (`:23`, clears all horse state first).
- Horse state: `game_world/src/horses/state.rs:95` `TamedHorse { id, wild_uid, coat, name, mode, position, yaw, clip, speed }`. Ride needs a saddle: `game_world/src/horses/ride.rs:261-268`. E prompt: `rotland/src/app/frame_world/horse_interact.rs:21` `horse_block`, `:37` `TAMED_REACH_M` (`:18`, 2.5 m). Mount rule text: `data/horse_ride.json` `mount` (E within 2.5 m of a saddled horse at most 1.6 m/s).
- Boat: `game_player/src/boats/motion.rs:10` `Boat { id, pos, yaw, speed }` (no inventory). `rotland/src/boat_world.rs:32` `pub boats: Vec<Boat>`, `:37` `pub motor: MotorState`. `game_player/src/boats/kind.rs:8` `MOTOR_BOAT_ID = "motor"`, `:10` `RIVER_BOAT_ID = "river"`, `:15-19` `BoatKind { Rowing, Motor }`, `:23` `BoatKind::of(id)`.
- Boat save: `rotland/src/boat_save.rs:9` `KEY = "boats"`; `:12` `to_extra` = `game::boats::to_json_with_motor(&world.boats, &world.motor)` (`game_player/src/boats/save.rs:142`).
- Motor boat tuning: `data/motor_boat.json` (`noiseRadiusIdleM` 30, `noiseRadiusFullM` 90), `game_player/src/boats/motor_config.rs:43-44`.
- The boat E prompt was NOT located in this scout pass: the boat wiring helper must grep it (`boat_ride.rs`, `boat_world`).

Speed
- `game_player/src/player.rs:115` `pub speed_multiplier: f32`; `:161-162` `apply_water_movement` SETS it every frame; `:238` `update` uses `base_speed * speed_multiplier`.
- `rotland/src/app/frame_actors_move.rs:227-240`: the on-foot `else` branch saves `speed_multiplier`, multiplies by `crawl_speed_mul()` when downed, calls `p.update`, then restores. A heavy multiplier goes in this branch, next to the crawl one.
- Item weight: `data/items.json` `car_parts` 2.0 (material), `fuel_can` 10 (fuel), `saddle` 3.0 (tool). No item has a `heavy` flag. Item def: `game_core/src/items/def.rs:88` `ItemDef` (`#[serde(default, rename_all = "camelCase")]`, line 87).

Noise
- `game_zombie/src/zombie/senses.rs:19` `pub struct Noise { position: Vec3, radius: f32 }` (no kind). `:53` `hears(feet, noise, mult)`. About 26 `Noise {` sites (grep); DO NOT add fields.
- Gun shots: `rotland/src/shooting/update.rs:161` `events.noise = Some(shot_noise(..))`; `rotland/src/shooting/events.rs:20`; pushed at `rotland/src/app/frame_world/gun.rs:135-139` (`c.noises.extend(ev.noise)`).
- Bow: `rotland/src/app/frame_actors_combat.rs:338-341` and `:413-416` (`weapon.noise_radius`). Grenade: `rotland/src/grenade_play.rs:238`.
- Car engine and horn: `game_player/src/vehicles/car.rs:245` (radius = idle + (full - idle) * load); `data/vehicles.json` `noiseRadiusIdle` 40, `noiseRadiusFull` 80. Pushed at `rotland/src/app/frame_cars.rs:65` via `boat_world/noise_push.rs:8` `push_noise(out, &[(Vec3, f32)])`.
- Scream: `rotland/src/zombies/mod.rs:362-366` (`if out.scream`, radius `defs.behaviour.scream_alert_radius`, also `frame.screams`).
- Noise lifetime: cleared every frame (`rotland/src/app/frame_sim.rs:57-62`; `combat.rs:133`), but kept while the game is paused (`frame_actors_combat.rs:59-68` `keep_waiting_noises`, R57-08).
- Minimap: `rotland/src/app/minimap_draw.rs` 431 lines (over the limit: new code in a new file), `rotland/src/app/minimap.rs` 310 lines, `draw_minimap_hud` at `minimap_draw.rs:24`.

Night stalker and zombies
- `data/zombies.json`: `types` (walker, runner, brute, screamer, crawler, frozen, husk, bloater) and `behaviour`. `game_zombie/src/zombie/defs.rs`: `ZombieDef` is `deny_unknown_fields`; every field is required except `runClip` and `clips` (`#[serde(default)]`). Required: `maxHealth, wanderSpeed, chaseSpeed, sightRange, sightFovDeg, hearingMultiplier, attackRange, attackDamage, attackWindup, attackCooldown, loseTargetTime, xp, color, models`.
- Spawn table: `data/spawning.json` `types.day` / `types.night` (lists of `{id, weight}`). Pick: `game_zombie/src/spawner_config.rs:181-200` `pick_type_id` / `pick_type_id_core` (night uses `types.night`, unless the city core table applies).
- Spawn call: `rotland/src/play/spawn.rs:169-181` (the special pick is `["brute","screamer","crawler"]` at night; then `pick_type_id_core`; then `zombies.spawn_kind(kind, ground_pt)`).
- Night flag: `rotland/src/app/frame_sim_actors.rs:104` `is_night: !(6.0..20.0).contains(&play.hour)`.
- Looks: `rotland/src/zombies/spawning.rs:227` `spawn_kind`, `:236` `spawn_kind_look(kind, at, model)`; fallback model per kind `:36-45` (`zombie_01`).
- Specials: `game_zombie/src/zombie/specials.rs:18-25` `SpecialKind` enum (Brute, Screamer, Crawler, Frozen, Husk, Bloater); `data/special_zombies.json` has one block per special. RULE for R61: the stalker is NOT a `SpecialKind` (exhaustive matches elsewhere would break); it is found by its id `"stalker"`.
- Models: `tools/blender/characters/build_characters.py` (entries list; zombie_screamer entry ~`:165`; output `CHARACTERS_DIR/<name>.glb` at `:643`); kind-specific details in `tools/blender/characters/zombie_details.py` (`if kind == "zombie_screamer"` at `:22`). Baker: `baker/src/main.rs:12-13` reads `assets/models`, writes `assets/models.pack` (gitignored). Character `.glb` files ARE tracked in git.
- Eye glow: `engine/src/render/lit.wgsl:177` and `:269` set `glow = 1.0 - v.color.a`; `:200` adds `albedo * glow * 3.0`. So vertex alpha 0 on eye geometry self-lights it (both the static and the skinned path use the same file: verify in the picture). `rotland/src/floodlight_glow.rs` (lens fan, `GLOW_COLOR` alpha 0) is the reference.
- Test spawn flag: `--spawn-zombie=<kind>` (`rotland/src/app/test_flags/mod.rs:90-91`, `:332`; applied `test_flags/apply.rs:73-78` via `spawn_in_front_of_player`).

Other facts
- `rotland/src/app/test_flags/mod.rs` 372 lines (over the limit: new flag code in its own file). Parse pattern: `job_flags.rs` (R60-05).
- `tools/perf_scenes.sh`: `--set` names at `:72-85`; the scene `case` at `:146-165` (`night` = `--at=-384,1792 --hour=23 --flashlight`). `tools/pic_sheet.py OUT.jpg PIC...` makes one sheet.
- Big files (over ~300 lines already): `frame_actors_move.rs` 356, `zombies/mod.rs` 444, `minimap_draw.rs` 431, `state.rs` 465, `frame_input.rs` 495, `frame_actors_combat.rs` 543, `brain.rs` 407, `spawner_config.rs` 307, `test_flags/mod.rs` 372. Add a line or a new file only.

## Shared names (tasks must match EXACTLY; wave 1 tasks cannot compile against each other, so use only these)
- 01 `game_player::storage` (`game_player/src/storage.rs`): `pub enum StorageTarget { Car(String), Horse, Boat(String) }`; `key(&self) -> String` gives the bare car id for a car (no prefix, so the car code is unchanged), `"horse"`, `"boat:<id>"`; `from_key(&str) -> Option<StorageTarget>` (`"horse"`, `"boat:<id>"`, else `Car(key)`; empty or `"boat:"` is None); `title(&self) -> &'static str` gives `"Car trunk"`, `"Saddlebags"`, `"Boat hold"`. The `open_trunk` field stays `Option<String>` and holds the key (so `state.rs` is NOT changed).
- 01 `rotland::trunk_play::apply_storage_action(action, store: &mut Inventory, bag: &mut Inventory, items: &ItemRegistry) -> Option<String>`. `apply_trunk_action` keeps its signature and calls it with `&mut car.trunk`.
- 01 hub view: `HubView.storage_title: &'a str` (default `"Car trunk"`), drawn by `draw_trunk`.
- 02 `game_world::horses::bags` (`game_world/src/horses/bags.rs`): `SaddlebagConfig { slots: usize, max_weight: f32 }` from `data/horse_care.json` keys `saddlebagSlots` (6), `saddlebagMaxWeight` (30); `pub fn can_open(care: &HorseCare, horse_stopped: bool) -> bool` (saddled and stopped).
- 02 `game_player::boats::hold` (`game_player/src/boats/hold.rs`): `HoldConfig { slots: usize, max_weight: f32 }` from `data/motor_boat.json` keys `holdSlots` (8), `holdMaxWeight` (60); `pub fn can_open_hold(distance_m: f32, reach_m: f32, riding: bool) -> bool`.
- 02 save: bags go in a NEW top-level key of `extra["horses"]` named `"bags"`, and of `extra["boats"]` named `"hold"` (both optional, `Option`, `None` = empty). Record shapes are the existing `InventorySaveData`.
- 03 `game_core` `ItemDef.heavy: bool` (serde default false). `game_player::heavy_carry` (`game_player/src/heavy_carry.rs`): `HeavyCarryConfig { speed_mul: f32 }` from `data/carry.json` key `heavySpeedMul` (0.8); `pub fn carries_heavy(inv: &Inventory, items: &ItemRegistry) -> bool`; `pub fn heavy_speed_mul(carries: bool, cfg: &HeavyCarryConfig) -> f32` (returns `cfg.speed_mul` or 1.0).
- 04 `game_camp::map::noise_rings` (`game_camp/src/map/noise_rings.rs`): `NoiseKind { Gun, Car, Scream }`; `NoiseRing { kind, position: Vec2, radius: f32, age: f32 }`; `NoiseRingConfig { cap: usize, lifetime_seconds: f32 }` from `data/noise_rings.json` keys `cap` (24), `lifetimeSeconds` (6.0); `NoiseRings::new(cfg)`, `push(&mut self, kind, position: Vec2, radius: f32)` (full pool: the oldest ring is replaced), `tick(&mut self, dt: f32)`, `rings(&self) -> &[NoiseRing]`.
- 05 `game_zombie::zombie::stalker` (`game_zombie/src/zombie/stalker.rs`): `pub const STALKER_ID: &str = "stalker"`; `pub fn is_stalker(kind: &str) -> bool`; `StalkerConfig { sneak_speed, rush_speed, rush_range, look_away_deg, max_alive }` from `data/special_zombies.json` block `"stalker"`; `StalkerStep { rush: bool, speed: f32 }`; `pub fn stalker_step(cfg, to_player_xz: Vec2, player_forward_xz: Vec2, dist: f32) -> StalkerStep`; `pub fn may_spawn(alive: usize, cap: usize, is_night: bool) -> bool`.
- 06 model file: `assets/models/characters/zombie_stalker.glb`, model name `zombie_stalker`.
- 07 test flags: `--storage=car|saddlebags|hold` (`StorageDemo` enum) and `--noise-demo` (bool). Parse only (apply in 08 and 10).

## Rules for R61 helpers
- Gate: `tools/gate.sh --task tasks/<your task>.md --quick` while fixing, then the full gate once. Every cargo/game command under `flock /tmp/rotland-heavy.lock`.
- Test names: each NEW test fn starts with your task's `Test:` word (01 `storage_`, 02 `storage_save_`, 03 `heavy_`, 04 `noise_ring_`, 05 `stalker_`, 06 `stalker_model_`, 07 `storage_flag_`, 08 `storage_wiring_`, 09 `heavy_wiring_`, 10 `noise_wiring_`, 11 `stalker_wiring_`, 12 `r61_`).
- Every new number: `// data: <file> <key>` (preferred) or `// new: DECISIONS 2026-12-05 (why)`. Every number in the JSON gets a line in Worker notes.
- Every new `pub` item must be used somewhere (a test counts), or the unused check fails.
- Files under ~300 lines. Big files: one line or a new file (see the list above).
- Lead-only shared lines: `*/src/lib.rs`, `rotland/src/main.rs`, `rotland/src/app/{state,mod}.rs`, `game/src/lib.rs`, `game/tests/all/main.rs`, any `Cargo.toml`. Add them only to run the gate, revert, and write them in Worker notes. A `mod` / `pub use` line inside a `mod.rs` that is in YOUR `Files:` list is yours.
- If a test needs a `game::` path that the facade does not re-export, write the needed `pub use` line under Worker notes (lead adds it). Do not add it yourself.
- No sounds. No new light sources (eye glow is vertex alpha only). Terrain and grass stay green.
- Do not edit `docs/` (only 12 does), `AGENTS.md`, `CLAUDE.md`.
- Pictures and FPS: only tasks 12 (and the pictures named in 08, 10, 11 Worker notes) run the game. Other helpers do NOT run the game.
- Never write to real save folders. Old-save tests use JSON built in the test (`storage_save_` tests) and the COPY in 12.
