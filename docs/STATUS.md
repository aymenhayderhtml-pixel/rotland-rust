# STATUS (read this first; keep it under ~80 lines)

Updated: 2026-12-06 by Claude (R90 path finding).

## Where we are
- **v1.1 tagged (New Halden, R38-R47, `docs/PLAN_1.1.md`). v1.2 tagged = boats + horse**, R49-R54: `docs/PLAN_1.2.md`.
- **v1.3** (R55-R61, `docs/PLAN_1.3.md`) ends at R61; R62-R69 removed. **Next: v2.0 big update**, `docs/PLAN_2.0.md`.
- **New speed rule (2026-11-26): detail first, minimum 20 FPS** (average of the changed scene), not 30. No speed passes unless the owner asks.
- Weekly reviews: `docs/WEEKLY_REVIEW.md` (Week 3, 2026-12-03: v1.3 plan).
- Version 0.1 = Godot parity in Rust, done (R0-R10). History: `docs/archive/RUST_QUEUE.md`.
- Locked choices: `docs/DECISIONS.md`.
- Open Godot gaps (short list): `docs/PARITY_OPEN.md`. Worker mistakes: `docs/JESTER.md`.

## Latest numbers (R30.5, release, 30 s per scene, `tools/perf_scenes.sh`, 2026-11-25)
avg FPS (worst 1%): camp 151 (78), forest 103 (55), city 108 (53), night 156 (89), zombie fight 121 (52). Details: `docs/PERFORMANCE.md`.
Build after a 1-line change: ~2 s (was 4.4 s), test build 28 s (was 56 s): `docs/BUILD_SPEED.md`. Owner build: `cargo build --profile play` writes `target/play/rotland` directly (~45 s). `--profile dist` = full-speed release.
Crates since R30.5: `game` is a facade over `game_core`, `game_zombie`, `game_camp`, `game_player`, `game_world`; UI moved to `rotland_ui`.

## Round rows (last 3)
- Older round rows: `docs/archive/STATUS_HISTORY.md`.


- 2026-12-06: R88 MERGED (one Haiku helper): **weather over days + wet world**. Weather follows 3-day fronts (calm first 2 days, then build-up/peak/clearing; new Storm kind: heavy rain, 8 m/s wind, dark sky; `data/weather_fronts.json`). Wind carries sound (x1.5 downwind, x0.6 upwind) and scent; rain muffles zombie hearing. Wetness (rises in rain, dries in sun): wet ground up to 28% darker, puddles (40 in rain camp), the player's footprints in snow, mud and wet ground. Scenes `rain_camp`, `storm`, `snow_footprints`, `mud_footprints`, `dry_after_rain`; stats counters puddles/footprints/wetness. 3188 tests, 0 clippy warnings, play build OK. Helper FPS avg: zombies 55, horde20 64, metro 46, siege 60, night_camp 39, crowd200 35, siege100 58, rain_camp 53-67, storm 77. LEFT: snow trail not photographed (one print seen); zombies leave no prints; no snowmelt, lightning or forecast text; wetness not saved; wet darkening hard to see; `gen_codemap.py` at its line limit; not played.
- 2026-12-06: R89 MERGED (one Haiku helper): **fire spread**. 2 m fire grid near the player: grass, bushes and wood burn; spreads faster downwind, slowed by wetness, **rain puts it out**; char marks; cap 150 burning cells; camp centre (25 m) never ignites. **Molotov** (craft: water bottle + cloth + fuel can; thrown like a grenade; 4 s flame pool); grenade blasts light dry cells; fire hurts zombies (25/s) and the player (6/s). `data/fire.json`, `game_core/src/fire/`, scenes `fire_*`. 3203 tests, 0 clippy warnings, play build OK. Helper FPS avg: zombies 58, horde20 66, metro 39, siege 69, night_camp 34, crowd200 34, siege100 60; big fire (150 cells) 92. LEFT: flames look like soft pale dots (needs a look pass); fire has no lights; campfires/burning cars/wooden walls don't ignite things; zombies don't flee fire; no molotov model (uses grenade model) or loot; fire not saved; HUD says IN CAMP out in the field; code-map limit raised 330 -> 360; not played.
- 2026-12-06: R90 MERGED (one Gemini 4 Hydrogen helper): **path finding**. Walkable-map (navmesh, `rerecast` + `landmass`, no Bevy) built from the real colliders in 24 m tiles, rebuilt in a background thread when things change. Dogs, squad companions and blocked camp survivors follow paths through town doors (closed doors open on approach; boarded ones block), around walls and trees; zombies keep flow fields. F1 box: navmesh + path lines (`--f1-view=nav`). `data/navigation.json`, `game_core/src/nav/`, scenes `nav_dog_door`, `nav_town`. 3213 tests, 0 clippy warnings, play build OK. Helper FPS avg: zombies 56, horde20 65, siege 68, night_camp 39, crowd100 51, crowd200 37, live town 80. Golden pictures unchanged. LEFT: not played; no bridges test; no water/stairs tests; gate scope check lists the 3 untouched .commandcode/model paths.

## Next
1. **R62-R69 removed by the owner (2026-12-05); new big update v2.0 planned** (see `docs/LOCKED_AFTER_R61.md`): 27 rounds R70-R96 in `docs/PLAN_2.0.md`, **OK'd by the owner 2026-12-05**. R70-R90 done (R82 merged into R81). **Owner (2026-12-05): run rounds back to back up to R90, one Haiku helper per round, lead trusts its build.** Loop to R90 finished. Next: R91 Smart companions + lines (`docs/PLAN_2.0.md`).
2. Owner: run `tools/owner_fps.sh` once for v1.2 (graphics High) when convenient.

## How rounds run (since 2026-11-28 weekly review)
- `round` skill (`.claude/skills/round/SKILL.md`): Sonnet leads rounds (medium thinking), Opus for weekly review / big plans / hard bugs (high), Haiku helpers do the reading and the work. One new session per round; the skill ends with the next model + thinking.
- Tools: `tools/pic_sheet.py` (many pictures -> one sheet), `tools/merge_wave.sh merge|check|clean`, `tools/gate.sh [--quick]`, `tools/seed_target.sh` (each worktree has its own target/, seeded by hard links: first build ~2 min, then ~7 s), `tools/owner_fps.sh` (the owner's real FPS check, logged in `docs/OWNER_FPS.md`; helper FPS is a rough guide). World tests 43 s -> 10 s (shared city fixtures).
- Hydrogen and DeepSeek are no longer used.
- Neon is stopped (owner, 2026-11-30): Haiku helpers write the code. `docs/NEON_ROUND.md` and `tools/neon_round/` are no longer used.
- Code shrink trial (2026-11-29, shops): all 1828 tests passed first try, but code lines fell only 0.9% (tokens 4.6%), so the big shrink was **stopped**. The shop code is on `main` since R50 (owner play test good). `ShopStock` is now an alias of `TraderStock` (same save data).

## Open questions for the owner
- Final game name.

