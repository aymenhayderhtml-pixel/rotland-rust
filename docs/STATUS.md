# STATUS (read this first; keep it under ~80 lines)

Updated: 2026-12-05 by Claude (R60 one job board).

## Where we are
- **v1.1 tagged (New Halden, R38-R47, `docs/PLAN_1.1.md`). v1.2 tagged = boats + horse**, R49-R54: `docs/PLAN_1.2.md`.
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


- 2026-12-04: R58 MERGED, **owner play test pending** (Sonnet lead; Gemini 4 Hydrogen helpers, then Haiku after Gemini's quota ran out): **camp nights**. Small probes most nights (6 zombies, each bangs the wall once, about 120 of 500 HP: owner choice), siege every 5th night (20 + 2 brutes) with a 24 h warning (red smoke, HUD top right, map); damaged and breached walls (real gap, also in the base palisade); breach closes traders and gunsmith; away sieges can break walls; E repairs with wood/scrap; Guard teammates hold the gate; old nightly horde off. Numbers in `data/camp_nights.json`. 2609 tests, 0 clippy warnings. Siege FPS 97.9 avg (30 s helper run, 1% low 36.1). Old save copy loads; real file unchanged. NOT seen live: map warning, E repair, closed-trader prompts, Guard teammates at the gate, 24 h rhythm over days, return to a breached camp, guild tracker under the night panel. LEFT: scripted probe check ends at 28 s (full probe proven by a pure test only).
- 2026-12-04: R59 MERGED, **owner play test pending** (Sonnet lead, Haiku helpers): **stable, kennel, squad**. Stable and kennel at camp (south side); when a camp attack starts the horse/dog in camp walks in by itself, is safe, heals, then goes back to its earlier order. Key **N** switches all nearby recruits Follow / Hold / Stay back (also buttons in the guild screen). Recruits on any of those revive a downed player; hold E beside a downed recruit to revive them. Map labels Stable/Kennel. 2677 tests, 0 clippy warnings. Camp FPS 125.3 avg (30 s helper run, 1% low 57). Both scripted pen runs PASS. Old save copy loads; real file unchanged. NOT seen live: pressing N and its HUD text, holding E to revive (prompt seen), a recruit reviving the player, order buttons; pen animals at night are dim and small. LEFT: a horse/dog saved during an attack reloads still on Stay/Kennel order; dog is safe only inside the kennel (horse: whole camp); `frame_input.rs` ~495 lines, `test_flags/apply.rs` ~500.
- 2026-12-05: R60 MERGED, **owner play test pending** (Sonnet lead, Haiku helpers): **one job board**. One board with 3 tabs (Quick Bounties, Field Contracts, new Radio Distress: 3 calls offered, 3 can be accepted) at the bounty and guild people and under **J** ("Jobs"; Radio accept/abandon works there, the other two are read-only as before). One on-screen job list (max 4 rows). Accepted jobs get blue square pins on the map; unknown building types get a note. Numbers in `data/jobs.json`. 2745 tests, 0 clippy warnings. Camp FPS 103.6 avg (30 s helper run, before the small map fix; 1% low 63.8). Old save COPY loads (it had no active jobs: keeping them is proven by a pure test only); real folder unchanged. NOT seen live: pressing Accept/Abandon, tracker with 3 sources, minimap pin, rescue clearing a call. LEFT: far pins (calls can be ~5 km away) are off the map view until you pan or zoom out; map view is now smaller so the window fits; `test_flags/mod.rs` ~370 and `hub_ui/tests.rs` ~380 lines.

## Next
1. **v1.3 "Make it all count + Signal Fire"** (`docs/PLAN_1.3.md`, ~15 rounds R55-R69, agreed in the Week 3 review 2026-12-03). R55-R60 done; next **R61 Storage, heavy loot, noise** (Sonnet, medium; needs scout and task files; the night stalker zombie does not exist yet). R59-R63 code audit: `docs/AUDIT_R59_R63.md` (night stalker zombie does not exist; some rank rewards have nothing to build on).
2. Owner: run `tools/owner_fps.sh` once for v1.2 (graphics High) when convenient.

## How rounds run (since 2026-11-28 weekly review)
- `round` skill (`.claude/skills/round/SKILL.md`): Sonnet leads rounds (medium thinking), Opus for weekly review / big plans / hard bugs (high), Haiku helpers do the reading and the work. One new session per round; the skill ends with the next model + thinking.
- Tools: `tools/pic_sheet.py` (many pictures -> one sheet), `tools/merge_wave.sh merge|check|clean`, `tools/gate.sh [--quick]`, `tools/seed_target.sh` (each worktree has its own target/, seeded by hard links: first build ~2 min, then ~7 s), `tools/owner_fps.sh` (the owner's real FPS check, logged in `docs/OWNER_FPS.md`; helper FPS is a rough guide). World tests 43 s -> 10 s (shared city fixtures).
- Hydrogen and DeepSeek are no longer used.
- Neon is stopped (owner, 2026-11-30): Haiku helpers write the code. `docs/NEON_ROUND.md` and `tools/neon_round/` are no longer used.
- Code shrink trial (2026-11-29, shops): all 1828 tests passed first try, but code lines fell only 0.9% (tokens 4.6%), so the big shrink was **stopped**. The shop code is on `main` since R50 (owner play test good). `ShopStock` is now an alias of `TraderStock` (same save data).

## Open questions for the owner
- Final game name.

