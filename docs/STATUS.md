# STATUS (read this first; keep it under ~80 lines)

Updated: 2026-12-05 by Claude (R70 safety net).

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


- 2026-12-05: R60 MERGED, **owner played: no issues (2026-12-05)** (Sonnet lead, Haiku helpers): **one job board**. One board with 3 tabs (Quick Bounties, Field Contracts, new Radio Distress: 3 calls offered, 3 can be accepted) at the bounty and guild people and under **J** ("Jobs"; Radio accept/abandon works there, the other two are read-only as before). One on-screen job list (max 4 rows). Accepted jobs get blue square pins on the map; unknown building types get a note. Numbers in `data/jobs.json`. 2745 tests, 0 clippy warnings. Camp FPS 103.6 avg (30 s helper run, before the small map fix; 1% low 63.8). Old save COPY loads (it had no active jobs: keeping them is proven by a pure test only); real folder unchanged. NOT seen live: pressing Accept/Abandon, tracker with 3 sources, minimap pin, rescue clearing a call. LEFT: far pins (calls can be ~5 km away) are off the map view until you pan or zoom out; map view is now smaller so the window fits; `test_flags/mod.rs` ~370 and `hub_ui/tests.rs` ~380 lines.
- 2026-12-05: R61 MERGED, **owner played: no issues (2026-12-05)** (Sonnet lead, Haiku helpers): **storage, heavy loot, noise, night stalker**. Saddlebags (saddled, stopped horse) and motor boat hold: **tap E rides/boards, hold E opens storage** (6 slots/30 kg, 8 slots/60 kg). Carrying car parts or a fuel can slows walking to x0.8. Minimap noise rings for guns, car and screams. New **night stalker**: rare, at most 1, creeps, freezes while looked at, rushes close, red glowing eyes; numbers in `data/stalker.json`. 2856 tests, 0 clippy warnings, play build OK. Stalker night FPS 138.9 avg (30 s helper run, 1% low 29.4; the idle player was killed about 20 s in). Old save COPY loads; real folder unchanged. NOT seen live: pressing/holding E, walking slowdown, car and scream rings in play, stalker creeping/freezing. LEFT: stalker walks straight at you with no sight check (can stick on fences); boat not visible in the hold picture (behind the screen); `storage_play.rs` ~400, `zombies/mod.rs` ~460, `brain.rs` ~420 lines.
- 2026-12-05: R70 MERGED (Sonnet lead, Haiku helpers): **safety net** (nothing looks different). Saves keep 3 backups (`slotN.json.bak1-3`, `data/save_backup.json`); a broken or missing save loads the newest good backup and logs it. A game panic writes `<save folder>/crashes/<time>/` (message, backtrace, git hash, log lines, copy of the newest save; there is no autosave). New tests: shader check (all 5 `.wgsl`, naga), data + model link check (real data passed). `docs/CODEMAP.md` is now made by `python3 -I tools/gen_codemap.py` (313 lines; prose in `tools/codemap/header.md`). 2892 tests, 0 clippy warnings, play build OK. Seen in scratch runs: forced crash (`--crash-test`, needs `--save-dir`) wrote a folder; broken save copy loaded `.bak1`; old save copy loads; real folder unchanged. NOT seen live: backups being made by saving in play (unit tests only); no FPS run (nothing visual). LEFT: a native/GPU segfault writes no folder; the warning for an unreadable `data/crash.json` is lost; code map not regenerated automatically.

## Next
1. **R62-R69 removed by the owner (2026-12-05); new big update v2.0 planned** (see `docs/LOCKED_AFTER_R61.md`): 27 rounds R70-R96 in `docs/PLAN_2.0.md`, **OK'd by the owner 2026-12-05**. R70 done. Next: R71 Scene files + picture checks -> Sonnet, medium.
2. Owner: run `tools/owner_fps.sh` once for v1.2 (graphics High) when convenient.

## How rounds run (since 2026-11-28 weekly review)
- `round` skill (`.claude/skills/round/SKILL.md`): Sonnet leads rounds (medium thinking), Opus for weekly review / big plans / hard bugs (high), Haiku helpers do the reading and the work. One new session per round; the skill ends with the next model + thinking.
- Tools: `tools/pic_sheet.py` (many pictures -> one sheet), `tools/merge_wave.sh merge|check|clean`, `tools/gate.sh [--quick]`, `tools/seed_target.sh` (each worktree has its own target/, seeded by hard links: first build ~2 min, then ~7 s), `tools/owner_fps.sh` (the owner's real FPS check, logged in `docs/OWNER_FPS.md`; helper FPS is a rough guide). World tests 43 s -> 10 s (shared city fixtures).
- Hydrogen and DeepSeek are no longer used.
- Neon is stopped (owner, 2026-11-30): Haiku helpers write the code. `docs/NEON_ROUND.md` and `tools/neon_round/` are no longer used.
- Code shrink trial (2026-11-29, shops): all 1828 tests passed first try, but code lines fell only 0.9% (tokens 4.6%), so the big shrink was **stopped**. The shop code is on `main` since R50 (owner play test good). `ShopStock` is now an alias of `TraderStock` (same save data).

## Open questions for the owner
- Final game name.

