# R46b-04: Tunnel loot, sleeping tunnel zombies, and the dark rule for the tunnels

Wave 1, starts when 03 is merged (its tests need the 03 structs; write the code at once). Read first: `tasks/R46b-common.md` (whole). Style: `tasks/R46a-04-dark-loot-zombies.md`.

Files: world/src/metro/tunnel_loot.rs, world/src/metro/tunnel_loot_tests.rs, world/src/metro/tunnel_zombies.rs, world/src/metro/tunnel_zombies_tests.rs, rotland/src/light_underground.rs, rotland/src/light_underground_tests.rs, data/loot_tables.json, data/poi.json, tasks/R46b-04-zombies-loot.md

Owns:
- `world/src/metro/tunnel_loot.rs` (NEW, pure): `pub fn tunnel_loot(t: &SubwayTunnel) -> Vec<LootSpot>`. Service room crates (`metro_tunnel_service`, `crateCounts.service` 2) and wreck crates (`metro_tunnel_wreck`, `crateCounts.wreck` 2). Crate ids `tunnel_<tunnel id>_service_<n>` and `tunnel_<tunnel id>_wreck_<n>`, n from 1. Positions: inside the room (room centre, shelves side) and on the wreck's walkway-side top (the wreck centre, lifted by the wreck's height). Yaw toward the room / tunnel centre.
- `world/src/metro/tunnel_zombies.rs` (NEW, pure): `pub fn tunnel_zombie_groups(t: &SubwayTunnel) -> Vec<SubwayZombieGroup>` (the R46a struct, `world/src/metro/subway_zombies.rs`). One group per `zombieFractions` entry (3 groups): id `metro_tunnel_<tunnel id>_<n>`, n 1..3; position = `point_at_fraction(t, f)` at floor Y; yaw = along the path (toward the next mouth); `spawn_offsets` = 4 points across the bore (lateral -2.0, -0.7, +0.7, +2.0 at the group centre, along -1 m, +1 m), in the tunnel frame, `// new: DECISIONS 2026-11-28`.
- `world/src/metro/tunnel_loot_tests.rs`, `world/src/metro/tunnel_zombies_tests.rs` (NEW).
- `rotland/src/light_underground.rs` (ONLY the new function `underground_in_subway`, and its `use` of the 03 tunnel items; keep the file under ~150 lines). `rotland/src/light_underground_tests.rs` (ONLY new tests appended).
- `data/loot_tables.json` (ONLY the two new keys `metro_tunnel_service`, `metro_tunnel_wreck`, placed right after the `metro_subway_train` table). Do not edit other tables.
- `data/poi.json` (ONLY the six new entries: 3 per tunnel, ids `metro_tunnel_<tunnel>_<n>`; same shape as `metro_subway_hall_centre` at `data/poi.json:34`, with `"zombies": [1, 3]`, `"lot"` = `[6, 4]` (the room size is not used for placement; the code places the group), `"wakeHeightM": 3.0`, `"ignorePoiCap": true`, `"lootTable": ""`, and a `_why` string "Claude default 2026-11-28").

Not owned: the wiring (05), the flags (01), the models (02), the layout (03), the lead's shared files.

## Part A: loot (`tunnel_loot.rs`, `loot_tables.json`)
- Use the existing crate system: `LootSpot` (`world/src/loot.rs:12-24`) with `table: Some("metro_tunnel_service")` or `metro_tunnel_wreck`. Looted state is already saved (R46a: `save/src/systems/worldstate.rs:51`). No save key.
- Tables, same JSON shape as `metro_subway_hall` (`data/loot_tables.json:686`): `rolls`, `cash`, `entries` with `id`, `weight`, `count`.
  - `metro_tunnel_service` (a utility room): `rolls` [2, 3]; entries: `battery` 16, `bandage` 12, `canned_beans` 14, `water_bottle` 14, `pistol_ammo` 10 (count [6, 12]), `rope` or the closest existing item id (check `data/items.json`; say which), `torch` or the closest existing torch id.
  - `metro_tunnel_wreck` (a crushed train car): `rolls` [2, 3]; entries: `backpack` (the item id the other `metro_*` tables use for bags), `pistol_ammo`, `first_aid_kit` (rare, weight 4; check the id), `cash` scrap (use the table's `cash` block), `knife` or the closest melee id.
- Reuse existing ids only (grep `data/items.json` for each id). Write the list in Worker notes with the counts.
- Tests (`tunnel_loot_tests.rs`): 4 crates per tunnel (2 service, 2 wreck); ids unique across both tunnels; table names exist in `loot_tables.json` (parse it); every entry id exists in `data/items.json`; every position inside the tunnel's bore or room (`tunnel_contains_underground` true, or inside the room rect).

## Part B: sleeping tunnel zombies (`tunnel_zombies.rs`, `data/poi.json`)
- Use the POI zombie system (`game_zombie/src/poi_zombies/manager.rs:160-167`): wake only when flat distance is within the approach distance AND `|player.y - site.y| <= wakeHeightM` (3.0). The tunnel floor is the platform floor, so the street above (8 m up) never wakes them.
- `data/poi.json`: 6 entries, `zombies` [1, 3], `zombieModels` ["zombie_01", "zombie_02", "zombie_03"] (same as R46a; crawler looks are NOT used by default, owner question), `lootTable` "", `ignorePoiCap` true, `wakeHeightM` 3.0, `minFlatness` 0.9 and `chancePerChunk` 0.0 (as R46a: the group is placed by code, not by chance), `minDistanceFromSpawn` 0. Write a `_why` for each entry or one line at the top of the file if the file has such lines (check how R46a did it at `data/poi.json:34-42`).
- Tests (`tunnel_zombies_tests.rs`): 3 groups per tunnel; ids match the 6 POI ids in `data/poi.json` (parse the file in the test); each group's position is at the tunnel floor Y (within 0.01 m); every group's `spawn_offsets` has 4 points inside the bore (|lateral| <= 2.5); no group lies within 1 m of the wreck centre or inside the room.

## Part C: dark rule for tunnels (`light_underground.rs`)
- Add `pub fn underground_in_subway(stations: &[SubwayStation], tunnels: &[SubwayTunnel], p: Vec3) -> bool`: `is_underground(stations, p) || tunnels.iter().any(|t| tunnel_contains_underground(t, p))`. Keep `is_underground` unchanged.
- The dark values and `underground_lighting` stay as they are (`data/subway_dark.json` is NOT changed; the hint text stays).
- Tests (appended to `light_underground_tests.rs`): a point in a tunnel bore below the street is underground; the same XZ at the street height is not; a point 1 m outside a mouth is not; the existing station tests still pass.

## Numbers
- Rust: `// data: subway.json tunnels.<key>` for the crate counts, `// new: DECISIONS 2026-11-28` for the spawn offsets (4 points, `-2.0, -0.7, 0.7, 2.0` lateral, along +/-1.0).
- JSON: each new table and POI entry carries `_why` text or sits under a `_why` line; say which in Worker notes.

## Done when
`tools/gate.sh --task tasks/R46b-04-zombies-loot.md` ends `GATE: PASS`, with the new tests run. Fill `## Worker notes` with:
- Files changed.
- The `mod` lines for the lead: `world/src/metro/mod.rs` (`pub mod tunnel_loot; pub mod tunnel_zombies;` and the test mods).
- The loot item ids used and their counts; the POI ids added; the `_why` form used.
- Open questions (write, do not guess), e.g. whether a POI crawler look should be used.

## Worker notes

## Gate report
