# STATUS (read this first; keep it under ~80 lines)

Updated: 2026-12-06 by Claude (R96 polish, v2.0 tagged).

## Where we are
- **v1.1 tagged (New Halden, R38-R47). v1.2 tagged = boats + horse**, R49-R54.
- **v1.3** (R55-R61) ends at R61; R62-R69 removed. **Next: v2.0 big update**, `docs/PLAN_2.0.md`.
- **New speed rule (2026-11-26): detail first, minimum 20 FPS** (average of the changed scene), not 30. No speed passes unless the owner asks.
- Weekly reviews: `docs/WEEKLY_REVIEW.md` (Week 3, 2026-12-03: v1.3 plan).
- Version 0.1 = Godot parity in Rust, done (R0-R10). History: git (tag `v1.0`).
- Locked choices: `docs/DECISIONS.md`.
- Open Godot gaps (short list): `docs/PARITY_OPEN.md`. Worker mistakes: `docs/JESTER.md`.

## Latest numbers (R30.5, release, 30 s per scene, `tools/perf_scenes.sh`, 2026-11-25)
avg FPS (worst 1%): camp 151 (78), forest 103 (55), city 108 (53), night 156 (89), zombie fight 121 (52). Details: `docs/PERFORMANCE.md`.
Build after a 1-line change: ~2 s (was 4.4 s), test build 28 s (was 56 s): `docs/BUILD_SPEED.md`. Owner build: `cargo build --profile play` writes `target/play/rotland` directly (~45 s). `--profile dist` = full-speed release.
Crates since R30.5: `game` is a facade over `game_core`, `game_zombie`, `game_camp`, `game_player`, `game_world`; UI moved to `rotland_ui`.

## Round rows (last 3)
- 2026-12-06: R96 MERGED (one Haiku helper): **polish + v2.0 tag**. 12 long files split into small modules with no behaviour change (engine app + water, humanoid motion + foot IK, physics world, herds manager, metro climb, start_world, metro_flags, combat frame, test flag apply, horse run). Old plans (v0.2-v1.3), finished round task files, the Neon tools and old audits removed (still in git history). README updated for v2.0. 3261 tests, 0 clippy warnings, play build OK. **v2.0 tagged and released on GitHub** at the owner's request. LEFT: `rotland/src/app/render_frame.rs` (625 lines) not split (one big function; needs a careful rewrite); gate number check flags some old lines.
- 2026-12-06: R95 MERGED (one Haiku helper + one fix-pass helper): **living world**. Caravans carry food from towns above target to towns below (`data/living_world.json`, `economy/caravan.rs`); towns make and eat food daily (copied from `data/day_sim.json`). Town threat rises 0.01 a day, a caravan visit lowers it 0.05; at 1.0 the town is overrun for good (`data/town_threat.json`, `economy/town_threat.rs`). An overrun trader is closed (buy and sell refuse, shop says "Overrun"). State saved under `livingWorld`; old saves load fresh. The 30-day simulator now also runs caravans and threat. R94 sim tests were never registered before; now they run. 3261 tests, 0 clippy warnings, play build OK. LEFT: not played; only one trader (halden) so only halden can fall in the live game; selling to a trader still does not move prices.
- Older round rows: `docs/archive/STATUS_HISTORY.md`.
- 2026-12-06: R94 MERGED (one Haiku helper): **changing prices + day simulator**. Trader buy and sell prices follow stock (low stock = dearer, overstock = cheaper), bounds and sensitivity in `data/economy.json` `supplyDemand`; food is not refilled daily (starvation can happen). 30-day seeded simulator (`data/day_sim.json`, `game_camp/src/economy/day_sim.rs`) checks money, stock, prices, starvation and crashes. 3234 tests, 0 clippy warnings, play build OK. LEFT: not played; selling to the trader does NOT move prices yet (owner question below); per-town trade waits for R95 (one camp trader today).
- 2026-12-06: R90 MERGED (one Gemini 4 Hydrogen helper): **path finding**. Walkable-map (navmesh, `rerecast` + `landmass`, no Bevy) built from the real colliders in 24 m tiles, rebuilt in a background thread when things change. Dogs, squad companions and blocked camp survivors follow paths through town doors (closed doors open on approach; boarded ones block), around walls and trees; zombies keep flow fields. F1 box: navmesh + path lines (`--f1-view=nav`). `data/navigation.json`, `game_core/src/nav/`, scenes `nav_dog_door`, `nav_town`. 3213 tests, 0 clippy warnings, play build OK. Helper FPS avg: zombies 56, horde20 65, siege 68, night_camp 39, crowd100 51, crowd200 37, live town 80. Golden pictures unchanged. LEFT: not played; no bridges test; no water/stairs tests; gate scope check lists the 3 untouched .commandcode/model paths.
- 2026-12-06: R91 MERGED (Gemini 4 Hydrogen): **smart companions + context lines**. S7 tactical AI via utility scoring + `bonsai-bt` 0.14 (MIT, zero Bevy): cover (raycast obstacle search), medkit heal, magazine/reserve reload, low-HP retreat, protect-player, and ranged fire (`data/companion_ai.json`, `game_camp/src/guild/companion/`). S8 Elan Ruskin dynamic dialog rule matcher (`data/companion_lines.json`, `lines.rs`): specificity scoring + per-rule/speaker cooldowns driving floating 3D speech bubbles (`"Low on ammo!"`, `"Brute coming!"`, `"Cover me, reloading!"`, etc.) in `rotland`. 3221 tests (8 new in `smart_companions_tests`), 0 clippy warnings, play build OK. LEFT: not played; gate scope check lists the 3 untouched .commandcode/model paths.
- 2026-12-06: R92 MERGED (Gemini 4 Hydrogen): **furnished houses A**. 19 CC0 Kenney Furniture Kit 2.0 `.glb` models (`kenney_furn_*.glb` in `assets/models/kenney/`, `LICENSES.txt`, checked on model sheets) baked into `assets/models.pack`; old blocky solids removed from `house_small`, `cabin`, `adobe_house`. `data/house_interiors.json` + `world/src/house_interiors.rs` furnish all 3 house types across wild POIs, city, lake village, island, and towns, with AABB colliders (not rugs) in `rotland/src/streaming_metro.rs` and searchable interior `LootSpot`s (`house` table) in `house_small` and `adobe_house` (`cabin` keeps `cabin_crates`). Scenes `house_small_inside`, `cabin_inside`. 3224 tests, 0 clippy warnings, play build OK. LEFT: not played; `house_small` terrain still pokes up slightly on one corner (no flat pad yet).
- 2026-12-06: R93 MERGED (Haiku helper): **furnished houses B + animals**. Log cabin, stilt shack, motel, ranger station furnished (Kenney models, `data/house_interiors.json`). Deer flee from live zombies (20 m), crows startle from zombies (15 m), new wolf packs of 3-4 (`data/animals.json`, `game_world/src/animals/zombie_sense.rs`, `clip_alias.rs`), setup key `wild_spawn`. 3234 tests, 0 clippy warnings, play build OK. Helper FPS avg: wolf_pack 49.5, animals_flee_zombies 53. LEFT: not played; wolves reuse `dog_dark` (no charge/attack clips, mapped to run/idle: a real wolf model is better); crows not in the flee scene; motel/stilt picture framing rough.

## Next
1. **v2.0 done and tagged.** Next: owner plays v2.0 and reports problems with the `report-issue` skill; then a weekly review (Opus) picks the next plan.
2. Owner: run `tools/owner_fps.sh` once for v1.2 (graphics High) when convenient.

## How rounds run (since 2026-11-28 weekly review)
- `round` skill (`.claude/skills/round/SKILL.md`): Sonnet leads rounds (medium thinking), Opus for weekly review / big plans / hard bugs (high), Haiku helpers do the reading and the work. One new session per round; the skill ends with the next model + thinking.
- Tools: `tools/pic_sheet.py` (many pictures -> one sheet), `tools/merge_wave.sh merge|check|clean`, `tools/gate.sh [--quick]`, `tools/seed_target.sh` (each worktree has its own target/, seeded by hard links: first build ~2 min, then ~7 s), `tools/owner_fps.sh` (the owner's real FPS check, logged in `docs/OWNER_FPS.md`; helper FPS is a rough guide). World tests 43 s -> 10 s (shared city fixtures).
- Hydrogen and DeepSeek are no longer used.
- Neon is stopped (owner, 2026-11-30): Haiku helpers write the code. Its docs and tools were removed at v2.0.
- Code shrink trial (2026-11-29, shops): all 1828 tests passed first try, but code lines fell only 0.9% (tokens 4.6%), so the big shrink was **stopped**. The shop code is on `main` since R50 (owner play test good). `ShopStock` is now an alias of `TraderStock` (same save data).

## Open questions for the owner
- Final game name.
- Does selling to the trader lower its prices? (R94 default: no, not wired yet; one-line switch in `rotland/src/camp/actions.rs` line 15.)

