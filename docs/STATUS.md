# STATUS (read this first; keep it under ~80 lines)

Updated: 2026-11-29 by Claude (R48 weekly review: v1.2 planned, subway walls and camera fixed).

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

- 2026-11-28: R46b MERGED (Opus lead, Haiku helpers): 2 dark subway tunnels, centre<->west and centre<->east (`data/subway.json tunnels`, `world/src/metro/tunnel*.rs`): ribbed concrete bore, twin rails on sleepers, raised side walkway, cable trays, puddles, signal lights; 1 service door + room with loot per tunnel; 1 derailed wrecked car per tunnel with a 1.0 m squeeze on the walkway side (`wreckClearM`); rubble removed only at the tunnel ends; 2-3 sleeping zombie groups per tunnel (POI, `ignorePoiCap`); loot `metro_tunnel_service|wreck`. Dark underground covers tunnels (stat `subwayTunnel`). Headless walk test centre->west and centre->east through the wreck squeeze (`game/tests/all/subway_tunnel_walk.rs`). Flags `--metro=tunnel|tunnel_door|tunnel_wreck|tunnel_mouth|tunnel_dark`; dashed tunnel lines on the big map. FIXED: the R46a platform white patch (the below-horizon sky paint was not darkened underground; `Lighting.sky_strength`, `subway_dark.json skyStrength`), white disc when the flashlight is next to a wall (spot lights capped at 1 m), train car now faces its door to the platform + cream inside. 652 models, 1744 tests. FPS metro 61.9 avg (helper run). Leftovers: pillars have no collider; third-person camera goes inside the player's head with the back to a wall (general); `tunnel_mouth` view has the train on its left third; stand-in loot items (no rope/torch/backpack items exist).

- 2026-11-29: R47 MERGED, **v1.1 tagged** (Sonnet lead, Haiku helpers). Owner play test: no issues reported, "it's good". Added: Ctrl+Shift+M reveals the whole map (`rotland/src/map_reveal.rs`, kept in the save), F1 dev panel "New Halden" teleport row (16 spots reusing the `--metro=` poses, `rotland/src/dev_panel/metro_spots.rs`). Fixed: subway pillars solid (`subway_walk.rs pillar_colliders`, `subway.json pillar`); camera with the back to a wall: body, weapon and backpack hidden under a 1.0 m spring (`camera_rig.rs CAMERA_BODY_HIDE_M`, shadows stay). Splits: camp.rs 717 -> 144 + camp/ folder; frame_world 741 -> 192, frame_ui 662 -> 169, render_frame 689 -> 435 (+ helper files). Flag `--metro=wallback`. 1761 tests. FPS metro 50.9 avg (helper run). (Its `--metro=wallback` leftover was fixed in R48.)

- 2026-11-29: R48 weekly review + fixes (Opus, 2 Haiku helpers for reading). Owner: no problems. v1.2 planned. FIXED: (1) with a wall on your right, the camera's shoulder offset started inside or behind the wall, anywhere in the game (`camera_rig.rs offset_until_wall`); (2) subway: the visible tiles stood 0.26 m in front of the solid walls (208 of 346 panels) and 26 panels had nothing solid, so the camera ended up behind the tiles (the R47 `wallback` disc); solids now come from the visible panel list (`world/src/metro/subway_wall_solids.rs`); (3) hall crates, benches and 2 zombies per station were in the shaft walls, moved. Each fix has tests that failed first, except the bench move (checked by picture only). CODEMAP refreshed, done rows removed from PARITY_OPEN. 1768 tests. FPS subway hall ~46-53 avg (Claude's run, other programs open); owner check after R47: 57.3. LEFT: tunnel walls not checked the same way; 36 game-code files over 400 lines (worst `humanoid/src/animator.rs` 1038); the graphics preset setting does nothing (R54).

## Next
1. R49 Rowing boats (`docs/PLAN_1.2.md`; read "Known traps" first). Owner runs `tools/owner_fps.sh`.

## How rounds run (since 2026-11-28 weekly review)
- `round` skill (`.claude/skills/round/SKILL.md`): Sonnet leads rounds (medium thinking), Opus for weekly review / big plans / hard bugs (high), Haiku helpers do the reading and the work. One new session per round; the skill ends with the next model + thinking.
- Tools: `tools/pic_sheet.py` (many pictures -> one sheet), `tools/merge_wave.sh merge|check|clean`, `tools/gate.sh [--quick]`, `tools/seed_target.sh` (each worktree has its own target/, seeded by hard links: first build ~2 min, then ~7 s), `tools/owner_fps.sh` (the owner's real FPS check, logged in `docs/OWNER_FPS.md`; helper FPS is a rough guide). World tests 43 s -> 10 s (shared city fixtures).
- Hydrogen, DeepSeek and Neon are no longer used.

## Open questions for the owner
- Before R50: car engine noise is made but zombies never hear it. Should they hear cars too, like the motor boat?
- Final game name.

