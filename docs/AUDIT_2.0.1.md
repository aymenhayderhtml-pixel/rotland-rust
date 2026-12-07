# Audit 2.0.1 (read-only clean-up audit)

Scope: every crate under `/home/aymen/Documents/rotland-rust` (1534 `.rs` files, 253,846 lines), `data/*.json`, `tools/*.sh|*.py`, `docs/*.md`, `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `.claude/skills/*/SKILL.md`.
Method: reading plus `grep`/`awk` only; no cargo, no game run, no file changes except this report.
Counts below were taken on 2026-12-07; paths are relative to the repo root.

## 1. Dead code

Method: every `pub fn/struct/enum/const/type` declaration was extracted, then checked with
`grep -rnw NAME --include='*.rs' . | grep -v './target'`, ignoring `pub use` lines, comment lines and lines inside
`#[cfg(test)] mod` blocks / `tests/` folders. Each row below had no remaining production hit.

| Item | Declared at |
|---|---|
| `EconomyConfig` (type alias) | game_camp/src/economy/config.rs:80 |
| `PlacementError` | game_camp/src/building/plan.rs:39 |
| `run_day_sim` | game_camp/src/economy/day_sim.rs:149 |
| `LivingWorld::threat_level` | game_camp/src/economy/living_world.rs:120 |
| `seconds_to_break` | game_camp/src/building/breach/crowd.rs:32 |
| `under_attack`, `tracked_attackers` | game_camp/src/building/siege.rs:367, :381 |
| `CampGuards::update_clear` | game_camp/src/camp_guards/guards.rs:205 |
| `pay_recruit_wages` | game_camp/src/guild/manager.rs:253 |
| `plan_hand_in` | game_camp/src/guild/task_hooks.rs:154 |
| `has_walls` | game_camp/src/camp_upgrades/types.rs:121 |
| `WALLET_SAVE_ID` / `BANK_SAVE_ID` / `TRADER_SAVE_ID` | economy/wallet.rs:3, bank.rs:4, trader.rs:8 |
| `combat_xp_for_kill`, `add_sprint_distance` | game_core/src/skills/rewards.rs:10, :31 |
| `STATS_SAVE_ID`, `STATS_LOAD_ORDER` | game_core/src/profile_stats/mod.rs:12, :16 |
| `validate_items` | game_core/src/loot/table.rs:170 |
| `validate_weapons` | game_core/src/items/registry.rs:98 |
| `hud_elements_overlap`, `damage_screen_point` | game_core/src/hud_math.rs:247, :308 |
| `SPECIAL_KINDS` | game_zombie/src/spawner.rs:21 |
| `InfluenceMaps::weakest_camp_sector` | game_zombie/src/influence/maps.rs:144 |
| `CAR_SYSTEM_ID` | game_player/src/vehicles/save.rs:4 |
| `ladder_prompt` | game_player/src/ladders/end.rs:98 |
| `CarCamera::toggle_hood` | game_player/src/vehicles/camera.rs:114 |
| `describe_gauge` | game_player/src/vehicles/gauge.rs:2 |
| `DOG_SAVE_ID` | game_world/src/dogs/save.rs:13 |
| `WeatherState::set_weather` | world/src/weather/mod.rs:188 |
| `ClockChanges::new_day`, `Clock::with_minutes_per_game_hour`, `Clock::is_day` | world/src/time.rs:19, :57, :70 |
| `loot_rolls_bonus_for_tier`, `roll_crate_item_count` | world/src/loot.rs:53, :63 |
| `KIND_CLEAR`, `KIND_FOG` | engine/src/render/weather.rs:24, :32 |
| `SkinInstance::hit_flash` (getter) | engine/src/render/skinned.rs:43 |
| `format_item_name` | rotland_ui/src/hub_ui/item_text.rs:16 |
| `Hud::notify_at` | rotland_ui/src/hud/manager.rs:98 |
| `draw_bounty_tracker` | rotland_ui/src/camp_ui/draw_bounties.rs:141 |

Test-only by design (not bugs, but removable): `apply_trunk_action` (rotland/src/trunk_play.rs:98, itself `#[cfg(test)]`),
`forget_for_test` (game_zombie/src/zombie/senses.rs:135), the `*_for_test` setters in
`game_zombie/src/zombie/brain_extras.rs:22-111`.

## 2. Unused data

Every `data/*.json` file is referenced by Rust somewhere (checked by extracting every `*.json` string literal and
comparing basenames; files loaded through a name variable were checked by hand). The following keys have no reader:

- `data/skills.json` - `farming.bonusPerLevel.cropYield`, and `combat.meleeDamage`, `combat.gunDamage`,
  `cooking.foodValue`, `agility.staminaMax`, `agility.moveSpeed`. Production `get_bonus(...)` calls exist only for
  `cropGrowth` (game_camp/src/farming/manager.rs:156), `animalDamage` (rotland/src/app/frame_world/gun.rs:64,
  frame_actors_combat/ranged.rs:206, melee.rs:37) and `animalStealth` (rotland/src/app/frame_sim_actors.rs:123).
  Checked with `grep -rn 'get_bonus' --include='*.rs' . | grep -v target`.
- `data/horse_targeting.json` - `wildHorsesIgnored`: parsed at game_zombie/src/horse_target.rs:20 (default :30) but
  never read; the code comment at :19 says "no code path reads it yet". Only a test asserts it
  (game/tests/all/horse_target_tests.rs:73).

## 3. Duplicate logic

- **`yaw_facing(dir)` = `(-dir.x).atan2(-dir.y)`** copied at rotland/src/boat_world/motor_spots.rs:35,
  rotland/src/boat_river.rs:149 (`yaw_for_direction`), rotland/src/horse_tame_play/run/helpers.rs:4,
  rotland/src/app/metro_flags/geometry.rs:20, world/src/lake/island_spots.rs:48,
  game_zombie/src/wandering_herds/state.rs:71 (`yaw_from_dir`, adds a zero guard), and in tests
  game/tests/all/motor_boat_tests.rs:60, boats_tests.rs:80. One helper beside `yaw_forward` in game_core/src/dir.rs.
- **Godot forward vector** `Vec3::new(-sy, 0.0, -cy)` already exists as `yaw_forward` (game_core/src/dir.rs:13) but is
  written inline at game_player/src/hit_react.rs:86 and :140, vault.rs:249, player.rs:209,
  game_world/src/melee_guard.rs:238.
- **`flat_world()` test fixture** (a `PhysicsWorld` with flat ground) is declared 20 times: game_player/src/vehicles/camera.rs:262,
  rotland/src/shooting/tests_helpers.rs:46, rotland/src/combat.rs:265, and 17 files under game/tests/all/
  (vault_tests.rs:5, spawner_tests.rs:8, dogs_tests.rs:8, towns_gameplay_tests.rs:21, zombie_brain_tests.rs:32,
  zombie_extras_tests.rs:33, animals_tests.rs:9, melee_tests.rs:18, siege_hooks_tests.rs:34, gun_tests.rs:13,
  spawner_city_tests.rs:10, flowfield_tests.rs:8, horse_zombie_hits_tests.rs:10, vehicles_tests.rs:9,
  stalker_wiring_tests.rs:18, pen_rules_tests.rs:12, zombie_tests.rs:12). One shared helper would do.
- **`smoothstep`** is written twice: rotland/src/car_visuals.rs:378 and world/src/weather/mod.rs:410 (`smoothstep_01`).
- **`from_repo` loaders**: 88 copies of "repo_path -> read_to_string -> serde parse" (e.g.
  game_camp/src/economy/config.rs:85 and game_zombie/src/horse_target.rs:42). A generic loader would remove most.

## 4. Long files (over 400 lines)

64 files. `wc -l` on each; suggestion is the topic split.

- 900 game/tests/all/building_tests.rs - placement/snap, breach/boards, siege damage, save.
- 895 game/tests/all/special_zombie_tests.rs - one block per special type.
- 838 save/tests/saves.rs - format round-trip, slots/backup, old-save imports.
- 814 game/tests/all/horse_taming_tests.rs - trust/feeding, scare, follow, save.
- 808 game/tests/all/vehicles_tests.rs - car physics, camera, spawn rules, save.
- 761 game/tests/all/camp_nights_tests.rs - probes, sieges, breach, learning, save.
- 758 game/tests/all/guild_task_hook_tests.rs - plan, apply, tracker rows, hand-in.
- 680 world/src/lake/tests.rs - island layout, shore, placement, mesh.
- 645 game/tests/all/zombie_extras_tests.rs - scream/eat/bang, crawler, steering, stuck escape.
- 588 game/tests/all/siege_tests.rs - chase, damage, tactics, data balance.
- 554 rotland/src/horse_tame_play/tests.rs - trust, scripted run, world rules.
- 525 rotland/src/boat_world/motor_ride_tests.rs - get-in/out, motor rules, damage/fuel, save.
- 520 humanoid/src/core_tests.rs - masks, pose pool, layers, events, config.
- 512 world/src/camp_layout/tests.rs - walls, buildings, pens, night.
- 510 world/examples/worldmap.rs - separate sampling from drawing.
- 506 rotland/src/app/frame_input.rs - keys/actions, hotbar, equipment.
- 503 rotland_ui/src/gunsmith_ui/draw_upgrade.rs - layout, cards, footer/buttons.
- 503 rotland/src/app/state.rs - move each state group into a submodule (player, world, camp, ui).
- 502 game/tests/all/guild_tests.rs - board, recruits, ranks, shop, state.
- 496 rotland_ui/src/menus/menus_draw/menus_draw_settings.rs - one block per settings tab.
- 491 world/src/scatter.rs - config/load, placement, tests.
- 490 game_camp/src/gunsmith/actions.rs - buy, sell, repair, upgrade.
- 490 game/tests/all/companion_tests.rs - orders, roles, recovery.
- 482 rotland/src/explosion_view.rs - mesh/batch, particles, shake.
- 481 game/tests/all/fishing_tests.rs - config, session, events.
- 480 rotland/src/app/anim_shot.rs - pose, camera, picture output.
- 480 game/tests/all/motor_boat_tests.rs - motion, fuel, shore, damage, save.
- 474 game_camp/src/building/siege.rs - target picking, damage, attacker tracking.
- 473 game_zombie/src/poi_zombies/manager.rs - spawn/wake, clear tracking, save.
- 473 game_camp/src/guild/companion/tick.rs - targeting, movement, combat, regen.
- 472 world/src/generator.rs - one function per generation stage.
- 471 game/tests/all/camp_tests.rs - camp life, NPCs, settlement.
- 465 world/src/generator_contents.rs - POIs, metro extras, safehouse.
- 462 game_zombie/src/horde_tactics/pile.rs - pile detection, climb state machine, tests.
- 460 rotland/src/camp_upgrade_view.rs - props, colliders, sync.
- 456 world/src/generator_world.rs - city attach, metro attach, layout.
- 456 rotland/src/streaming_metro.rs - chunks, colliders, furniture.
- 455 rotland/src/app/minimap_draw.rs - tiles, icons, compass.
- 448 game/tests/all/dogs_tests.rs - AI, combat, growth, save.
- 447 rotland/src/region_banner.rs - state machine, draw, tests.
- 439 game_zombie/src/horde_tactics/tactics.rs - flank, wall pick, spawn sides.
- 436 rotland_ui/src/menus/theme.rs - colours, spacing, widgets.
- 436 game_zombie/src/zombie/brain.rs - senses, steering, attack, wound.
- 432 world/src/metro/config.rs - one struct group per metro system.
- 431 rotland/src/boat_river_tests.rs - float, row, stops, seated rules, save.
- 428 game/tests/all/camp_upgrades_tests.rs - costs, walls, guards, traders.
- 423 world/src/metro/damage_tests.rs - damage levels, burnt, props.
- 423 game_camp/src/guild/companion/squad.rs - bodies, damage, morning, save.
- 422 humanoid/src/aim.rs - pitch aim, recoil spring, reload timing.
- 421 rotland_ui/src/hub_ui/tests.rs - one block per hub screen.
- 421 game/tests/all/economy_tests.rs - wallet, stock, supply-demand, living world.
- 419 rotland/src/car_visuals.rs - markers, emissive, smoke.
- 418 rotland/src/app/bench.rs - config, scenes, stats output.
- 417 game/tests/all/zombie_brain_tests.rs - senses, steering, attack, wound.
- 416 rotland/src/app/frame_sim_zombies.rs - sim, POI, voices, HUD events.
- 414 world/src/weather/mod.rs - config/load, state, follow, tests.
- 413 game_camp/src/camp_nights/runtime.rs - rhythm/warning, attack, breach, save.
- 409 humanoid/src/grip.rs - config load, finger curl, transitions.
- 408 world/src/terrain_paint.rs - colour rules, mesh build.
- 407 rotland_ui/src/metro_ui/draw_map.rs - base map, labels, tunnels, icons.
- 407 rotland/src/boat_world.rs - spots, ride, HUD.
- 405 game_player/src/vehicles/body.rs - body step, wheels, damage.
- 402 game/tests/all/ride_clip_tests.rs - pose angles, positions, per clip.
- 401 rotland/src/storage_play.rs - prompt, hold timer, apply action.

## 5. Number tags

2290 `// new: DECISIONS <date>` tags exist. DECISIONS.md has no row for two of their dates:

- **2026-11-23** - 435 tags, 0 rows in docs/DECISIONS.md. Examples: humanoid/src/motion/blend_list.rs:4, :11;
  game_player/src/boats/motion.rs:57, :71; game_player/src/swimming.rs:115, :117;
  game_camp/src/guild/companion/tuning.rs:3-18.
- **2026-11-22** - 49 tags, 0 rows. Examples: rotland/src/build_mode/ui.rs:31, :32, :36, :37;
  rotland_ui/src/camp_ui/upgrades/card.rs (10 tags).
- **2026-11-24** - 216 tags but only one row (melee v2). Most tags are other topics: game_player/src/hit_react.rs:6, :7, :86,
  vault.rs:7, fp_motion.rs:11-16, gun_feel.rs:18-21, and 38 in humanoid/src/swim_tests.rs.

Checked with `grep -rn '// new: DECISIONS' --include='*.rs' .` per date against `grep -c <date> docs/DECISIONS.md`.

## 6. Stale docs

Paths mentioned but missing (checked each with `[ -e path ]`; verified individually):

- docs/DECISIONS.md -> docs/archive/CITY_SPEC.md, docs/archive/RUST_PLAN.md, docs/NEON_ROUND.md,
  docs/PLAN_0.2.md, docs/PLAN_0.2_PUSH.md, docs/PLAN_1.1.md, docs/PLAN_1.2.md, docs/PLAN_1.3.md,
  tasks/R50-N2.md, tasks/R72-round.md.
- docs/IDEAS_HORDE.md, docs/LOCKED_AFTER_R61.md, docs/PARITY_OPEN.md, docs/WEEKLY_REVIEW.md -> docs/PLAN_1.3.md
  (PARITY_OPEN also -> docs/archive/RUST_PARITY_FULL.md; WEEKLY_REVIEW also -> docs/PLAN_1.2.md).
- docs/ISSUES.md -> tasks/R50-12-cabin-inside.md.
- docs/JESTER.md -> game/src/poi_zombies.rs, game/src/tree_felling.rs, game/src/zombie_voices.rs,
  rotland/src/car_solids.rs (the code moved: car_solids -> rotland/src/car_solid.rs, poi_zombies -> game_zombie/).
- docs/BUDGETS.md -> frame.sh.
- tools/README_TOOLS.md -> tasks/R72-round.md.
(docs/PLAN_2.0.md is the only PLAN_* file left; docs/archive/ holds only STATUS_HISTORY.md.)

## 7. Half-wired features

Known items:

- **Selling does not move prices: CONFIRMED.** The camp Sell button calls the stock-free `sell`
  (rotland/src/camp/actions.rs:15), and the shop UI imports the base `sell_price`
  (rotland_ui/src/camp_ui/draw_shop.rs:3). `sell_to_trader` (game_camp/src/economy/rules.rs:191), which feeds sold
  units back into stock, is called only from tests (game/tests/all/supply_wiring_tests.rs:70 etc.). Buying does pass
  the stock (`CampAction::Buy`), so only selling is asymmetric.
- **Only one trader town can be overrun: CONFIRMED, by design.** The trader is closed from
  `living.is_overrun(&living_cfg.trader_town)` (rotland/src/camp.rs:151-153) and `data/living_world.json:2` sets
  `"traderTown": "halden"`. Other towns can be overrun but have no trader in the live game.
- **Wolves reuse the dog model: CONFIRMED.** `data/animals.json:75` `"wolf": { "model": "dog_dark" ... }`.

New findings:

- **Skill bonuses mostly not applied.** Only 3 of the 9 `bonusPerLevel` keys are queried (section 2); melee/gun damage,
  stamina, move speed and food value have no production reader.
- **Combat and Agility XP are never awarded.** `combat_xp_for_kill` and `AgilityTracker` are test-only (section 1), and
  no `add_xp("combat"|"agility")` call exists: `grep -rn 'add_xp(' --include='*.rs' . | grep -v tests` shows only farming,
  hunting, bounty and crafting XP.
- **`draw_bounty_tracker` is never called** - only declared and re-exported (rotland_ui/src/camp_ui/mod.rs:25).
- **`plan_hand_in` is never called** - production uses `plan_hand_in_for` (rotland/src/app/frame_guild.rs:178).
- **Day simulator is tool-only** - `run_day_sim` is used by tests only; the live game uses
  game_camp/src/economy/day_sim_living.rs instead. Not a bug, but it is a second simulator to keep in sync.
- **Save-ID constants unused** - the actual save code writes literals ("bank" rotland/src/camp/persist.rs:12,
  "dog" game_world/src/dogs/save.rs:43, "cars" game_player/src/vehicles/manager.rs:344), so the constants
  (section 1) are a second source of truth.

## 8. Unsure

- The dead-code scan is name-based: an item used only through a glob import or a macro would be missed, and a name
  shared with a live item could hide both. The listed items were each re-grepped by hand, so the list is safe as
  "unused", but it may not be complete.
- The unused-data scan cannot see map keys resolved at runtime (loot table names, sound ids, model ids). I treated
  `loot_tables.json` pharmacy/ruin/warehouse, `melee_moves.json` oneHand, `metro.json` car_jam_* and the animal sound
  ids as used because code looks them up by name from other data; I did not trace every one.
- `data/horse.json` `gaitHysteresis` and the many `_why`/`*Why`/`_source` keys are documentation strings, not config.
- Some `// new: DECISIONS` tags may have a row under a different date; I compared date and topic only coarsely.

## Top 10 fixes

1. **Wire `sell_to_trader` into the camp Sell button and show `sell_price_now`** - the supply/demand system is already built and tested. Medium.
2. **Apply or delete the unused skill bonuses** (melee/gun damage, stamina, speed, food, crop yield) - either wire `get_bonus` into the combat/survival code or remove the keys. Medium.
3. **Award combat and agility XP** - call `combat_xp_for_kill` on kills and `AgilityTracker` on sprinting, or delete the dead API. Medium.
4. **Add DECISIONS rows for 2026-11-22, 11-23 and the non-melee 11-24 tags** (or retag them to an existing date). Easy.
5. **Fix stale doc paths** - PLAN_1.x/0.2, NEON_ROUND, archive specs, old task files (section 6). Easy.
6. **Deduplicate the yaw helpers and the forward vector** into game_core/src/dir.rs. Easy.
7. **Share one `flat_world()` test helper** across the 20 copies. Easy.
8. **Split the ten largest files** (building_tests 900, special_zombie_tests 895, saves 838, horse_taming 814, vehicles 808, camp_nights 761, guild_task_hook 758, lake tests 680, zombie_extras 645, siege_tests 588). Medium.
9. **Remove the dead pub API** in section 1 (or use the save-ID constants at the real save sites). Easy.
10. **Delete or wire `draw_bounty_tracker` and `plan_hand_in`** - each has a live replacement beside it. Easy.
