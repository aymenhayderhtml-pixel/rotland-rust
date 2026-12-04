# STATUS (read this first; keep it under ~80 lines)

Updated: 2026-12-04 by Claude (R56 broken loops).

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


- 2026-12-03: R54 MERGED, **v1.2 tagged** (Sonnet lead, Haiku helpers). Owner tested the horse and said it is good; owner skipped the horse leftovers, the unproven checks and the big final picture/FPS round. Graphics Low/Medium/High now work (High = old look, default; `--graphics=`). Flat ground pad under POI cabins (ISSUES 009; cuts up to 1.8 m; POI places unchanged). Loot crates in about half of normal cabins (`data/poi_loot.json`). Split `humanoid/src/animator.rs` and the horse Blender files (models byte-identical). 2414 tests, 0 clippy warnings; one High/Medium/Low picture set and one cabin inside picture looked at. NOT checked: FPS this round, old save load on the new ground, cabins on roads or water, the cabin from outside (trees hid it), the crate search prompt in a picture. LEFT: R52/R53 leftovers (rider knees, wild horses do not wade); `rotland/src/streaming.rs` about 320 lines.
- 2026-12-03: R55 MERGED, **owner play test pending** (Sonnet lead, Gemini 4 Hydrogen helpers, owner's choice): **hit feel**. Melee hits pause ~45 ms and shake the camera (not in cars); zombies flash white on any player hit; dark red blood marks (max 48, 25 s); Shift+G sends the dog home. Numbers in `data/hit_feel.json`. 2434 tests, 0 clippy warnings. 20-zombie fight FPS 93.1 avg (30 s helper run, 1% low 36.8). Old save copy loads; real file unchanged. Test flags `--hit-feel=fight|gun|horde20`. NOT seen in the real game: Shift+G (tests only; that save has no dog), the camera shake and pause feel. LEFT: blood marks are small and grass hides much of them; gun test still shows the melee hint.
- 2026-12-04: R56 MERGED, **owner play test pending** (Sonnet lead, Haiku helpers): **broken loops**. Delivery bounties progress from the bag and turn-in takes the items; E at a river or lake shore fills dirty water (boil at a campfire); some gas stations and houses have a parked car (35%, solid); every gun keeps its loaded rounds after save/load; map shows the death spot and parked cars. 2480 tests, 0 clippy warnings. Cars scene FPS 66.2 avg (30 s helper run, 1% low 23.6). Old save copy loads; real file unchanged. NOT seen live: pressing E to fill then boiling, a real death making the pin, clicking Claim, the lake shore. LEFT: cars do not check for rocks or roads (trees only in already loaded areas).

## Next
1. **v1.3 "Make it all count + Signal Fire"** (`docs/PLAN_1.3.md`, ~15 rounds R55-R69, agreed in the Week 3 review 2026-12-03). R55-R56 done; next **R57 Camp upgrades for real** (Sonnet, medium).
2. Owner: run `tools/owner_fps.sh` once for v1.2 (graphics High) when convenient.

## How rounds run (since 2026-11-28 weekly review)
- `round` skill (`.claude/skills/round/SKILL.md`): Sonnet leads rounds (medium thinking), Opus for weekly review / big plans / hard bugs (high), Haiku helpers do the reading and the work. One new session per round; the skill ends with the next model + thinking.
- Tools: `tools/pic_sheet.py` (many pictures -> one sheet), `tools/merge_wave.sh merge|check|clean`, `tools/gate.sh [--quick]`, `tools/seed_target.sh` (each worktree has its own target/, seeded by hard links: first build ~2 min, then ~7 s), `tools/owner_fps.sh` (the owner's real FPS check, logged in `docs/OWNER_FPS.md`; helper FPS is a rough guide). World tests 43 s -> 10 s (shared city fixtures).
- Hydrogen and DeepSeek are no longer used.
- Neon is stopped (owner, 2026-11-30): Haiku helpers write the code. `docs/NEON_ROUND.md` and `tools/neon_round/` are no longer used.
- Code shrink trial (2026-11-29, shops): all 1828 tests passed first try, but code lines fell only 0.9% (tokens 4.6%), so the big shrink was **stopped**. The shop code is on `main` since R50 (owner play test good). `ShopStock` is now an alias of `TraderStock` (same save data).

## Open questions for the owner
- Final game name.

