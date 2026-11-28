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

Files changed (new): `world/src/metro/tunnel_loot.rs`, `world/src/metro/tunnel_loot_tests.rs`, `world/src/metro/tunnel_zombies.rs`, `world/src/metro/tunnel_zombies_tests.rs`. Changed: `rotland/src/light_underground.rs` (new `underground_in_subway` + one `use`, `#[allow(dead_code)]` until 05 calls it), `rotland/src/light_underground_tests.rs` (2 tests appended), `data/loot_tables.json` (`metro_tunnel_service`, `metro_tunnel_wreck` after `metro_subway_train`), `data/poi.json` (6 entries after `metro_subway_train_east`).

Names as merged 03 (used): `SubwayTunnel`, `TunnelDoor`, `TunnelWreck`, `tunnel_contains_underground`, `point_at_fraction`, `subway_tunnels`, `in_room` (pub(crate)), `locate`/`runs`/`world` (tunnel_path, pub(crate)), `tunnel_length_m`, `tests::built()` (test only). `room_centre` / `street_y` as merged.

mod lines for the lead (`world/src/metro/mod.rs`; I added them for the gate and REVERTED them, so mod.rs is unchanged in this commit):
```
pub mod tunnel_loot;
pub mod tunnel_zombies;
#[cfg(test)]
mod tunnel_loot_tests;
#[cfg(test)]
mod tunnel_zombies_tests;
```
Put the two `pub mod` lines after `pub mod tunnel_props;`, the test mods after `mod tunnel_walk_tests;`.

Loot item ids (checked against `data/items.json`; `rope`, `torch`, `backpack`, `first_aid_kit` do NOT exist, so stand-ins are used):
- `metro_tunnel_service` (rolls 2-3, cash 0.3 / 5-20): battery 16 [1,2], bandage 12 [1,2], canned_beans 14 [1,2], water_bottle 14 [1,2], pistol_ammo 10 [6,12], scrap_metal 10 [1,3] (stands in for rope), flashlight 6 [1,1] (stands in for torch).
- `metro_tunnel_wreck` (rolls 2-3, cash 0.4 / 10-30): pistol_ammo 12 [6,12], army_ration 14 [1,2], water_bottle 12 [1,2], knife 8 [1,1], crowbar 8 [1,1], medkit 4 [1,1] (stands in for first_aid_kit), scrap_metal 10 [1,3]. No bag entry: no bag item id exists in items.json (`backpack_small` is only in backpack.json).
- Crates per tunnel: 2 service, 2 wreck (from `tunnels.crateCounts`). Ids `tunnel_<tunnel>_service_<n>`, `tunnel_<tunnel>_wreck_<n>`.

POI ids added: `metro_tunnel_centre_west_1..3`, `metro_tunnel_centre_east_1..3` (`zombies` [1,3], `zombieModels` zombie_01/02/03, `wakeHeightM` 3.0, `ignorePoiCap` true, `lootTable` "", `_why` line "Claude default 2026-11-28 (R46b-04)"). The `_why` key sits inside the POI entry; the loot tables also carry a `_why` key inside each table object (no `_why` convention existed in loot_tables.json before; check the loader ignores it, the tests parse it).

Zombie groups: 3 per tunnel at `zombieFractions`; group yaw = `facing_yaw(position, 1 m ahead)` (Godot forward convention, same as station yaw). Spawn offsets are in the TUNNEL frame: x = along the path, z = lateral (+ walkway side), points `(-1,-2), (1,-0.7), (-1,0.7), (1,2)` (the common said "lateral -2.0, -0.7, +0.7, +2.0 with along -1 m, +1 m"; I alternated along per point; say if you want another layout).

Open questions / for 05:
- The offsets are tunnel-frame (x forward). The consumer must rotate them by the group yaw the same way it does for the station groups; check it in the 05 wiring. If the station rotation is the other convention (`yaw_for_dir`, model +X onto dir), the along/lateral axes swap.
- Crawler looks not used (owner question still open).
- Wreck crates sit at `floor + car_height_m` on the walkway-side half of the car body (lateral `-bore/2 + wreckWidth/2`), not tilted.
- `underground_in_subway` is `#[allow(dead_code)]` until 05 calls it.
- Gate scope: the only scope complaint is `world/src/metro/mod.rs`, because the gate needed the mod lines above. The lead adds them on main.
- Gate run: clippy PASS, test PASS (1721), numbers PASS, unused PASS; the scope line is the mod.rs item above. Tunnel tests (30 named `tunnel*`) all pass.

## Gate report
- date: 2026-11-28
- base: main
- files changed (10): data/loot_tables.json, data/poi.json, rotland/src/light_underground.rs, rotland/src/light_underground_tests.rs, tasks/R46b-04-zombies-loot.md, world/src/metro/mod.rs, world/src/metro/tunnel_loot.rs, world/src/metro/tunnel_loot_tests.rs, world/src/metro/tunnel_zombies.rs, world/src/metro/tunnel_zombies_tests.rs
- tests passed: 1721
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
