# R56 common: broken loops (bounties, dirty water, cars, magazine, map pins)

Rules: `AGENTS.md`, `tasks/LEAD.md`. Plan: `docs/PLAN_1.3.md` (R56 row, trap 4). Decisions: `docs/DECISIONS.md` (2026-12-04 R56 row).
Godot reference (read-only): `/home/aymen/Documents/zombi servival/scripts/` (C# files cited below).

## Owner scope (R56, five loops that are switched on in code but never reached)
1. **Deliver bounties** finish and pay. Turning in at the camp board takes the items out of the bag (Godot rule, ported).
2. **Dirty water**: E in shallow river or lake water fills dirty water; campfire boils it (recipe exists).
3. **Cars** spawn at gas stations and houses by the existing data rules (`data/vehicles.json`), solid, never inside walls/trees/water.
4. **Loaded magazine** is restored after save/load (ammo in the gun, not the bag).
5. **Map pins**: death spot (where you died) and parked cars.
- Done when: a unit test per loop, old saves load, pictures show each loop, average FPS >= 20 in the changed scene.
- No sounds. No new bounty kinds. No new items (no empty bottle exists, see facts B).

## Verified facts (checked in this scout pass, 2026-12-04)

### 1. Bounties (deliver never progresses or finishes)
- `game_camp/src/bounties/progress.rs:35` `on_item_delivered` exists but has NO caller in `rotland/` or `game_camp/` (grep). Test-only use: `game/tests/all/bounties_tests.rs:157,161`.
- `game_camp/src/bounties/manager.rs:178-198` `claim` only checks `is_done()` (`def.rs:113`, progress >= target). It never looks at the bag.
- `rotland/src/camp/actions.rs:40-47` `CampAction::TurnIn` calls `self.bounties.claim(&bounty)` and pays wallet. The `bag` is in scope (`apply(..., bag: &mut Inventory, ...)` line 7).
- Godot: `scripts/Bounties/BountyManager.cs:164-170` Claim removes the items (`Inventory.Remove`); when short it refuses with "You need N item in the bag". Progress comes from the bag: `UpdateProgress` (~line 265-275, `bag.Count(item)`), subscribed to `InventoryChanged` (line 53). Test: `scripts/Debug/Tests/DeliverBountyTakesItems.cs`.
- Deliver bounties in `data/bounties.json` lines 11-16 and 21: items `wood`, `cloth`, `raw_meat`, `hide`.
- Claim button only enabled when done: `rotland_ui/src/camp_ui/draw_bounties.rs:121`.

### 2. Dirty water (fill and boil)
- No caller of `game::swimming::try_gather_dirty_water` (`game_player/src/swimming.rs:232`); only tests (`game/tests/all/swimming_tests.rs:117-132`). Gather is unreachable.
- `game/tests/all/data_integrity.rs:25-28` says dirty water is "Gathered by pressing E in shallow lake water". So the intended source is the E gather.
- Cooldown is data: `data/swimming.json` line 7 `dirtyWaterCooldownSec: 2.0` (Rust field `dirty_water_cooldown_sec`, `swimming.rs:23`).
- Boil recipe exists: `data/recipes.json:14-16` (`water_bottle` from `dirty_water`, station `campfire`).
- Items: `data/items.json:10` water_bottle, `:12-13` dirty_water (maxStack 5, thirst 25, health -8).
- **No empty container item exists** (only `water_bottle` and `watering_can`, which is a tool that holds 5 waters, `items.json:80-81`). Default: no container; E gathers dirty water straight into the bag.
- Godot had NO river/lake fill (only a placed pickup, `scenes/Main.tscn:391-393`; see `data_integrity.rs:19-23`). So this is a new interaction: note it in DECISIONS.
- Fishing precedent (same E-style lake check): `rotland/src/app/frame_water.rs:118-122` (`lake.is_some_and(|l| game::can_fish_at(...))`).
- Water data: `world/src/rivers/mod.rs:160` `water_at(x, z) -> Option<f32>`; lake `world/src/generator.rs:109`. Zone helper `game_player/src/swimming.rs:209` `river_zone_at`, used at `rotland/src/app/frame_sim_player.rs:125`.
- E routing: `rotland/src/app/frame_world/world_prompts.rs:127` calls `play_state.interact_tick(...)`; prompts from `rotland/src/crates.rs:159` `interact_prompt`. The interact code only knows crates and world items today (`rotland/src/play/interact.rs:12-63`).

### 3. Cars at gas stations and houses
- Rust has the rules but no POI caller: `wants_car`, `poi_car_id`, `poi_parking_xz` are used only in tests (`game_player/src/vehicles/spawn_rules.rs:33,54` and the wrapper block 100-127).
- Only the camp car is spawned: `rotland/src/app/start_world.rs:291-306` (`cars.spawn_car(CAMP_CAR_ID, ...)`). `Cars::spawn_car` is `game_player/src/vehicles/manager.rs:71`.
- `Cars::respawn_chunk` (`manager.rs:93`) only revives EXISTING records; it creates none. Caller: `rotland/src/app/frame_cars.rs:40-44`.
- Data: `data/vehicles.json` `spawnChance` 0.35, `spawnBuildings` ["gas_station", "house_small"], `spawnFuelMinFrac` 0.0, `spawnFuelMaxFrac` 0.3, `colours` ["red", "blue"], `carHalfWidth` 0.8 / `carHalfLength` 1.9 (game_player/src/vehicles/config.rs:92-97).
- POI lots: `data/poi.json:9` house_small lot [9,7]; `:12` gas_station lot [10,8]. Godot `HalfWidth = lot[0]/2` (`Godot World/PoiBuildingDef.cs`); Rust has `half_width()` at `world/src/poi.rs:71`.
- Godot rule to port: `scripts/Vehicles/CarManager.cs:167-186` `EnsurePoiCar`: id `car_<poiId>`, skip if record/live exists or `WantsCar` false, park at `PoiParkingXZ` (east wall + gap 3.5, `PARKING_GAP` in spawn_rules.rs:14), yaw `poi.Yaw + PI/2` (`CarManager.cs:23`), drop height 1 m (`:21`). Godot runs it on chunk load (`RespawnChunk`, `CarManager.cs:76-85`).
- Chunk POIs: `world/src/generator_contents.rs:45` `chunk_contents(coord) -> (Vec<PoiInstance>, Vec<PropInstance>)`.
- Colliders: parked cars get a static box from the car model's colliders: `rotland/src/car_solid.rs:68-80` (`from_pack`, model `car_hatchback_red`, fallback `default_car_box` at 12-31, half 0.8 / 2.4 / 1.9). Parked records get solids automatically (`start_world.rs:144`).
- Blockers to check before placing (no existing helper does this): water `world/src/rivers/mod.rs:160`, POI lots `world/src/poi.rs:173` `is_in_any_lot`, trees via props/scatter (`world/src/scatter.rs:31` `is_tree`; helper picks the cheapest reliable query).

### 4. Loaded magazine not restored
- Save writes only the EQUIPPED gun, from `play_state.last_shot.ammo.0` (`rotland/src/app/save_load.rs:75-82`).
- Nothing reads `magazines`. `WeaponsSaveData.magazines` (`save/src/systems/weapons.rs:7-12`, serde default) is read only for `equipped` (`rotland/src/app/start_world.rs:278-279`).
- The gun state is `Shooting.guns: HashMap<String, Gun>` (`rotland/src/shooting/mod.rs:25-30`, private). `set_magazine` is `#[cfg(test)]` only (`mod.rs` ~80-84). A missing gun is created FULL: `rotland/src/shooting/update.rs:88-90` `or_insert_with(|| Gun::new(weapon.magazine_size))`.
- `Shooting` is the private field `play.rs:64` (`shooting: Shooting`).
- No new save field needed: keys already exist (`magazines` map of weapon id -> rounds).

### 5. Map pins
- Death spot is NEVER set. `death_spot` only appears in `game_camp/src/map/state.rs:38,110,149` (field, save, load) and `markers.rs:89` (marker). Tests set it by hand (`game/tests/all/map_tests.rs:124-196`).
- Death sites that call `camp.on_death` (no position passed): `rotland/src/app/frame_sim_player.rs:63` and `:173`, `rotland/src/downed_play.rs:194`. `rotland/src/camp.rs:121-126`.
- Godot sets it on death: `scripts/World/WorldMap.cs:110-119` `OnPlayerDied` sets `State.DeathSpot` to player XZ. Drawn in `scripts/UI/MapMarkers.cs:47-50`.
- Rust draws it already: `game_camp/src/map/markers.rs:89-91`, `rotland/src/app/minimap_draw.rs:226`, `rotland_ui/src/map_ui/draw.rs:180`, icon `draw_icons.rs:83`.
- Parked cars: NO map pin exists. `MapMarkerKind` is `Camp, Building, Bounty, Death, Waypoint` (`markers.rs:13-19`). Godot has no car pin either. Matches on the kind: `minimap_draw.rs:154-226`, `rotland_ui/src/map_ui/draw.rs:174-180`, `game_camp/src/map/minimap.rs:137`.
- Found buildings are fed by `rotland/src/poi_links.rs:40` with `MapState::FOUND_RADIUS` 60 m (`state.rs:47-49`). Map state is `play.map` (`rotland/src/play.rs:86`).

## Design defaults (owner may tune after play test; each new number gets `// new: DECISIONS 2026-12-04` or `// data:`)
1. **Deliver bounties**: ported from Godot. Progress reads the bag each frame; TurnIn takes the wanted items (refused with "You need N item in the bag" when short). Owner-visible: progress on the board goes up as you collect.
2. **Dirty water**: no container needed. E in shallow river water or within reach of the lake shore gathers 1 dirty water (cooldown 2.0 s from data). Boil at a campfire (existing recipe). Bag full: toast, nothing lost.
3. **Cars**: existing data rules: 35% of gas stations and houses get one parked car; colour from `colours`; fuel from `spawnFuelMin/MaxFrac`. A car is only placed on a clear spot (candidate sides east, west, north, south; none in water, lots, or trees); if none is clear, no car. Cars are solid (pack colliders).
4. **Magazine**: the exact rounds in every gun you have used are restored (not just the equipped one). Old saves with no value start at a full magazine as now.
5. **Pins**: death spot = XZ where you died, replaced on the next death, kept until then (Godot sets it on death only). Parked cars: pinned once seen within `FOUND_RADIUS` (60 m), like buildings.

## Shared names (tasks must match EXACTLY)
- `rotland/src/app/test_flags/broken_loops.rs` (R56-01): `pub const BROKEN_LOOP_FLAG_NAMES: &str = "bounty|water|cars|ammo|pins";` `pub enum BrokenLoopFlag { Bounty, Water, Cars, Ammo, Pins }` with `parse(&str) -> Option<Self>`, `key(self) -> &'static str`. Flag: `--broken-loops=<name>`. `TestFlags.broken_loop: Option<BrokenLoopFlag>`.
- `game_camp/src/map/markers.rs` (R56-01): `MapMarkerKind::Car` (new variant, drawn by 01, filled by 06).
- `game_camp/src/bounties/manager.rs` (R56-04): `BountyManager::sync_bag_progress(&mut self, count: &dyn Fn(&str) -> u32) -> usize` (returns the number of bounties that moved). TurnIn in `rotland/src/camp/actions.rs` does: sync from the bag, refuse if short, `bag.remove(item, target)`, then `claim`. Inventory API: `game_core/src/items/inventory.rs:82` `count`, `:93` `has`, `:231` `remove`.
- `rotland/src/app/water_fill.rs` (R56-02, new file, lead adds `mod water_fill;` to `rotland/src/app/mod.rs`): `pub(super) fn fill_dirty_water(...)` gate on E and zone; calls `game::swimming::try_gather_dirty_water`.
- `game_player/src/vehicles/poi_cars.rs` (R56-03, new file; 03 adds `pub mod poi_cars;` to `game_player/src/vehicles/mod.rs`, which it owns): `pub fn candidate_parking_spots(poi_xz: Vec2, poi_yaw: f32, half_width: f32, half_depth: f32, gap: f32) -> [Vec2; 4]` (east first, then west, north, south). `pub fn spot_is_clear(...)` takes the footprint checks as inputs. `Cars::ensure_poi_car(...)` lives in `manager.rs`.
- `rotland/src/shooting/mod.rs` (R56-05): `Shooting::magazine_rounds(&self, weapon_id: &str) -> Option<u32>`, `Shooting::restore_magazines(&mut self, rounds: &HashMap<String, i32>)`, `Shooting::all_magazines(&self) -> HashMap<String, i32>`. `Play::shooting()` accessor in `rotland/src/play.rs`.
- `game_camp/src/map/state.rs` (R56-06): `MapState.parked_cars: Vec<Vec2>` saved under key `"parkedCars"` (missing key = empty). `MapState::note_death(&mut self, xz: Vec2)`.

## Shared lines (lead adds at merge, text copied from Worker notes)
- `rotland/src/app/mod.rs`: `mod water_fill;` (02).
- `game_player/src/lib.rs` / `game/src/lib.rs`: re-export `poi_cars` items if 03 adds them (03 notes give the exact line).
- `game/tests/all/main.rs`: `mod poi_cars_tests;` (03), `mod map_pins_tests;` (06) if created.
- `rotland/src/app/state.rs`: no new fields in R56 (pins live in `play.map`, shooting in `play.shooting`).

## Rules for R56 helpers
- Same as `tasks/R55-common.md` (gate, worktree, `--save-dir=/tmp/<task>-saves`, no sounds, commit only your `Files:`).
- Gate: `tools/gate.sh --task tasks/<your task>.md --quick` while fixing, then full gate once. Every cargo/game command under `flock /tmp/rotland-heavy.lock`.
- Every new number: `// data: <file> <key>` or `// new: DECISIONS 2026-12-04`.
- Old saves: a new save field needs `#[serde(default)]`; a test loads a JSON with the field missing.
- Read `docs/CODEMAP.md` only to find files; use grep, don't trust old line numbers.
