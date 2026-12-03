# STATUS (read this first; keep it under ~80 lines)

Updated: 2026-12-03 by Claude (R53 merged into main).

## Where we are
- **v1.1 tagged (New Halden, R38-R47, `docs/PLAN_1.1.md`). Now: v1.2 = boats + horse**, R49-R54: `docs/PLAN_1.2.md`.
- **New speed rule (2026-11-26): detail first, minimum 20 FPS** (average of the changed scene), not 30. No speed passes unless the owner asks.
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
- 2026-12-01: R51 MERGED, **owner play test pending** (Opus lead; Gemini 4 Hydrogen helpers until their limit ran out about 14:45, then Haiku, owner's choice): **the horse**. Model in 4 coats (3210 tris, dapple 3950) with its own rig and a `saddle` bone for R52; 8 clips (60 fps, IK legs, 0.25 s blending). Wild herds of 3-5 in the plains (5 seeds: 76-88 of 100 plains trips pass one); they graze, flee together from running players, shots, engines and zombie screams, and can be shot (normal damage, no drops). Taming: crouch or walk up, feed 3 times (apple, carrot or wheat) with E, trust bar, 68-89 s in the rule tests; a scare costs trust once. One tamed horse: follows or stays (E), can enter camp, catches up out of view, is saved, takes no damage. Data: `data/horse.json`, `data/horse_herds.json`. Flags `--horse=herd|coats|clips|approach|feed|follow|stay|tame|home|scare`, F1 "Wild herd". tame, home and scare use REAL input (`engine::Input::script_*`). 2147 tests, 0 clippy warnings. Real-input runs: tame PASS 5/5 in the final checks (67.8 s, 3 food); an earlier run had the player bleed out on the walk away, probably from a zombie. Home PASS 19.1 s with camp walls and no teleport; scare PASS (54 m, calm 6 s after the player stops). Save/load passed in the running game through `--save-at`/`--load`, not the menu; a copy of the owner's save loads, and the real files' checksums are unchanged. FPS plains with a herd 100.3 avg (helper run, play build). FIXED in review: a 10 cm body split that passed its checks, a too-quick taming plan, horses that could never be fed again after a scare, herds vanishing beside the player, every shot counting as a headshot, a 200 m flight, kneeling graze, a gallop with a body drop and knees and hocks bending the wrong way. LEFT: wild horses walk through trees, rocks, fences and cars (not measured); rearing in a live herd and a real shot at a horse not seen in game; no real car or boat engine test; menu save not tried; no FPS run without horses; the dead horse's head stops 6-9 cm above the ground (the rig can't bend the neck sideways); gallop limits relaxed by 1-3 degrees and 5 cm; the feet always use the terrain height; `horse_mesh.py` is about 850 lines; the gate's number check skips `game_world/` (only `game/`, `world/` and `humanoid/`).
- 2026-12-03: R53 MERGED, **owner play test pending** (Sonnet lead, Haiku helpers): **horse danger + saddle fighting**. Zombies go for your horse (15 m, hit 2 m) when it is outside camp; under 30 of 100 health it throws you off (10 damage, 1 s to get up) and flees; at 0 it dies for good (body 60 s, saved). Feeding heals 10, a bandage 60; health shows on the prompt and HUD. Pistol (and revolver) and one-handed melee work from the saddle; two-handed weapons show "Get off to use a two-handed weapon." One two-handed list now (`data/weapons.json`); 7 weapons changed their hold. 2379 tests, 0 clippy warnings. Danger FPS 84.8 avg (helper run). Old save copy loads; real saves unchanged. Not proven in play: a throw + flee seen live (flee only measured in a log), knife swing and two-handed grips judged from small pictures.

## Next
1. **Owner plays R52 + R53** (`target/play/rotland`): buy or tame a horse, ride, let zombies near it, get thrown, feed and bandage it, shoot the pistol and swing a knife from the saddle, try a rifle, save and load. Report problems with `report-issue`. Then run `tools/owner_fps.sh`.
2. **R54 Polish + play test** (`docs/PLAN_1.2.md`): owner's problems first, then tag v1.2. Lead: Sonnet, medium thinking.

## How rounds run (since 2026-11-28 weekly review)
- `round` skill (`.claude/skills/round/SKILL.md`): Sonnet leads rounds (medium thinking), Opus for weekly review / big plans / hard bugs (high), Haiku helpers do the reading and the work. One new session per round; the skill ends with the next model + thinking.
- Tools: `tools/pic_sheet.py` (many pictures -> one sheet), `tools/merge_wave.sh merge|check|clean`, `tools/gate.sh [--quick]`, `tools/seed_target.sh` (each worktree has its own target/, seeded by hard links: first build ~2 min, then ~7 s), `tools/owner_fps.sh` (the owner's real FPS check, logged in `docs/OWNER_FPS.md`; helper FPS is a rough guide). World tests 43 s -> 10 s (shared city fixtures).
- Hydrogen and DeepSeek are no longer used.
- Neon is stopped (owner, 2026-11-30): Haiku helpers write the code. `docs/NEON_ROUND.md` and `tools/neon_round/` are no longer used.
- Code shrink trial (2026-11-29, shops): all 1828 tests passed first try, but code lines fell only 0.9% (tokens 4.6%), so the big shrink was **stopped**. The shop code is on `main` since R50 (owner play test good). `ShopStock` is now an alias of `TraderStock` (same save data).

## Open questions for the owner
- Final game name.

