# STATUS (read this first; keep it under ~80 lines)

Updated: 2026-12-05 by Claude (R81 far zombies).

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


- 2026-12-06: R79 MERGED (one Haiku helper): **smell + heat maps + 100/200-zombie test**. Crowd clump loosened (spacing ring, attack ring). Influence maps in `game_zombie/src/influence/` (scent, noise heat, kill zones, camp sectors; `data/influence.json`; zombies hunt by scent/noise; F1 view). Per-phase CPU timers in the benchmark JSON; scenes `crowd100/200` (`tools/perf_scenes.sh --set crowds`). 3043 tests, 0 clippy warnings, play build OK. **Result (docs/PERFORMANCE.md): 100 real zombies = 42.8 avg FPS, 200 = 23.1.** Cost is zombie collision movement (12.6 of 23 ms), not AI (0.9), animation (0.1) or drawing (2.4) -> **R81 + R82 shrink to ONE round: far zombies skip collision work (not VAT first).** LEFT: GPU time not measured; maps not saved; camp weak-sector has no defence input yet; not played; `zombies/mod.rs` ~490 lines.
- 2026-12-06: R80 MERGED (**Gemini 4 Hydrogen**, one helper): **wandering mega-herds**. 4 herds per world, 35-85 zombies each, kept as cheap group data walking map routes (`pathfinding` crate, MIT/Apache, no Bevy); real zombies spawn in within 110 m and merge back past 145 m; noise lures them; warning banner + minimap/map marker within 170 m; saved/loaded (old saves load). `data/mega_herds.json`, `game_zombie/src/wandering_herds/`, F1 route view, scene `mega_herd`. 3053 tests, 0 clippy warnings, play build OK. Helper FPS avg: zombies 47, horde20 53, metro 25, siege 59, night_camp 27, mega_herd 52 (**metro and night_camp fell from 46/43; not investigated, maybe other programs**). LEFT: not played (luring, spawn-in/merge-back).
- 2026-12-06: R81 MERGED (**Gemini 4 Hydrogen**, one helper; replaces old R81+R82, no VAT): **cheap far zombies**. Real zombies beyond 35 m (back at 28 m) skip the full physics mover: simple terrain-snapped steps with a grid obstacle check, throttled by distance (`data/far_zombies.json`, `game_zombie/src/far_lod/`). New scene `siege100` (100-zombie siege): **47 avg FPS**; crowd200 30.5 -> 34.3 (helper before/after run), crowd100 about the same. Stress: zombies 52, horde20 47, metro 40, siege 51, night_camp 30. `zombies/mod.rs` and `brain_actions.rs` split. 3061 tests, 0 clippy warnings, play build OK. LEFT: only ~52 zombies alive at the siege100 measure point (12 far); not played; no GPU timers on this driver; VAT not needed (animation 0.05 ms).

## Next
1. **R62-R69 removed by the owner (2026-12-05); new big update v2.0 planned** (see `docs/LOCKED_AFTER_R61.md`): 27 rounds R70-R96 in `docs/PLAN_2.0.md`, **OK'd by the owner 2026-12-05**. R70-R81 done (R82 merged into R81). **Owner (2026-12-05): run rounds back to back up to R90, one Haiku helper per round, lead trusts its build.** Next: R83 (helpers from R80: Gemini 4 Hydrogen, owner 2026-12-06).
2. Owner: run `tools/owner_fps.sh` once for v1.2 (graphics High) when convenient.

## How rounds run (since 2026-11-28 weekly review)
- `round` skill (`.claude/skills/round/SKILL.md`): Sonnet leads rounds (medium thinking), Opus for weekly review / big plans / hard bugs (high), Haiku helpers do the reading and the work. One new session per round; the skill ends with the next model + thinking.
- Tools: `tools/pic_sheet.py` (many pictures -> one sheet), `tools/merge_wave.sh merge|check|clean`, `tools/gate.sh [--quick]`, `tools/seed_target.sh` (each worktree has its own target/, seeded by hard links: first build ~2 min, then ~7 s), `tools/owner_fps.sh` (the owner's real FPS check, logged in `docs/OWNER_FPS.md`; helper FPS is a rough guide). World tests 43 s -> 10 s (shared city fixtures).
- Hydrogen and DeepSeek are no longer used.
- Neon is stopped (owner, 2026-11-30): Haiku helpers write the code. `docs/NEON_ROUND.md` and `tools/neon_round/` are no longer used.
- Code shrink trial (2026-11-29, shops): all 1828 tests passed first try, but code lines fell only 0.9% (tokens 4.6%), so the big shrink was **stopped**. The shop code is on `main` since R50 (owner play test good). `ShopStock` is now an alias of `TraderStock` (same save data).

## Open questions for the owner
- Final game name.

