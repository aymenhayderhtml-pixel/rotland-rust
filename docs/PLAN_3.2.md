# v3.2 plan: the big speed run (owner OK 2026-12-17)

Owner: "other games (Skyrim) run better on my PC". Main problem: **low FPS** (not stutter, not input lag).
**Goal: steady 60 FPS average** on the owner laptop (i5-10310U, Intel UHD, 1080p), keeping near detail.
This replaces the "20 FPS is enough" rule for v3.2. Far things may get simpler if it is hard to see.

Helpers: **Claude Haiku 5.5 subagents** (owner choice 2026-12-17). One game runner at a time (GPU).
One phase at a time; owner OK between phases; no push without OK.

## Phase 0: measure (no code changes)
- Fresh numbers: `tools/perf_scenes.sh --set all` + `--set stress`, dist build, short runs.
- GPU time per pass (engine/src/gpu_timing.rs) and CPU time per system (`--stats`) in the worst scenes.
- Half-resolution check (`--scale 0.5`) on 3 scenes: GPU-bound or CPU-bound?
- Output: `docs/PERF_3.2.md` with a top-10 cost list. Spare budget spots (ocean, lake, plains) go to `docs/PLAN_4.0.md`.

## Phase 1: graphics: DONE 2026-12-17 (results: PERF_3.2.md section 7)
Cheaper far models (LOD, flat impostors), skip unseen things (culling), cheaper shadows (fewer cascades, far shadows
updated less often), render scale + sharpen, grass/clutter distance per preset, fewer draw calls.

## Phase 2: logic
First: why physics takes 6-15 ms per frame (it also steals heat budget from the graphics chip). Far zombies/animals think less often, region sim spread over frames, more CPU cores, no per-frame allocations.

## Phase 3: leftover stutters
Log frames over 50 ms, fix the biggest causes.

## Phase 4: owner check
Owner plays and compares; tune a "Laptop" graphics preset to the owner machine.
