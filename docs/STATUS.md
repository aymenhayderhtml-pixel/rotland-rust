# STATUS (read this first; keep it under ~80 lines)

Updated: 2026-11-28 by Claude (R45 merged).

## Where we are
- **v1.0 tagged. Now: v1.1 = New Halden**, a big dying city (2 km, towers to ~150 m, overgrown, about 6 km out). Plan: `docs/PLAN_1.1.md` (R38-R47). R38-R45 MERGED (see below). Next: R46 (see docs/PLAN_1.1.md).
- **New speed rule (2026-11-26): detail first, minimum 20 FPS** (slowest moments, whole game), not 30. No speed passes unless the owner asks.
- Version 0.1 = Godot parity in Rust, done (R0-R10). History: `docs/archive/RUST_QUEUE.md`.
- Working on **0.2**. This week: `docs/PLAN_0.2_PUSH.md` (6-day push). Earlier plan: `docs/PLAN_0.2.md`. Locked choices: `docs/DECISIONS.md`.
- Open Godot gaps (short list): `docs/PARITY_OPEN.md`. Worker mistakes: `docs/JESTER.md`.

## Latest numbers (R30.5, release, 30 s per scene, `tools/perf_scenes.sh`, 2026-11-25)
avg FPS (worst 1%): camp 151 (78), forest 103 (55), city 108 (53), night 156 (89), zombie fight 121 (52). Details: `docs/PERFORMANCE.md`.
Build after a 1-line change: ~2 s (was 4.4 s), test build 28 s (was 56 s): `docs/BUILD_SPEED.md`. Owner build: `cargo build --profile play` writes `target/play/rotland` directly (~45 s). `--profile dist` = full-speed release.
Crates since R30.5: `game` is a facade over `game_core`, `game_zombie`, `game_camp`, `game_player`, `game_world`; UI moved to `rotland_ui`.

## Older numbers (release, plugged in, 2026-11-21)
Camp: avg 114 FPS, worst 1% 68. Ashford core (`--at=-384,1792`, seed 42, 18 zombies): avg 90, p99 15 ms, worst 1% 49-55; 211k tris (budget 228k), 159k shadow tris (over the 121k budget, FPS still fine), 56 draw calls.
60 FPS triangle limit (bench): 380k-700k (`data/budgets.json`, `docs/BUDGETS.md`).

## Now: 0.2 push (docs/PLAN_0.2_PUSH.md), day 1 done 2026-11-21 (owner out of tokens; resume when told "continue")
- MERGED in main: R16 foundations (camp upgrades core, build-mode core, weapons + projectiles, hordes + director + special zombie data, lake layout, water renderer, LOD fade, big map shows Ashford, HUD polish), R16-N1 Neon menus, R17 models (camp walls/gates, towers/workshop/doctor/mechanic, weapons + icons, brute/screamer/crawler, base parts + furniture, lake buildings/props), lake in the world, HUD wiring. 648 tests pass. 178 models baked.
- R18 (all 9) MERGED 2026-11-21 evening ("merge now"): 720 tests pass, 178 models baked. Quick checks: horde test 121 FPS avg / 79 worst 1% at the camp (quiet).
- Stutter (2026-11-22): CAUSE FOUND + FIXED: zombie flow field rebuild took 10-15 ms every 0.5 s; now 0.1 ms still / 2.5 ms walking (archive/STUTTER.md). Spike log now splits own work vs gap. Remaining slow frames are GPU-bound (`surface acquire`); re-measure quiet.
- R19 (2026-11-22, all 9 MERGED): camp board layout (Claude fixed sideways card text), build mode panel/tint + base saved (state in PlaySide, raw-pointer global removed), camp upgrade models placed (`--camp-levels=W,G,K,T`), guild tab wired by Claude (`--camp-screen=guild`, actions, save `extra["guild"]`, kill + morning hooks), HUD horde/special/camp-attack/wave warnings, lake: docks above water + shore-following watertight water mesh, lake on big map + minimap, z-fight cleanup (city buildings ~99% less; camp models OK). 760 tests pass. FPS: Ashford core avg 75 / worst 1% 40, camp 111 / 72.
- White line + water over the player FIXED (Claude): lit pass discarded depth, the water pass read garbage depth; now stored.
- R20 (2026-11-22, all 9 MERGED): owner issues 001-008 (docs/ISSUES.md) fixed except 003 tower colliders (settlement.py has unsaved work); hotbar now decides the hand item; z-fight: boathouse, house_small, barn, cabin, gas_station, fish_shack and all props under 0.05 m2. 773 tests pass. Owner binary: target/play/rotland.
- R21-R25 (2026-11-23, Neon writes, Haiku wires): fishing + swim hands, zombies attack built parts (`data/siege.json`), teammates follow/guard/fight and are down until morning (`data/companions.json`), guild deliver/explore/clear + tracker, brute charge/screamer call/crawler lunge (`data/special_zombies.json`). 849 tests pass. NOT yet play-tested by the owner: siege hits, hand-in click, special zombie moves, followers beside the player. Known: "Task ready" notice overlaps the "IN CAMP" label; `game/src/zombie/specials.rs` is 531 lines (split it).
- Small leftovers: tire_pile tyres look like solid discs (6 cm black hole); ladder prompt and car health not yet seen in a screenshot.
- NEXT round: guild fetch ("deliver") and explore tasks have no hooks yet; recruits in the 3D world.
- Z-fighting flicker: apartment fixed (window details now 2 cm out of the wall). CHECK the other 7 city buildings + camp/lake buildings for details flush with walls (office glass bands, police stripes, hospital stripes, shop signs...).
- Seen in screenshots, TO FIX next: camp board screen layout broken (cards far too big, cut off at 1920x986: `--camp-screen=upgrades`); build mode shows the ghost floor but no part/cost panel and no green/red tint (`--build-test`); build mode keeps state in globals (move into app state + save); base parts not saved yet; camp upgrade models not placed in the camp yet (call `world::camp_upgrade_props` when levels change); guild has no UI/NPC yet (logic only); HUD events for hordes/camp attack not hooked.
- Known: water drawn as 8 m strips over the lake only (beach now dry), BUT docks sit at ground height under the water (dock y must be water_level + ~0.4, in `world/src/lake/place.rs`), the shore edge is blocky (8 m strips), and a thin white line shows across the screen at `--at=470,-1420` (probably a water strip edge seen from far; check); crawler pose wrong (R18-07); FPS worries: city core worst 1% 21, lake 17 under heavy load (R18-08 + a quiet re-measure first thing).
- Tools fixed today: gate scope reads `Files:` from main; `tools/claim_target.sh` rebuilds our crates every gate (shared target mixed worktrees); gate never deadlocks inside an outer flock.
- Seed 42 places: city core (-384, 1792), lake first dock (528, -1478). Dev panel: City core / City entry / Camp road / Lake teleports.

- Animation plan done. Downed/revive not started (owner decision).

- Older round rows: `docs/archive/STATUS_HISTORY.md`.
- 2026-11-27: R43 MERGED (Hydrogen lead): climbing. 5 climbable towers (2 Midtown, 2 Core, the tallest landmark) with concrete stairwells (`tw_stair_*`, floor digits, ROOF sign, jammed doors), stop-off floors (office/flat/camp interiors, `data/climb_floors.json`, loot `metro_tower_*`, zombies wake only on their floor: `wakeHeightM`), roof hatch ladder, plank bridges + ladders between roofs (`world/src/metro/rooftops.rs`), 8 brick fire escapes that work (`fire_escapes.rs`), the radio on the mast (`data/radio.json`, `game_world/src/radio.rs`, `rotland/src/metro_radio.rs`, crate unlock, save in `systems.extra["metro_radio"]`). Flags `--metro=climb|climb_stairs|climb_floor|climb_roof|roof_planks|fire_escape|radio`; map labels Radio Mast/Stairs. 598 models (pack 109 MB), 1527 tests. FPS metro 67.9 avg (1% low 31.9). Leftovers: lobby desk stands in front of the stair door; `--metro=fire_escape` camera view is poor; radio "Only static now." after reload only unit-tested; climb.rs 521 / rooftops.rs 368 lines.

- 2026-11-27: R43.5 clean-up (Claude + 3 Haiku helpers): lobby desk moved off the stair door on climb towers (`metro.json climb.lobbyDesk`), herds walk as a loose column (`herds.columnPerZombieM`), `--metro=fire_escape` pose now faces the escape, radio "Only static now." proven after reload (`--save-at=3` then `--load=1`), split test_flags.rs / shooting.rs / play.rs / props.rs into folders (all under ~260 lines). 1527 tests. FPS metro 69.3 avg (1% low 31.2). Note: after merging helper worktrees, a stale build can fail; `touch` the changed file and rebuild.

- 2026-11-28: R44 MERGED (first all-Haiku round: Haiku wrote the task files, 4+2+1 Haiku workers, Claude reviewed): rooftop safe house on the brick fire-escape tower nearest the centre (tarp shack, bed = save + skip to 07:00, chest = the bank storage, rope ladder pulled up/down = coil or segments + rail), fast travel camp <-> safe house (3 game hours, no item cost, blocked while chased; `data/safe_house.json`, `game_world/src/safe_house.rs`, `rotland/src/safe_house_*.rs`), rooftop survivor camp with green smoke + animated survivors + a trader (`data/rooftop_trader.json`), 3 floor rescues (`game_camp/src/rescue_floor.rs`), map labels Safe House / Rooftop Camp. Flags `--metro=safehouse|safehouse_claimed|safehouse_bed|safehouse_street|safehouse_edge|rooftop_camp|rooftop_trader|rescue_floor`, `--travel=`, `--hold-e` now one press. Evac tent banner fixed. 608 models, 1579 tests. FPS metro 47 avg (1% low 21): dropped from 69, cause not looked at yet.

- 2026-11-28: R45 MERGED (all-Haiku round, Claude reviewed): wild park on the reserved 3x3 plot (`data/park.json`, `world/src/metro/park*.rs`: forest scatter, winding slab walkways, pond + reeds, dry fountain, bandstand, playground, statue, cafe kiosk; inner streets overgrown with a clear lane; danger `spawning.json metro.parkCalm`, ~1/3 of street) and a stadium (`data/stadium.json`, `stadium.rs`: stands, floodlights, 4 gates, pitch relief camp, loot `metro_stadium`, no biome trees inside + 10 m apron) with a 30-zombie horde (`data/stadium_horde.json`, `game_zombie/src/stadium_horde.rs`, `rotland/src/stadium_horde_play.rs`): inside by day (Idle), out roaming the avenues at night (`roamRadiusM`), back at dawn. Flags `--metro=park|park_pond|stadium|stadium_in|stadium_night`; map labels Park (rides the frame edge when off-view) / Stadium. 620 models, 1631 tests. FPS metro 64.8 avg.

## Next
1. R46a subway stations (docs/PLAN_1.1.md; R46 is split into R46a stations + R46b tunnels), plus an old-save-loads test. Then R46b, R47 polish + owner play test. Leftovers: long files (camp.rs 717, frame_world/frame_ui/render_frame ~650, climb.rs 521) as a cheap Haiku split job. FPS: owner runs `tools/owner_fps.sh`.

## How rounds run (since 2026-11-28 weekly review)
- `round` skill (`.claude/skills/round/SKILL.md`): Sonnet leads rounds (medium thinking), Opus for weekly review / big plans / hard bugs (high), Haiku helpers do the reading and the work. One new session per round; the skill ends with the next model + thinking.
- Tools: `tools/pic_sheet.py` (many pictures -> one sheet), `tools/merge_wave.sh merge|check|clean`, `tools/gate.sh [--quick]`, `tools/seed_target.sh` (each worktree has its own target/, seeded by hard links: first build ~2 min, then ~7 s), `tools/owner_fps.sh` (the owner's real FPS check, logged in `docs/OWNER_FPS.md`; helper FPS is a rough guide). World tests 43 s -> 10 s (shared city fixtures).
- Hydrogen, DeepSeek and Neon are no longer used.

## Open questions for the owner
- Final game name.

