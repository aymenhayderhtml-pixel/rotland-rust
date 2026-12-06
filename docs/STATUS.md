# STATUS (read this first; keep it under ~80 lines)

Updated: 2026-12-05 by Claude (R85 springs, marks, particles).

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


- 2026-12-06: R83 MERGED (**Gemini 4 Hydrogen**, one helper): **horde tactics + learning**. Runners flank (65% loop around corners), brutes hit the weakest wall (real defence score: wall health, guards, companions), crawlers are low and harder to shoot from afar, zombies pile up at a wall and a few climb over (caps). The camp remembers where sieges hit; the next siege sends more from the least-defended side (max share 70%) with a hint text; saved (old saves load). `data/horde_tactics.json`, `game_zombie/src/horde_tactics/`, `game_camp/src/camp_nights/learning.rs`, scene `siege_tactics`, F1 `--f1-view=tactics`. 3072 tests, 0 clippy warnings, play build OK. Helper FPS avg (busy laptop): zombies 47, horde20 52, metro 39, siege 56, night_camp 31, crowd200 38, siege100 56. LEFT: not played (do the pile-ups feel fair?).
- 2026-12-06: R84 MERGED (one Haiku helper; Hydrogen quota out, Tinsel blocked in this country): **breaking and blocking**. Zombies on the same window/door/barricade damage it together (+10% per extra pusher, up to 8, cap 1.7x); cracked below 66% health, bent below 33%, then it breaks and leaves a gap zombies use. Player boards up windows/doors with **E** (1 wood, 2 s, +40 HP, max 3 boards; repair 25 HP per wood; Shift+E removes). `data/breaching.json`, `game_camp/src/building/breach/`, scene `breach`, F1 health view, saved (old saves load). Time to break: 8 zombies 10.8 s, 4 zombies 27.5 s, 8 with 2 boards 23.2 s, 1 zombie never in 150 s. 3088 tests, 0 clippy warnings, play build OK. Helper FPS avg: zombies 52, horde20 60, metro 39, siege 65, night_camp 39, crowd200 38, siege100 57. LEFT: a lone zombie doesn't press on the window (picks nearest wall piece); not played in the real camp; boards small in pictures; cracks are loose planks; first golden run failed once on night_camp (not repeated).
- 2026-12-06: R85 MERGED (one Haiku helper, **partial**): **springs, bullet holes, particles**. Gun kick settles with a spring; hit zombies get a short visual shove (far zombies skip); bullet holes (ring of 120, 40 s life); GPU particles: muzzle sparks/smoke, impact sparks/dust, campfire flames/smoke (budget 160/320/600 Low/Med/High). `data/springs.json`, `impact_marks.json`, `particles.json`, scene `shoot_marks`. Goldens `camp`, `night_camp` updated (campfire smoke). 3122 tests, 0 clippy warnings, play build OK. Helper FPS avg: zombies 58, horde20 63, metro 37, siege 63, night_camp 38, crowd100 46, crowd200 32, siege100 59. NOT DONE (goes to R86): animation-state blends, player hit shove, scorch marks, footstep/explosion dust; holes not cleared on new world; hole discs look like dashes; not played.

## Next
1. **R62-R69 removed by the owner (2026-12-05); new big update v2.0 planned** (see `docs/LOCKED_AFTER_R61.md`): 27 rounds R70-R96 in `docs/PLAN_2.0.md`, **OK'd by the owner 2026-12-05**. R70-R85 done (R82 merged into R81). **Owner (2026-12-05): run rounds back to back up to R90, one Haiku helper per round, lead trusts its build.** Next: R86 (helpers: Haiku again, Hydrogen quota out, owner 2026-12-06).
2. Owner: run `tools/owner_fps.sh` once for v1.2 (graphics High) when convenient.

## How rounds run (since 2026-11-28 weekly review)
- `round` skill (`.claude/skills/round/SKILL.md`): Sonnet leads rounds (medium thinking), Opus for weekly review / big plans / hard bugs (high), Haiku helpers do the reading and the work. One new session per round; the skill ends with the next model + thinking.
- Tools: `tools/pic_sheet.py` (many pictures -> one sheet), `tools/merge_wave.sh merge|check|clean`, `tools/gate.sh [--quick]`, `tools/seed_target.sh` (each worktree has its own target/, seeded by hard links: first build ~2 min, then ~7 s), `tools/owner_fps.sh` (the owner's real FPS check, logged in `docs/OWNER_FPS.md`; helper FPS is a rough guide). World tests 43 s -> 10 s (shared city fixtures).
- Hydrogen and DeepSeek are no longer used.
- Neon is stopped (owner, 2026-11-30): Haiku helpers write the code. `docs/NEON_ROUND.md` and `tools/neon_round/` are no longer used.
- Code shrink trial (2026-11-29, shops): all 1828 tests passed first try, but code lines fell only 0.9% (tokens 4.6%), so the big shrink was **stopped**. The shop code is on `main` since R50 (owner play test good). `ShopStock` is now an alias of `TraderStock` (same save data).

## Open questions for the owner
- Final game name.

