# STATUS (read this first; keep it under ~80 lines)

Updated: 2026-11-29 by Claude (R49 rowing boats).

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

- 2026-11-29: R47 MERGED, **v1.1 tagged** (Sonnet lead, Haiku helpers). Owner play test: no issues reported, "it's good". Added: Ctrl+Shift+M reveals the whole map (`rotland/src/map_reveal.rs`, kept in the save), F1 dev panel "New Halden" teleport row (16 spots reusing the `--metro=` poses, `rotland/src/dev_panel/metro_spots.rs`). Fixed: subway pillars solid (`subway_walk.rs pillar_colliders`, `subway.json pillar`); camera with the back to a wall: body, weapon and backpack hidden under a 1.0 m spring (`camera_rig.rs CAMERA_BODY_HIDE_M`, shadows stay). Splits: camp.rs 717 -> 144 + camp/ folder; frame_world 741 -> 192, frame_ui 662 -> 169, render_frame 689 -> 435 (+ helper files). Flag `--metro=wallback`. 1761 tests. FPS metro 50.9 avg (helper run). (Its `--metro=wallback` leftover was fixed in R48.)

- 2026-11-29: R48 weekly review + fixes (Opus, 2 Haiku helpers for reading). Owner: no problems. v1.2 planned. FIXED: (1) with a wall on your right, the camera's shoulder offset started inside or behind the wall, anywhere in the game (`camera_rig.rs offset_until_wall`); (2) subway: the visible tiles stood 0.26 m in front of the solid walls (208 of 346 panels) and 26 panels had nothing solid, so the camera ended up behind the tiles (the R47 `wallback` disc); solids now come from the visible panel list (`world/src/metro/subway_wall_solids.rs`); (3) hall crates, benches and 2 zombies per station were in the shaft walls, moved. Each fix has tests that failed first, except the bench move (checked by picture only). CODEMAP refreshed, done rows removed from PARITY_OPEN. 1768 tests. FPS subway hall ~46-53 avg (Claude's run, other programs open); owner check after R47: 57.3. LEFT: tunnel walls not checked the same way; 36 game-code files over 400 lines (worst `humanoid/src/animator.rs` 1038); the graphics preset setting does nothing (R54).

- 2026-11-29: R49 MERGED (Sonnet lead, Haiku helpers): **rowing boats**. 3 boats at the lake docks (`rowing_boat` 1696 tris + 2 `rowing_oar`, `tools/blender/boats/`), free, slow (2.5 m/s), quiet. E gets in/out, W/S row, A/D turn; seated `boat_row` clip (rower faces the stern), oars, chase camera 2.2 m up 4.5 m back. Boat stops at docks and in water under 0.1 m (beaches ~16 m from shore: the lake bed slopes gently). Saved where left; old saves get the dock boats. Seated = no swim/drown/fishing. Pistol + one-hand melee work (rowing pauses); two-handed weapons can't be used but rowing goes on. Zombies wade to 0.5 m deep (~38 m out), so they can reach a beached boat. One shared `game_player::Riding` (None/Car/Boat/Horse) replaces the `driven_car_id` checks. `data/boats.json`. Flags `--boat=dock|rowing|shore|getout|wade|trip`, F1 lake row. FIXED (old bug, since R35): the lake water drew over the dock, boats and player (sky pass threw away the depth, `sky_play.rs`); the uncovered shore foam cut to a thin line. 1828 tests. FPS lake rowing 81.7 avg (Claude run). LEFT: R49-07 checks not run as a helper (owner stopped a slow helper): `--boat=trip` in game not re-run after the fixes; trap 2 (gun in the car) still unproven; the swim zone is still decided by distance from shore, not real depth (only matters off the boat).

## Next
1. Owner plays the boat once (dock -> row -> other shore -> get out) and runs `tools/owner_fps.sh`.
2. R50 Motor boat + water places (`docs/PLAN_1.2.md`). Ask the owner first: should zombies hear cars too?

## How rounds run (since 2026-11-28 weekly review)
- `round` skill (`.claude/skills/round/SKILL.md`): Sonnet leads rounds (medium thinking), Opus for weekly review / big plans / hard bugs (high), Haiku helpers do the reading and the work. One new session per round; the skill ends with the next model + thinking.
- Tools: `tools/pic_sheet.py` (many pictures -> one sheet), `tools/merge_wave.sh merge|check|clean`, `tools/gate.sh [--quick]`, `tools/seed_target.sh` (each worktree has its own target/, seeded by hard links: first build ~2 min, then ~7 s), `tools/owner_fps.sh` (the owner's real FPS check, logged in `docs/OWNER_FPS.md`; helper FPS is a rough guide). World tests 43 s -> 10 s (shared city fixtures).
- Hydrogen and DeepSeek are no longer used.
- **Code overhaul (started 2026-11-29, before R50; no new features until it is merged):** branch `overhaul`, worktree `/home/aymen/Documents/rotland-overhaul`. Neon (owner pastes) redesigns one whole feature at a time to be smaller and better, same gameplay; tools in `tools/overhaul/`. Claude does not read the code. Bugs/ideas Neon lists are fixed afterwards. Trial area `shops` DONE 2026-11-29 (on the branch, not merged; owner play test pending): 1828 tests pass first try, 9 before/after pictures match (apart from clock/FPS/people/minimap dots/guild scroll bar, which also comes and goes in the old build). Size: code lines 4546 -> 4503 (-0.9%), code tokens -4.6%, characters -6.2%. `ShopStock` is now an alias of `TraderStock` (save code compared: same fields, same JSON). Neon's 6 bugs + 2 ideas, none checked yet: `tasks/overhaul/shops-notes.md`. The owner decides whether to go on.

## Open questions for the owner
- Before R50: car engine noise is made but zombies never hear it. Should they hear cars too, like the motor boat?
- Final game name.

