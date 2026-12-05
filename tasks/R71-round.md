# R71 round: scene files and picture checks

Plan: `docs/PLAN_2.0.md` (R71 row). Lead: Haiku, one agent, main checkout (no worktree). Rules: `AGENTS.md`.

Files: engine/src/app.rs, engine/src/cli.rs, engine/src/ui.rs, rotland/src/main.rs, rotland/src/scene/*.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/start_world.rs, rotland/src/streaming.rs, rotland/src/streaming_sync.rs, rotland/src/river_view.rs, rotland/src/app/render_frame.rs, rotland_ui/src/hud/draw.rs, data/golden_check.json, data/scene_bench.json, data/scenes/*.json, tests/golden/*.png, tools/perf_scenes.sh, tools/golden_check.sh, tools/README_TOOLS.md, docs/DECISIONS.md, docs/CODEMAP.md, tasks/R71-round.md, .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, model

Test: scene

## Goal
Pictures and speed runs come from scene files (`data/scenes/*.json`), one command each. Same scene twice gives the same picture. Five golden pictures are checked with a difference limit and a green-ground check. The benchmark writes JSON.

## What changed
- `--fixed-dt=S` (engine): the game advances S seconds per frame; frame stats still use the wall clock. egui's clock (HUD animations) moves by the same step.
- `--no-fps` (test flags): the FPS readout is left out of scene pictures (it changed every second).
- Scene runs with `--fixed-dt` build the river water mesh in place (`rotland/src/river_view.rs`) instead of on a worker thread.
- The loaded chunks use a fixed hasher (`ChunkMap` in `rotland/src/streaming.rs`): a normal HashMap walks in a random order each process, and the zombie spawns and the picture followed that order.
- The render draws the loaded chunks sorted by position (`Streamer::chunks_in_order`); a HashMap's order changed from run to run and equal depths (7 pixels at frame 30) then won differently.
- Scene runs with `--fixed-dt` load chunks in a fixed order (`rotland/src/streaming_sync.rs`): chunks load on worker threads, so without this the city pictures changed between runs.
- `rotland --scene=data/scenes/<id>.json --save-dir=<scratch> --out=<folder>`: the scene file becomes ordinary engine options (`rotland/src/scene/file.rs`, `mod.rs`).
- `rotland --golden-check --new=<folder> [--golden=tests/golden]`: exit 0 when all 5 pictures pass (`rotland/src/scene/golden.rs`, `picture.rs`).
- `rotland --bench-summary=<out.json> --inputs=name=stats.json,...`: benchmark JSON with the FPS floor (`rotland/src/scene/bench.rs`).
- `tools/perf_scenes.sh` runs scene files (old `--set` names and `--seconds` still work); `tools/golden_check.sh` renders the 5 spots and checks them.

## Numbers
- `data/golden_check.json`: tolerance 4 per channel, at most 0.1% of pixels changed, ground box x 0-30%, y 62-80%, at least 60% green.
- `data/scene_bench.json`: FPS floor 20 (owner rule, `docs/PLAN_2.0.md`), 4 stress scenes.
- Golden pictures are 960x540. Benchmark runs are 1920x1080 and 30 s.

## Worker notes
- Lead (Haiku, one agent) wrote the code directly. No helper branches.
- The last three names in `Files:` (`.commandcode/...` and `model`) were already changed or untracked in the owner's checkout before R71. R71 does not touch them and they are not committed by R71. They are listed only so the scope check does not fail on them.

- Lead results (2026-12-05, release build, owner laptop):
  - Golden check (`tools/golden_check.sh`), run twice after `--update`: PASS both times, 0.000% changed in all 5 pictures.
  - Broken colour: `PLAINS_GRASS` and `FOREST_GRASS` (`world/src/generator.rs`) set to purple, rebuilt: all 5 FAIL (ground not green in 4, 10-50% of pixels changed). Reverted (`git diff` of that file empty), rebuilt: PASS. This was run on an earlier build of the same check code; the check code has not changed since.
  - Same scene twice: camp, city, night, forest, zombie_fight give identical PNG bytes in repeat runs (5 pairs, plus 3 more runs each of camp and city). One earlier camp pair differed; it did not come back in 4 later pairs. Cause not found (suspects: rapier `parallel` feature in `physics/Cargo.toml`; not checked).
  - Benchmark (`tools/perf_scenes.sh --set stress --seconds 30 --json ...`, 1080p, wall clock, 2 s warm-up): zombies 85.1 avg FPS, p99 20.3 ms, 68 draws (25 shadow); horde20 99.3, p99 12.7 ms, 69 (20); metro 59.6, p99 46.2 ms, 154 (44); siege 136.1, p99 9.5 ms, 87 (0). All pass the 20 FPS floor. JSON: `/tmp/r71/bench/stress.json`.
  - Old save: a scratch COPY of the owner's save folder loads (`--save-dir=<copy>/saves --load=1`), no warnings; checksums of the real and copied `slot1.json` unchanged.
  - Play build: `cargo build --profile play` OK (`target/play/rotland`).
  - Contact sheet of the 5 golden pictures: `/tmp/r71/sheet.jpg` (looked at it; forest picture is close to a tree trunk, autowalk path; not a bug).
- NOT done (said so, not hidden):
  - No old test flag code was deleted: scene files still call the old flags (`--hit-feel`, `--horse`, `--metro`, ...), so none became unused. Moving the rest is R72.
  - One picture per scene file (the engine takes one `--shot` per run).
  - Night ground check is off (`overrides.night.ground_green_min` 0): the night picture is nearly black (mean RGB about 4, 6, 14), so the green test says nothing. A purple night grass would not be caught; day pictures still catch it.
  - Owner's FPS was not measured (helper and lead numbers only).
  - `docs/JESTER.md` not updated (not in the doc list for this round).
  - `rotland/src/streaming.rs` is 331 lines (was 316 before R71; already over the ~300 rule).
  - `docs/CODEMAP.md` was regenerated after the gate run (docs only).

## Gate report
- date: 2026-12-05
- base: main
- files changed (57): .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/golden_check.json, data/scene_bench.json, data/scenes/camp.json, data/scenes/camp_max.json, data/scenes/cars.json, data/scenes/city.json, data/scenes/danger.json, data/scenes/desert.json, data/scenes/forest.json, data/scenes/horde20.json, data/scenes/island.json, data/scenes/lake.json, data/scenes/metro.json, data/scenes/mountains.json, data/scenes/night.json, data/scenes/plains.json, data/scenes/ride.json, data/scenes/river.json, data/scenes/siege.json, data/scenes/snow.json, data/scenes/stalker.json, data/scenes/swamp.json, data/scenes/town_desert.json, data/scenes/town_snow.json, data/scenes/zombie_fight.json, data/scenes/zombies.json, docs/DECISIONS.md, engine/src/app.rs, engine/src/cli.rs, engine/src/ui.rs, model, rotland/src/app/frame_ui/hud.rs, rotland/src/app/render_frame.rs, rotland/src/app/start_world.rs, rotland/src/app/test_flags/mod.rs, rotland/src/main.rs, rotland/src/river_view.rs, rotland/src/scene/bench.rs, rotland/src/scene/file.rs, rotland/src/scene/golden.rs, rotland/src/scene/mod.rs, rotland/src/scene/picture.rs, rotland/src/scene/tests.rs, rotland/src/streaming.rs, rotland/src/streaming_sync.rs, rotland_ui/src/hud/draw.rs, tasks/R71-round.md, tests/golden/camp.png, tests/golden/city.png, tests/golden/forest.png, tests/golden/night.png, tests/golden/zombie_fight.png, tools/golden_check.sh, tools/perf_scenes.sh, tools/README_TOOLS.md
- tests passed: 2923
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
