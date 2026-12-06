# R93: Furnished houses B + animals (smart animals S17, wolf packs)

Plan: `docs/PLAN_2.0.md` (R93 row). S17 idea: `docs/LOCKED_AFTER_R61.md` line 136 (Own code).
Rules: `AGENTS.md`, `tasks/LEAD.md`. Every new number gets `// new: DECISIONS 2026-12-06` and the R93 row in `docs/DECISIONS.md` (already written by the lead).

All R93 tests are named starting with `r93_` and the gate `Test:` line is `Test: r93_`.

## Part A: furnished house types in towns (4 types)

Facts checked in the code:
- `data/towns.json` `interiors.buildings` lists 8 types. `adobe_house` is already done by R92 (`data/house_interiors.json`, `world/src/house_interiors.rs`). The other 7 still use the old blocky `int_*` spots (`world/src/towns/interior.rs`).
- Town building weights (`data/towns.json`): `log_cabin_snow` 4.0, `stilt_shack` 4.0, `motel` 1.0, `ranger_station` 1.0.
- `world/src/generator_contents.rs` skips `towns::interior::place` when `house_interiors::has_building(type)` is true. Adding a type to `data/house_interiors.json` is enough to switch it off; no Rust wiring needed.
- Interior floor heights from `data/towns.json`: `log_cabin_snow` 0.1, `stilt_shack` 1.2, `motel` 0.1, `ranger_station` 0.1.
- Door positions and footprints are in `data/towns.json` (`interiors.buildings.<type>.doors`, `footprints`). Keep furniture clear of doors (`door_clear_m` 1.2 in towns.json).
- Leave `desert_store`, `bait_shop`, `research_station` on the old spots (not in this round).

Work:
1. Add 4 entries to `data/house_interiors.json`: `log_cabin_snow`, `stilt_shack`, `motel`, `ranger_station`. Each: `floorY` (above), 5-8 `furniture` items from the existing 19 `kenney_furn_*` models (no new models), and 1-2 `loot` spots with `"table": "house"`. Coordinates in building-local metres (x right, y forward), as in R92.
2. Rename and extend the test `house_interiors_json_has_three_house_types_and_valid_models` to `r93_house_interiors_json_has_seven_house_types_and_valid_models` (7 ids, every model file exists).
3. Add `r93_towns_furnished_types_skip_old_interior`: for each of the 4 ids, `has_building` is true and `towns::interior::place` is not called (test the flag only, not the whole generator).
4. Scenes (pictures): `data/scenes/motel_inside.json` and `data/scenes/stilt_shack_inside.json`, same format as `data/scenes/house_small_inside.json`.

## Part B: smart animals (S17) and wolf packs

Facts checked in the code:
- Wild animals: `game_world/src/animals/` (`manager_update.rs` step 2 treats noises as threats via `animal.ai.react(...)`; `ai.rs` `think`; `ai_states.rs` flee). Data: `data/animals.json` (species deer, rabbit, boar; spawn biomes; behaviour). Config structs: `game_world/src/animals/config.rs` (serde, camelCase).
- Zombie list already reaches the animal update: `AnimalUpdateContext.zombies: &[(u64, Vec3, bool)]` (id, position, is_dead), wired in `rotland/src/app/frame_sim_actors.rs` `step_wildlife`. Only boars use it today (fight).
- Birds: the wild "birds" are the crows in `game_world/src/crows/` (flock, startled by the player, `data/crows.json` startleRadius 12 / running 20 / gunshot 60). Update call: `rotland/src/metro_life.rs` `update(...)`, called from `rotland/src/app/frame_sim.rs` (zombie list `zombie_status` is a local there).
- There is NO wolf model. Wolves use the existing `dog_dark` model (`assets/models/animals/dog_dark.glb`, has a skeleton). The helper must check that the dog model has clips `idle`, `walk`, `run`, `charge`, `attack`, `die`, `alert` (the animal code falls back to `idle` and hides a mesh with no clip). If a clip is missing, stop and write it under Worker notes. Do not add sounds (owner removed them).
- `game/tests/all/animals_tests.rs` `test_data_loads_completely` asserts 3 species; with wolf it becomes 4.

Work:
1. Deer flee from zombies (not only the player). In `manager_update.rs` step 2, for each live animal with `fleesZombies` true, find the nearest live zombie within `zombieSenseRange`; if found, call `animal.ai.react(zombie_pos, false, ...)` like a noise. Pure logic in a NEW file `game_world/src/animals/zombie_sense.rs`: `pub fn nearest_live_zombie(pos: Vec3, range: f32, zombies: &[(u64, Vec3, bool)]) -> Option<Vec3>` (flat distance, dead zombies ignored). Keep files under ~300 lines; `config.rs` is 339 lines, so put new config fields in a new small file if needed.
2. Crows flee from zombies: `game_world/src/crows/flock.rs` `update` gets a `zombies: &[Vec3]` (live zombie positions) argument; a live zombie within `zombieStartleRadius` starts a startle exactly like the player does (`is_startled` / `begin_startle`). Add `zombieStartleRadius` to `data/crows.json` and `CrowsConfig` (`game_world/src/crows/mod.rs`). `metro_life.rs` passes the positions; `frame_sim.rs` builds them from `zombie_status`. Update `game_world/src/crows/tests.rs` for the new argument.
3. Wolf species in `data/animals.json` (`species.wolf`): `model` "dog_dark", no `buckModel`, `health` 70, `bodyRadius` 0.4, `bodyHeight` 0.95, `walkSpeed` 1.5, `runSpeed` 9, `detectRange` 30, `herd` [3, 4], `packHunt` true, `danger` true, `chargeSpeed` 8, `attackRange` 1.8, `attackDamage` 12, `attackCooldown` 1.2, `attackKnockback` 4, `xp` 40, `meat` 3, `hide` 1. No sound keys. Add "wolf" to `spawn.biomes` for `forest` and `mountains`.
4. Pack hunting: a new `packHunt` flag on the species (`config.rs`). When a pack wolf starts a charge (`begin_charge` in `ai.rs`), it also returns `herd_alarm` so the whole herd (same `herd_id`) charges. The existing alarm path in `manager_update.rs` step 4 already does the rest. If `begin_charge` cannot return the alarm without a bigger change, write it under Worker notes.
5. Deer flee numbers in `data/animals.json` `species.deer`: `fleesZombies` true, `zombieSenseRange` 20.
6. New `// new: DECISIONS 2026-12-06` numbers (Claude defaults, owner may change): `zombieSenseRange` 20 m (deer), `zombieStartleRadius` 15 m (crows), wolf numbers in item 3, `herd` [3, 4].
7. Tests in a NEW file `game/tests/all/animals_flee_zombies_tests.rs` (helper adds `mod animals_flee_zombies_tests;` to `game/tests/all/main.rs` only to run the gate, reverts it, and writes the exact line under Worker notes):
   - `r93_nearest_live_zombie_in_range` (in range returns the nearest position)
   - `r93_nearest_live_zombie_ignores_dead_and_far` (dead or out of range returns None)
   - `r93_deer_flees_from_zombie_without_player` (no player near, zombie at 10 m: deer state becomes Alert/Flee)
   - `r93_wolf_pack_charges_together` (3 wolves in one herd; one starts a charge; all 3 leave Calm)
   - `r93_wolf_species_loads` (wolf fields as above; `biomes` forest and mountains contain wolf)
   - Update `test_data_loads_completely` in `game/tests/all/animals_tests.rs` to 4 species (only that line group).
   - `r93_crow_startles_from_zombie` in `game_world/src/crows/tests.rs` (zombie at 10 m starts a startle; zombie at 20 m does not).

## Scenes (pictures, one sheet at the end)
- `data/scenes/motel_inside.json`, `data/scenes/stilt_shack_inside.json` (Part A).
- `data/scenes/animals_flee_zombies.json`: a deer and 2 crows on the plains, 4 zombies walking in 10 m from them, no player shot. Use setup keys that already exist in `rotland/src/scene/setup.rs`. If none fit, add ONE key there and list it under Worker notes.
- `data/scenes/wolf_pack.json`: forest, 3 wolves charging the player (`--god-mode`).
Each scene: `frames` 240, `fixed_dt` 0.0333333, `size` [1280, 720], `picture` named after the id.

## FPS and checks
- This round does not change `engine`. Owner rule still applies: average FPS >= 20 at 1080p in the changed scenes (`tools/perf_scenes.sh` on `wolf_pack` and `animals_flee_zombies`; the lead runs it).
- Gate: `tools/gate.sh --task tasks/R93-round.md --quick` while fixing (`Test: r93_`), full gate before the lead's merge.
- No new models, no sounds, no engine code, no `main` commits, no pushes.

## Files
data/house_interiors.json, data/towns.json (read only), data/scenes/motel_inside.json, data/scenes/stilt_shack_inside.json, data/scenes/animals_flee_zombies.json, data/scenes/wolf_pack.json, world/src/house_interiors.rs, data/animals.json, data/crows.json, game_world/src/animals/config.rs, game_world/src/animals/manager_update.rs, game_world/src/animals/ai.rs, game_world/src/animals/zombie_sense.rs (new), game_world/src/animals/mod.rs, game_world/src/crows/flock.rs, game_world/src/crows/mod.rs, game_world/src/crows/tests.rs, rotland/src/metro_life.rs, rotland/src/app/frame_sim.rs, rotland/src/app/frame_sim_actors.rs, rotland/src/scene/setup.rs (only if a key is needed), game/tests/all/animals_tests.rs, game/tests/all/animals_flee_zombies_tests.rs (new). docs/DECISIONS.md: the R93 row is already written by the lead; only edit it if a number changes.
Shared (lead writes at merge): `game/tests/all/main.rs` (mod line), `game_world/src/lib.rs` if a new module needs export.

## Worker notes

**Round 2 rework (lead's message):** all four asks done. Full gate `GATE: PASS` (3234 tests).

**1. Wolf clips (data-driven):**
- `data/animals.json` wolf: `"clipFallbacks": {"charge": "run", "attack": "run", "alert": "idle"}`. New field `clip_fallbacks` on `AnimalSpeciesData`.
- `game_world/src/animals/clip_alias.rs` (new): `resolve_clip(wanted, fallbacks, has)` = the clip itself, else the species fallback, else `idle`. `rotland/src/wildlife.rs` pose uses it.
- Tests: `r93_wolf_clips_resolve_in_dog_dark` (reads the clip names from `dog_dark.glb`, all 7 wolf clips resolve; charge->run, attack->run, alert->idle), `r93_resolve_clip_prefers_clip_then_fallback_then_idle` in `clip_alias.rs`.

**2. Scenes (real positions, new setup key):**
- New setup key `setup.wild_spawn` = `{animals: [...], zombies: [...]}`, groups of `{id, count, offsetM [side, ahead], spreadM}`. Code: `rotland/src/scene/setup.rs` (structs), `rotland/src/app/test_flags/wild_spawn.rs` (new), wired in `from_scene.rs`, `test_flags/mod.rs`, `test_flags/apply.rs`. Animals in a group of 2+ share one herd (`Animals::spawn_herd_at`, appended to `game_world/src/animals/manager.rs`).
- `motel_inside`: Dusthollow motel lot at (-897.23, 3531.52), yaw -1.839. Door (local 0,-0.35/1.425) and start inside at (-896.85, 3531.26). Camera y 4.9 (ground there is 3.22 m). Found by probing `towns()` lots and `height()` (temporary probes, removed).
- `stilt_shack_inside`: Blackwater stilt lot at (3414.19, 828.80), yaw 2.884. Start (3414.14, 828.99), camera y 2.8. Ground 0.48 m, floor 1.2 m.
- `animals_flee_zombies`: `start_at` [300, 0] (plains, 200 m from camp; `biome` removed because the biome teleport goes back near camp). `wild_spawn`: 1 deer at offset (0, 16), 4 walkers in a line at (0, 26) spread 5. Stats show animals 1, zombies 4.
- `wolf_pack`: `wild_spawn`: 3 wolves at offset (0, 12), spread 2.5. Spawns on frame 0, no 10 s wait. Stats show animals 3.

**3. Shared line:** `game/tests/all/main.rs` now has `mod animals_flee_zombies_tests;` after `mod animals_tests;` (committed).

**4. Pictures:** `/tmp/r93-sheet.jpg` (debug build, 240 frames for animal scenes). Looked at all four:
- motel: inside the room, bed and wall visible; camera is close (fine, not tuned).
- stilt shack: inside, bed, table, stove, and one zombie standing in view of the camera (not tuned).
- animals_flee_zombies: plains with 4 zombies visible in the distance. The deer is not clearly visible in the frame (small, far). Not tuned.
- wolf_pack: 240 frames is 8 s, so the wolves have charged in; in frame the wolves are small and partly behind trees. A wolf at frame 40 is visible behind a tree trunk.

**FPS (release build, 1920x1080, 20 s, `--no-picture`, `--warmup=2`):**
- `wolf_pack`: avgFps 49.5 (1% low 29.5)
- `animals_flee_zombies`: avgFps 53.0 (1% low 30.4)
Both above the 20 FPS floor. These runs are not the owner's real check.

**Crows:** not in `animals_flee_zombies`. The crows only exist in the metro world (perches), and the setup key does not place them. Crows are still covered by the unit test `r93_crow_startles_from_zombie`.

**Other edits this round:** `rotland/src/wildlife.rs` clip lookup; `game_world/src/animals/config.rs` (`clip_fallbacks`); `game_world/src/animals/mod.rs` exports; `scene/setup.rs` `wild_spawn` and `SceneSetup` field (SceneSetup is `deny_unknown_fields`, so the field is required).

**Open questions for the lead:**
1. Check the pictures for the motel camera (very close) and the stilt camera (zombie in view). Tune if you want.
2. Crows in the flee scene need a metro setup, a separate scene.
3. Wolves: the `dog_dark` model has no `charge`/`attack`/`alert` clips. The fallbacks make them run and idle. A real wolf model is still the better fix.

**Helper mistakes to log in docs/JESTER.md (I did not edit docs):**
- First gate run failed clippy `too_many_arguments` on `metro_life::update` (fixed with a documented allow).
- A background gate run wrote nothing, so the full gate was re-run in the foreground.
- First scene attempts (motel, stilt, animal scenes) used guessed positions and showed sky or camp. Probing the real lot positions with `towns()` and `height()` fixed it.
- `biome` in a scene teleports the player near camp, which overrides `start_at`.

## Gate report
- date: 2026-12-06
- base: main
- files changed (31): data/animals.json, data/crows.json, data/house_interiors.json, data/scenes/animals_flee_zombies.json, data/scenes/motel_inside.json, data/scenes/stilt_shack_inside.json, data/scenes/wolf_pack.json, game/tests/all/animals_flee_zombies_tests.rs, game/tests/all/animals_tests.rs, game/tests/all/main.rs, game_world/src/animals/ai.rs, game_world/src/animals/clip_alias.rs, game_world/src/animals/config.rs, game_world/src/animals/manager.rs, game_world/src/animals/manager_update.rs, game_world/src/animals/mod.rs, game_world/src/animals/zombie_sense.rs, game_world/src/crows/flock.rs, game_world/src/crows/mod.rs, game_world/src/crows/tests.rs, game_world/src/crows/zombie_scare.rs, rotland/src/app/frame_sim.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/from_scene.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/wild_spawn.rs, rotland/src/metro_life.rs, rotland/src/scene/setup.rs, rotland/src/wildlife.rs, tasks/R93-round.md, world/src/house_interiors.rs
- tests passed: 3234
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
