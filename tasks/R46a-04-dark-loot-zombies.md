# R46a-04: Darkness, station loot, sleeping zombies, and the old-save test

Wave 1, runs at the same time as 01, 02, 03. Read first: `tasks/R46a-common.md` (whole). Style: `tasks/R45-04-horde-and-park-calm.md` (pure logic + data + tests).

Files: rotland/src/light_underground.rs, rotland/src/light_underground_tests.rs, world/src/metro/subway_loot.rs, world/src/metro/subway_loot_tests.rs, world/src/metro/subway_zombies.rs, world/src/metro/subway_zombies_tests.rs, data/subway_dark.json, data/loot_tables.json, data/poi.json, save/tests/saves.rs, save/tests/fixtures/pre_r46a_save.json, tasks/R46a-04-dark-loot-zombies.md

Owns:
- `rotland/src/light_underground.rs` (NEW, pure): `SubwayDarkConfig` (serde, `from_json`, `from_repo()` reads `data/subway_dark.json` via `paths::repo_path`), `pub fn underground_lighting(lighting: &mut Lighting, cfg: &SubwayDarkConfig)` (sets sun, moon, ambient, sky, fog to the dark values; keeps the spot), `pub fn is_underground(stations: &[SubwayStation], p: Vec3) -> bool` (calls `station_contains_underground`). Check the type `Lighting` in `rotland/src/light.rs` (fields `sun_energy`, `moon_energy`, `ambient_energy`, `sky_top`, `sky_horizon`, `ground_horizon`, `ground_bottom`, `fog_begin`, `fog_end`, `fog_color`). Keep the file ~150 lines.
- `rotland/src/light_underground_tests.rs` (NEW, `#[cfg(test)]`, wired by the lead in `rotland/src/main.rs` or the module that declares `light`; the lead writes the mod line from Worker notes).
- `world/src/metro/subway_loot.rs` (NEW, pure): `pub fn station_loot(st: &SubwayStation) -> Vec<LootSpot>` (`world/src/loot.rs:12`). Per station: hall 2 (`metro_subway_hall`), platform 2 (`metro_subway_platform`), train 3 (`metro_subway_train`). Crate ids `subway_<station id>_<hall|platform|train>_<n>` (n from 1). Positions from the 03 fields (hall centre, platform centre, train car centres): take them from `SubwayStation` as merged (see 03 Worker notes). Spot yaw toward the room centre.
- `world/src/metro/subway_loot_tests.rs` (NEW).
- `world/src/metro/subway_zombies.rs` (NEW, pure): `pub struct SubwayZombieGroup { pub id: String, pub position: Vec3, pub yaw: f32 }`, `pub fn station_zombie_groups(st: &SubwayStation) -> Vec<SubwayZombieGroup>` (one group per room: hall, platform, train; `id` = the POI id `metro_subway_<hall|platform|train>_<station id>`; the position is at the room floor Y).
- `world/src/metro/subway_zombies_tests.rs` (NEW).
- `data/subway_dark.json` (NEW), `data/loot_tables.json` (ONLY three new keys: `metro_subway_hall`, `metro_subway_platform`, `metro_subway_train`, placed next to `metro_camp` / the other `metro_*` tables; do not edit other tables), `data/poi.json` (ONLY the new POI entries for the three room groups per station: 9 entries in total for 3 stations, same shape as `tw_stair_flight_z` with `"wakeHeightM": 3.0`).
- `save/tests/saves.rs` (ONLY new tests appended at the end; do not edit the existing tests) and `save/tests/fixtures/pre_r46a_save.json` (NEW, see the old-save test below).

Not owned: the render hook (05 calls `underground_lighting` in `rotland/src/app/render_frame.rs`), the placement and the kiosk clear zones (05), `world/src/metro/mod.rs` (lead), the pure station layout (03).

## Part A: darkness (`light_underground.rs`, `data/subway_dark.json`)
- Today: lighting has no underground concept (`rotland/src/app/render_frame.rs:247-272`). Underground, the sun, moon and sky still light the scene at the current hour, so the station would look like a lit street. Read `rotland/src/light.rs` `at_hour` (line ~96) to see the fields.
- `data/subway_dark.json` keys (all with `_why`, Claude default 2026-11-28): `sunEnergy` 0.0, `moonEnergy` 0.0, `ambientEnergy` 0.03 (the very low base, so the walls are a dark shape and not invisible; the flashlight does the rest), `skyTop` [0.0, 0.0, 0.0], `skyHorizon` [0.0, 0.0, 0.0], `fogBegin` 4.0, `fogEnd` 22.0, `fogColor` [0.01, 0.01, 0.012], `undergroundBelowM` 1.5 (read from `subway.json` by 03; keep ONE source: this key is a copy, so use the 03 value and do not duplicate it here; mention the choice in Worker notes).
- `underground_lighting`: sets the fields above. The spot (flashlight) stays as it is. Do not change `nvg`.
- Test: with the flashlight on, the spot survives and the sun/moon/ambient are the dark values; `is_underground` is false on the street and true in the hall below street; the override is idempotent.
- Flashlight: no automatic flashlight in this round (owner question, see `R46a-round.md`).

## Part B: station loot (`subway_loot.rs`, `data/loot_tables.json`)
- Use the crate system as it is: `LootSpot` with `table: Some("metro_subway_hall")` etc. and a stable `crate_id`. Looted state is saved already (`save/src/systems/worldstate.rs:51`).
- Table content (Claude default 2026-11-28, reuse the item ids that the other `metro_*` tables use; read one first, e.g. `metro_tower_office`): hall = a few food, bandages, a flashlight battery, 1 ammo box, paper; platform = tools, a torch, a bag, medical; train = luggage (backpack item), a pistol magazine, cash-like scrap, a first aid kit (rare). Each table: 3-5 entries with weights and a `count` range, the same JSON shape as the existing tables.
- Test: 7 spots per station; ids unique across the three stations; table names exist in `loot_tables.json`; positions inside the station footprint.

## Part C: sleeping zombies (`subway_zombies.rs`, `data/poi.json`)
- Use the POI zombie system (`game_zombie/src/poi_zombies/manager.rs:165-167`): a POI entry in `data/poi.json` with `zombies` [min, max], `zombieModels`, `lootTable`, `wakeHeightM` 3.0. The group wakes only when the player is within 3 m of its Y (so the street above does not wake it).
- Counts (Claude default 2026-11-28): hall [2, 3], platform [2, 4], train [1, 2]. Models: `zombie_01`, `zombie_02`, `zombie_03`, `zombie_soldier` (same names the other POIs use; check `data/poi.json`).
- `poi.json` entry ids: `metro_subway_hall_<station id>`, `metro_subway_platform_<station id>`, `metro_subway_train_<station id>` (9 entries). `lootTable` = `null` (loot comes from the crates).
- Test: 3 groups per station, ids match the POI ids in `poi.json` (parse the file in the test), positions at the room floor Y (the 03 values), counts within the ranges.

## Part D: old-save test (`save/tests/saves.rs`, fixture)
- Make the fixture `save/tests/fixtures/pre_r46a_save.json` from the CURRENT save format (`save/src/file.rs`, `save/src/systems/*.rs`): a JSON with `"version": 1`, `"savedAtUtc"`, and a `systems` block with the fields the game writes today (player, inventory, worldstate with `looted` and `visited` lists, time, base parts, camp upgrades, `extra` with `metro_radio` and `safe_house` keys as R44 wrote them). Copy the shape of `save/tests/fixtures/godot_save.json` and the real save code, do NOT invent new fields. Put nothing R46a-specific in it.
- Tests appended to `save/tests/saves.rs`:
  - `pre_r46a_save_loads`: `SaveFile::from_json_str(include_str!("fixtures/pre_r46a_save.json"))` is Ok, `version` 1, the `looted` list and the `extra` keys are read.
  - `pre_r46a_save_round_trips`: load, write with `to_json_pretty`, load again: equal `looted` and `extra` (no subway key appears by itself).
  - `subway_looted_crates_survive_a_save`: add `subway_centre_hall_1` to `worldstate.looted`, round trip, still there.
- Test that the save format version did NOT change (`FORMAT_VERSION` stays 1 unless the 05 wiring needs a key; this task adds no key).

## Number tags
Rust numbers: `// data: subway_dark.json <key>`, `// data: subway.json <key>`, or `// new: DECISIONS 2026-11-28`. JSON: a `_why` line in each file.

## Done when
`tools/gate.sh --task tasks/R46a-04-dark-loot-zombies.md` ends `GATE: PASS`. The new tests run (`--test` filter per `tools/gate.sh`). Fill `## Worker notes` with:
- Files changed.
- The `mod` lines for the lead (`rotland/src/main.rs` or the declaring module for `light_underground`, `world/src/metro/mod.rs` for the three `subway_*` modules, the test mods).
- The loot item ids you used (so the owner sees them) and the counts.
- The `undergroundBelowM` source you read (03 value) and any mismatch.
- Open questions (write, do not guess).

## Worker notes
