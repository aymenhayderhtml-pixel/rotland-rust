# R46a round: New Halden subway stations (3 stations, dark, loot, zombies, old-save test). Lead file for the gate

Files: world/*, physics/*, game/tests/*, game_zombie/*, game_camp/*, rotland/*, rotland_ui/*, save/*, data/*, tools/blender/*, tools/README_TOOLS.md, assets/models/*, assets/models.pack, docs/WORLD.md, tasks/R46a-*
Rules: `tasks/LEAD.md` + `tasks/R46a-common.md` (what is true today, decisions, "Shared names": follow them EXACTLY).

## Phase 0 (lead)
- Bake the current models once in the worktree: `cargo run --release -p baker` (under the flock). `assets/models.pack` is not in git.
- FPS before (metro ONLY): `tools/perf_scenes.sh --set metro --seconds 20 --bin target/play/rotland --out /tmp/r46a/perf_before.txt` on main.
- Shots before (optional): `--metro=core --hour=12` -> `/tmp/r46a/before_core.png`.

## Tasks (6)
| Task | What | Run |
|---|---|---|
| `R46a-01-flags-labels.md` | flags `subway`, `subway_hall`, `subway_platform`, `subway_train`, `subway_dark`; map labels "Subway" | 1st wave, at once (its gate waits for 03 merged) |
| `R46a-02-models.md` | Blender: kiosk, stairs, turnstile, booth, train car, platform parts, rubble plugs, signs; `R46A BUILD OK` | 1st wave, at once |
| `R46a-03-station-layout.md` | `world/src/metro/subway*.rs`, `data/subway.json`, the shaft cut, walk colliders, `physics/src/world.rs` holes fn, tests | 1st wave, at once |
| `R46a-04-dark-loot-zombies.md` | `light_underground.rs`, `subway_loot.rs`, `subway_zombies.rs`, `data/subway_dark.json`, loot tables, POI entries, old-save test + fixture | 1st wave, at once |
| `R46a-05-wiring.md` | generator cut and props, streaming colliders, render dark hook, POI and loot glue, ground_height fixes, stats | 2nd wave, after 01-04 merged |
| `R46a-06-docs-walk-checks.md` | walk test (`game/tests/all/subway_walk.rs`), docs, tool lines; then the checks (run by the lead) | 3rd wave, after 05 merged |

Start 02 + 03 first. When 03 is merged and pushed, start 01 + 04 (02 keeps running). Wave 1 is NOT fully parallel: 01, 04 and 05 call names from 03. The lead merges 03 first (it is pure data plus tests), then runs 01's and 04's gates. Each helper writes its `mod` / `pub use` lines into Worker notes; the lead adds them to shared files (`R46a-common.md` "File ownership": `world/src/metro/mod.rs`, `rotland/src/main.rs`, `rotland/src/app/mod.rs`, `rotland/src/app/state.rs`, `game/tests/all/main.rs`).

## After each merge (lead)
- Read each task's Worker notes. Check the premises in `R46a-common.md` still hold (flat metro ground inside the square, shafts only are cut, no save key added, `ground_height` callers listed).
- Run ONE `cargo build`, `cargo test`, `cargo clippy --all-targets` under the flock after the last wave, not after each task.
- Stale build after merging helper worktrees: `touch` the changed file and rebuild (R43.5 lesson).

## Checks after the gate (lead; full list in `R46a-06-docs-walk-checks.md` "Part 3")
- Pictures, one per flag (`subway`, `subway_hall`, `subway_platform`, `subway_train`, `subway_dark`) and the map labels. Look at every picture.
- Walk street -> platform: `cargo test subway_walk` (headless, the test is the walk).
- Dark: stats `underground` true in `subway_dark`, false on the street.
- Old save: `cargo test pre_r46a_save`.
- FPS (metro only, average): `tools/perf_scenes.sh --set metro --seconds 20 --bin target/play/rotland --out /tmp/r46a/perf_after.txt`. Pass = **average at least 20**. The 1% low is information only.
- Tests: `cargo test` passes; count above R45's 1631.
- Nothing floats or sinks; ground stays green.

## RISKS the lead must check (from the scout, 2026-11-28; facts in `R46a-common.md`)
1. **Terrain cut sync.** The hole must be cut in BOTH the render triangles (`world/src/generator.rs` `build_chunk_ground`) and the collider (`rotland/src/streaming_metro.rs:43`). If only one is cut: a hole you can see through but cannot fall into, or a floor under the grass. Check the kiosk from both sides.
2. **`ground_height` snaps underground actors to the roof.** Five call sites (`zombies/spawning.rs:125`, `play_metro.rs:54,153`, `frame_actors_move.rs:125,147`, `safe_house_travel.rs:40`). Task 05 fixes the first four; check fast travel and any companion that goes below.
3. **Flow fields are 2D, lowest floor per cell** (`game_zombie/src/flowfield_scan.rs:16,105`). Underground chase is NOT proven. Walk-test chase in a station is not in this round; if zombies chase the player down the stairs, that is a finding for R46b, not a blocker. Write it in the summary.
4. **Darkness has no precedent.** Lighting (`render_frame.rs:247-272`) has no indoor rule; the new dark override runs last. Check the haze and `lift_fog_for_height` do not brighten it again.
5. **Golden test.** `world/tests/golden.rs` may hash a chunk that a shaft now cuts. If it fails, do NOT edit the golden file: report which chunk and whether the station can move one block (the lead decides).
6. **Model vs collider mismatch.** The train visual (02) must have its door where 03's collider has the gap (`doorGapM`). Check the picture of `subway_platform` for a wall through the door.
7. **Stair ramps.** Mover autostep is 0.35 m (`physics/src/mover.rs`). The smooth ramps must be walkable; the walk test is the proof. Zombie flow fields treat floors steeper than 46 deg as walls (`flowfield_scan.rs:8`).
8. **Flashlight default.** Off by default (`startup.rs:48`, `state.rs:104`). Owner question: auto-on underground or not (see below).

## Owner questions (Claude defaults, owner may change: write them in the summary, do not ask mid-round)
- The station darkness: pitch dark underground, the flashlight (F key) is the only light; no automatic flashlight.
- Three stations at the centre: `centre` on the reserved block, `west` and `east` two blocks away.
- Sleeping zombies per station: 3 groups (hall 2-3, platform 2-4, train 1-2), they wake within 3 m of their floor.
- Train: 3 cars along the platform, doors open, loot inside; the tunnel ends are rubble (R46b opens them).

## Lead notes
(filled by the lead during the round)

## Gate report
(filled by the gate)
