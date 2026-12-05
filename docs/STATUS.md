# STATUS (read this first; keep it under ~80 lines)

Updated: 2026-12-05 by Claude (R72 bug snapshot, flags).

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


- 2026-12-05: R70 MERGED (Sonnet lead, Haiku helpers): **safety net** (nothing looks different). Saves keep 3 backups (`slotN.json.bak1-3`, `data/save_backup.json`); a broken or missing save loads the newest good backup and logs it. A game panic writes `<save folder>/crashes/<time>/` (message, backtrace, git hash, log lines, copy of the newest save; there is no autosave). New tests: shader check (all 5 `.wgsl`, naga), data + model link check (real data passed). `docs/CODEMAP.md` is now made by `python3 -I tools/gen_codemap.py` (313 lines; prose in `tools/codemap/header.md`). 2892 tests, 0 clippy warnings, play build OK. Seen in scratch runs: forced crash (`--crash-test`, needs `--save-dir`) wrote a folder; broken save copy loaded `.bak1`; old save copy loads; real folder unchanged. NOT seen live: backups being made by saving in play (unit tests only); no FPS run (nothing visual). LEFT: a native/GPU segfault writes no folder; the warning for an unreadable `data/crash.json` is lost; code map not regenerated automatically.
- 2026-12-05: R71 MERGED (one Haiku helper, lead trusts its build): **scene files + picture checks** (nothing should look different). `rotland --scene=data/scenes/<x>.json --save-dir=.. --out=..`; golden pictures of 5 spots in `tests/golden/`, check `tools/golden_check.sh` (`--update` for a planned look change); speed test `tools/perf_scenes.sh --set stress --seconds 30 --json <file>`. 2923 tests, 0 clippy warnings, play build OK. Same scene gives identical pictures (one camp pair differed once, cause unknown); broken grass colour made the check fail. Helper FPS avg: zombies 85, horde20 99, metro 60, siege 136. Old save copy loads. LEFT: old flags not deleted (scenes still call them, R72); one picture per scene; no green check at night; forest golden view is mostly a tree trunk.
- 2026-12-05: R72 MERGED (one Haiku helper): **old flags, bug snapshot, model sheets**. About 70 test flags are now `setup` fields in scene files. **F10** writes a bug snapshot folder (`<save>/snapshots/<time>/`: picture, state, last events, save copy); `report-issue` reads it. `tools/model_sheets.sh` renders 675 models in 10 groups. `camp_max`/`siege` scenes now really show camp upgrades. New forest golden view. 2921 tests, 0 clippy warnings, play build OK. Helper FPS avg: zombies 83, horde20 93, metro 58, siege 122. LEFT: flag apply code still in `test_flags/` (~5500 lines), ~25 dev switches still on the command line; F10 not pressed in a live window; model sheets come out grey (no colours); `city` picture differed once in 7 runs.

## Next
1. **R62-R69 removed by the owner (2026-12-05); new big update v2.0 planned** (see `docs/LOCKED_AFTER_R61.md`): 27 rounds R70-R96 in `docs/PLAN_2.0.md`, **OK'd by the owner 2026-12-05**. R70-R72 done. **Owner (2026-12-05): run rounds back to back up to R90, one Haiku helper per round, lead trusts its build.** Next: R73.
2. Owner: run `tools/owner_fps.sh` once for v1.2 (graphics High) when convenient.

## How rounds run (since 2026-11-28 weekly review)
- `round` skill (`.claude/skills/round/SKILL.md`): Sonnet leads rounds (medium thinking), Opus for weekly review / big plans / hard bugs (high), Haiku helpers do the reading and the work. One new session per round; the skill ends with the next model + thinking.
- Tools: `tools/pic_sheet.py` (many pictures -> one sheet), `tools/merge_wave.sh merge|check|clean`, `tools/gate.sh [--quick]`, `tools/seed_target.sh` (each worktree has its own target/, seeded by hard links: first build ~2 min, then ~7 s), `tools/owner_fps.sh` (the owner's real FPS check, logged in `docs/OWNER_FPS.md`; helper FPS is a rough guide). World tests 43 s -> 10 s (shared city fixtures).
- Hydrogen and DeepSeek are no longer used.
- Neon is stopped (owner, 2026-11-30): Haiku helpers write the code. `docs/NEON_ROUND.md` and `tools/neon_round/` are no longer used.
- Code shrink trial (2026-11-29, shops): all 1828 tests passed first try, but code lines fell only 0.9% (tokens 4.6%), so the big shrink was **stopped**. The shop code is on `main` since R50 (owner play test good). `ShopStock` is now an alias of `TraderStock` (same save data).

## Open questions for the owner
- Final game name.

