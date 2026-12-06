# STATUS (read this first; keep it under ~80 lines)

Updated: 2026-12-05 by Claude (R78 horde basics).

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


- 2026-12-05: R76 MERGED (one Haiku helper): **small lights**. Up to 32 point lights (Low 16 / Medium 24 / High 32): campfires, street lamps (30% broken), burning wrecks; night only (`data/lamps.json`). F1 light-radius rings. New golden `night_camp`. 2994 tests, 0 clippy warnings, play build OK. Helper FPS avg (other programs open): zombies 54, horde20 59, metro 41, siege 66, night_camp 52. LEFT: torches (no model yet, goes into R77); burning wreck, muzzle flash and F1 rings not seen; `lit.rs` ~510 lines.
- 2026-12-05: R77 MERGED (one Haiku helper): **denser forest, first free props, torches**. Kenney Nature Kit (CC0, 14 small models); forest extras in `data/scatter_clutter.json` (`scatter.json` kept for Godot parity); props were already instanced. Two torches by each lit camp fire. `lit.rs` split. Golden updated. 2996 tests, 0 clippy warnings, play build OK. Helper FPS avg (other programs open): zombies 62, horde20 70, metro 46, siege 71, night_camp 44. LEFT: city not denser; Low preset gets same density; Kenney colours differ a bit; torch flame is a plain cone; `kenney_campfire_stones` unused; big Kenney grass may not sway; one city golden run failed once, not repeated.
- 2026-12-06: R78 MERGED (one Haiku helper): **horde basics**. Zombies keep their own animation phase and a small speed variation (0.88-1.12); director pressure from kills, noise, nearby zombies and night (spawn x1.0-1.4; `data/director.json`); crowd spread with `dodgy_2d` (MIT/Apache, no Bevy); smooth speed/turn steering; F1 views (colliders, flow arrows, near/far colours). Golden: zombie_fight, forest, city re-updated (small). 3019 tests, 0 clippy warnings, play build OK. Helper FPS avg: zombies 53, horde20 63, metro 46, siege 71, night_camp 42. LEFT: **crowd spread is weak** (pictures still show a clump around the player; fix in R79); neighbours treated as standing still; noise is a count not loudness; F1 views not seen live; steering feel not played.

## Next
1. **R62-R69 removed by the owner (2026-12-05); new big update v2.0 planned** (see `docs/LOCKED_AFTER_R61.md`): 27 rounds R70-R96 in `docs/PLAN_2.0.md`, **OK'd by the owner 2026-12-05**. R70-R78 done. **Owner (2026-12-05): run rounds back to back up to R90, one Haiku helper per round, lead trusts its build.** Next: R79.
2. Owner: run `tools/owner_fps.sh` once for v1.2 (graphics High) when convenient.

## How rounds run (since 2026-11-28 weekly review)
- `round` skill (`.claude/skills/round/SKILL.md`): Sonnet leads rounds (medium thinking), Opus for weekly review / big plans / hard bugs (high), Haiku helpers do the reading and the work. One new session per round; the skill ends with the next model + thinking.
- Tools: `tools/pic_sheet.py` (many pictures -> one sheet), `tools/merge_wave.sh merge|check|clean`, `tools/gate.sh [--quick]`, `tools/seed_target.sh` (each worktree has its own target/, seeded by hard links: first build ~2 min, then ~7 s), `tools/owner_fps.sh` (the owner's real FPS check, logged in `docs/OWNER_FPS.md`; helper FPS is a rough guide). World tests 43 s -> 10 s (shared city fixtures).
- Hydrogen and DeepSeek are no longer used.
- Neon is stopped (owner, 2026-11-30): Haiku helpers write the code. `docs/NEON_ROUND.md` and `tools/neon_round/` are no longer used.
- Code shrink trial (2026-11-29, shops): all 1828 tests passed first try, but code lines fell only 0.9% (tokens 4.6%), so the big shrink was **stopped**. The shop code is on `main` since R50 (owner play test good). `ShopStock` is now an alias of `TraderStock` (same save data).

## Open questions for the owner
- Final game name.

