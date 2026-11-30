# STATUS (read this first; keep it under ~80 lines)

Updated: 2026-11-30 by Claude (R50 built on branch `r50`, waiting for the owner's play test).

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

- 2026-11-29: R48 weekly review + fixes (Opus, 2 Haiku helpers for reading). Owner: no problems. v1.2 planned. FIXED: (1) with a wall on your right, the camera's shoulder offset started inside or behind the wall, anywhere in the game (`camera_rig.rs offset_until_wall`); (2) subway: the visible tiles stood 0.26 m in front of the solid walls (208 of 346 panels) and 26 panels had nothing solid, so the camera ended up behind the tiles (the R47 `wallback` disc); solids now come from the visible panel list (`world/src/metro/subway_wall_solids.rs`); (3) hall crates, benches and 2 zombies per station were in the shaft walls, moved. Each fix has tests that failed first, except the bench move (checked by picture only). CODEMAP refreshed, done rows removed from PARITY_OPEN. 1768 tests. FPS subway hall ~46-53 avg (Claude's run, other programs open); owner check after R47: 57.3. LEFT: tunnel walls not checked the same way; 36 game-code files over 400 lines (worst `humanoid/src/animator.rs` 1038); the graphics preset setting does nothing (R54).

- 2026-11-29: R49 MERGED (Sonnet lead, Haiku helpers): **rowing boats**. 3 boats at the lake docks (`rowing_boat` 1696 tris + 2 `rowing_oar`, `tools/blender/boats/`), free, slow (2.5 m/s), quiet. E gets in/out, W/S row, A/D turn; seated `boat_row` clip (rower faces the stern), oars, chase camera 2.2 m up 4.5 m back. Boat stops at docks and in water under 0.1 m (beaches ~16 m from shore: the lake bed slopes gently). Saved where left; old saves get the dock boats. Seated = no swim/drown/fishing. Pistol + one-hand melee work (rowing pauses); two-handed weapons can't be used but rowing goes on. Zombies wade to 0.5 m deep (~38 m out), so they can reach a beached boat. One shared `game_player::Riding` (None/Car/Boat/Horse) replaces the `driven_car_id` checks. `data/boats.json`. Flags `--boat=dock|rowing|shore|getout|wade|trip`, F1 lake row. FIXED (old bug, since R35): the lake water drew over the dock, boats and player (sky pass threw away the depth, `sky_play.rs`); the uncovered shore foam cut to a thin line. 1828 tests. FPS lake rowing 81.7 avg (Claude run). LEFT: R49-07 checks not run as a helper (owner stopped a slow helper): `--boat=trip` in game not re-run after the fixes; trap 2 (gun in the car) still unproven; the swim zone is still decided by distance from shore, not real depth (only matters off the boat).
- 2026-11-30: R50 BUILT on `r50`, **owner play test pending** (Opus lead, Haiku helpers; Neon stopped). **Motor boat goal**: wreck on the lake island; E repairs it (4 scrap, 1 car parts, 1 battery), F fuels it, T repairs it later; 7.5 m/s, fuel, health, bumps and zombie damage, paddling when it's broken or out of fuel, HUD and notices, `boat_motor` pose, saved, on the map once found. Zombies hear its engine and cars too. **Island** (34 m radius, placed relative to the docks; 12 layouts tested) with a cabin (3 crates, 1-2 zombies), and 3 wrecks with a crate each. **River boat** on a bridge-free 2840 m stretch of `mire_creek` (`docs/RIVER_BOATS.md`; bridge heights are estimates). Also on `r50`: Neon's shop rewrite + N1 fixes (not played yet). FIXED: water and foam drawn inside boats (also R49's rowing boat), 34 of 61 random crates near the lake under water, grass tufts inside POI buildings, `seed_target.sh` sharing test programs between checkouts (older rounds' helper results were not re-checked), test tools stopping at the first failing crate. 2015 tests, 0 clippy warnings. Whole-goal test passes (it calls the real rules but not the key presses). Trips: motor 29 s, rowing 140 s. FPS avg (helper runs): lake 87.5, island 78.4, river 87.1, metro 45.8. A copy of the owner's save (from before boats) loads; the real files are unchanged. LEFT: not seen in game: hand on the tiller, broken-engine notice, F1 buttons, far cutter's crate, beach rowboat and its crate (half hidden by plants); `--boat=wade` stands on the dock; a small leaf in the island cabin in one picture; character clips export 1.25 times too long (old, R50-09 notes); issue 009 (ground through cabin floors, few cabin crates); `boat_ride.rs` and `boat_anim_tests.rs` are over 300 lines.

## Next
1. **R50 is built and waits for the owner's play test.** It is on the local branch `r50` (worktree `~/Documents/rotland-r50`, play build ready; not pushed, not on `main`). The owner runs `cd ~/Documents/rotland-r50 && tools/play_test.sh` (it uses a copy of the saves). Round row: `docs/STATUS.md` on `r50`. If it's good: merge `r50` into `main`, bake, `tools/merge_wave.sh check`, play build, push, `tools/merge_wave.sh clean r50`. If not: fix the problems on `r50` with Haiku helpers.
2. The R50 play test also covers the R49 rowing boat (dock -> row -> other shore -> get out) and the shops. Then `tools/owner_fps.sh`.

## How rounds run (since 2026-11-28 weekly review)
- `round` skill (`.claude/skills/round/SKILL.md`): Sonnet leads rounds (medium thinking), Opus for weekly review / big plans / hard bugs (high), Haiku helpers do the reading and the work. One new session per round; the skill ends with the next model + thinking.
- Tools: `tools/pic_sheet.py` (many pictures -> one sheet), `tools/merge_wave.sh merge|check|clean`, `tools/gate.sh [--quick]`, `tools/seed_target.sh` (each worktree has its own target/, seeded by hard links: first build ~2 min, then ~7 s), `tools/owner_fps.sh` (the owner's real FPS check, logged in `docs/OWNER_FPS.md`; helper FPS is a rough guide). World tests 43 s -> 10 s (shared city fixtures).
- Hydrogen and DeepSeek are no longer used.
- Neon is stopped (owner, 2026-11-30): Haiku helpers write the code. `docs/NEON_ROUND.md` and `tools/neon_round/` are no longer used.
- Code shrink trial (2026-11-29, shops): all 1828 tests passed first try, but code lines fell only 0.9% (tokens 4.6%), so the big shrink was **stopped**. The shop code is kept on branch `r50` (not on `main` yet): 9 pictures match, a copy of the owner's save loads, owner play test pending. `ShopStock` is now an alias of `TraderStock` (same save data).

## Open questions for the owner
- Final game name.

