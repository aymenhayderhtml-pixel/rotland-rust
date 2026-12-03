# STATUS (read this first; keep it under ~80 lines)

Updated: 2026-12-03 by Claude (Week 3 review: v1.3 plan).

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


- 2026-12-03: R52 MERGED, **owner play test pending** (Sonnet lead, Haiku helpers): **riding**. Buy a horse ($250) and saddle ($40) from a visible dealer by a town gun shop, or tame one. E feeds, saddles (1 s), mounts, gets off; W trot, W+Shift gallop (stamina, 10 s), W+C walk, A/D turn; H whistles; hunger; horse on both maps; saved. Rider and saddle drawn on the `saddle` bone; chase camera; no attacking from the saddle. Trees, fences and cars block ridden and wild horses. The ridden horse wades rivers up to 0.9 m (owner choice 2026-12-03); the lake and deeper water stop it. 2278 tests, 0 clippy warnings. Ride FPS 104.5 avg (20 s helper run, not confirmed mounted). Old copy of the owner's save loads; real files unchanged. NOT PROVEN: the camp -> town run (`--horse=ride`) never printed PASS; the owner stopped it (too slow) and tests it by playing. Not run: in-game save/load, tree check. LEFT: knees press the horse's sides and shins lean back (short thigh); wild horses and a following horse on foot still don't wade; team and dog only keep up by teleport (not measured); no stable or paddock model; old player clips still 1.25x long; `horse_mesh.py`, `build_horse.py` over 300 lines.
- 2026-12-03: R53 MERGED, **owner play test pending** (Sonnet lead, Haiku helpers): **horse danger + saddle fighting**. Zombies go for your horse (15 m, hit 2 m) when it is outside camp; under 30 of 100 health it throws you off (10 damage, 1 s to get up) and flees; at 0 it dies for good (body 60 s, saved). Feeding heals 10, a bandage 60; health shows on the prompt and HUD. Pistol (and revolver) and one-handed melee work from the saddle; two-handed weapons show "Get off to use a two-handed weapon." One two-handed list now (`data/weapons.json`); 7 weapons changed their hold. 2379 tests, 0 clippy warnings. Danger FPS 84.8 avg (helper run). Old save copy loads; real saves unchanged. Not proven in play: a throw + flee seen live (flee only measured in a log), knife swing and two-handed grips judged from small pictures.
- 2026-12-03: R54 MERGED, **v1.2 tagged** (Sonnet lead, Haiku helpers). Owner tested the horse and said it is good; owner skipped the horse leftovers, the unproven checks and the big final picture/FPS round. Graphics Low/Medium/High now work (High = old look, default; `--graphics=`). Flat ground pad under POI cabins (ISSUES 009; cuts up to 1.8 m; POI places unchanged). Loot crates in about half of normal cabins (`data/poi_loot.json`). Split `humanoid/src/animator.rs` and the horse Blender files (models byte-identical). 2414 tests, 0 clippy warnings; one High/Medium/Low picture set and one cabin inside picture looked at. NOT checked: FPS this round, old save load on the new ground, cabins on roads or water, the cabin from outside (trees hid it), the crate search prompt in a picture. LEFT: R52/R53 leftovers (rider knees, wild horses do not wade); `rotland/src/streaming.rs` about 320 lines.

## Next
1. **v1.3 "Make it all count + Signal Fire"** (`docs/PLAN_1.3.md`, ~15 rounds R55-R69, agreed in the Week 3 review 2026-12-03). Start with **R55 Hit feel** (Sonnet, medium).
2. Owner: run `tools/owner_fps.sh` once for v1.2 (graphics High) when convenient.

## How rounds run (since 2026-11-28 weekly review)
- `round` skill (`.claude/skills/round/SKILL.md`): Sonnet leads rounds (medium thinking), Opus for weekly review / big plans / hard bugs (high), Haiku helpers do the reading and the work. One new session per round; the skill ends with the next model + thinking.
- Tools: `tools/pic_sheet.py` (many pictures -> one sheet), `tools/merge_wave.sh merge|check|clean`, `tools/gate.sh [--quick]`, `tools/seed_target.sh` (each worktree has its own target/, seeded by hard links: first build ~2 min, then ~7 s), `tools/owner_fps.sh` (the owner's real FPS check, logged in `docs/OWNER_FPS.md`; helper FPS is a rough guide). World tests 43 s -> 10 s (shared city fixtures).
- Hydrogen and DeepSeek are no longer used.
- Neon is stopped (owner, 2026-11-30): Haiku helpers write the code. `docs/NEON_ROUND.md` and `tools/neon_round/` are no longer used.
- Code shrink trial (2026-11-29, shops): all 1828 tests passed first try, but code lines fell only 0.9% (tokens 4.6%), so the big shrink was **stopped**. The shop code is on `main` since R50 (owner play test good). `ShopStock` is now an alias of `TraderStock` (same save data).

## Open questions for the owner
- Final game name.

