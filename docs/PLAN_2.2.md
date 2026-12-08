# Rotland v2.2 plan: draw what I look at (started 2026-12-08)

Owner idea: draw far and detailed where the camera looks; cheap or nothing outside the view.
Things behind the player stay **loaded** (no stutter or pop-in when turning), they are just not drawn.

**Owner choice (2026-12-08): "see farther + more detail at the same FPS"** (not "more FPS").
Saved time is spent on view distance and near detail, while the changed scene keeps **average FPS >= 20** at 1080p.

Helpers: OpenCode SubQ Savant (one per step, own worktree). Claude reviews every change, runs
`tools/merge_wave.sh check`, looks at the pictures, measures FPS, commits and pushes per step.
Outside code: MIT / Apache-2.0 / BSD / zlib only, logged in `docs/DECISIONS.md`; ask the owner before GPL or unclear.

## Step 1: measurements before any change (2026-12-08, commit b79d9869)

Release build with `--features engine/gpu-profiler`, hidden screen, 1920x1080 window (1920x1013 render), 3 s warm-up, 20 s,
scene files `data/scenes/{forest,city,metro}.json`. Two runs each (the laptop's CPU and GPU share one power/heat budget,
so runs vary 20-30%). CPU = game update + render submit + UI; GPU = all timed GPU passes.

| Scene | avg FPS (run 2 / run 3) | CPU ms (update) | GPU ms (world 3D / shadows+other / post) | Draw calls (shadow) | Triangles (shadow) | Placed models | Limited by |
|---|---|---|---|---|---|---|---|
| forest | 32.9 / 45.8 | 20.0 / 13.5 (18.0 / 12.0) | 33.9 / 24.1 (21.4-14.6 / 5.6-4.1 / 5.2-3.8) | 90 (26) | 546k (279k) | 8731 | **GPU** |
| city | 22.7 / 28.0 | 43.7 / 33.9 (38.8 / 30.2) | 38.0 / 29.6 (23.2-18.0 / 6.6-5.1 / 5.6-4.3) | 66 (28) | 522k (449k) | 1852 | **CPU** (game update) |
| metro | 29.1 / 31.3 | 8.8 / 8.9 (3.7 / 3.6) | 39.7 / 35.4 (28.4-24.8 / 4.9-4.5 / 4.7-4.3) | 156 (45) | 910k (444k) | 7440 | **GPU** |

Findings:
- Forest and metro wait on the graphics chip. Metro sends ~910k triangles per frame: the best target for occlusion (buildings hide buildings).
- City waits on the CPU: the game update (labelled "physics", but it covers the whole `update_sim`) takes 30-39 ms. Not drawing: the cause must be found (step 2 adds finer timers).
- Shadows draw 280-450k triangles: near-only shadow casters (step 6) save a lot.
- Old numbers (R34, Nov 2026: forest ~100 FPS) are not comparable: much more detail since.
- A first forest run right after a big build gave 15 FPS (machine swapping): measure only on a quiet machine.

Today's view: chunks are 64 m, High loads radius 3 (about 190-220 m), fog 120 -> 190 m.

## Steps (one helper each, in order)

| Step | What | Main files | Done when |
|---|---|---|---|
| 2 | **Prop grid + CPU timers.** Placed models live per 64 m chunk; split each chunk into cells (16 m, `data/view_culling.json`) with a bounding box; test the box against the camera frustum (and the sun frustum for shadows) and skip whole cells without looping their objects. Finer CPU timers inside `update_sim` so the city 30 ms is explained. | `rotland/src/props/`, `rotland/src/app/render_frame/world_props.rs`, `rotland/src/app/frame_sim.rs` | Same pictures; CPU submit time lower; city CPU cost named |
| 3 | **Occlusion culling (city, metro).** Small CPU depth picture of big building boxes (occluders) each frame; cells and buildings fully hidden behind them are not drawn. Conservative: never hides something visible. | new `rotland/src/view_cull/`, engine `render/` | Metro triangles drop a lot, pictures the same |
| 4 | **Far view.** Low-detail far terrain ring beyond the loaded chunks, tree and building stand-ins (impostor cards / merged far blocks), fog pushed much farther (numbers in data). | `rotland/src/far_view/`, `tools/blender` or baker for impostors | View distance much longer, avg FPS >= 20 |
| 5 | **Near detail.** Denser grass and clutter close to the camera; sharper near shadows. | `rotland/src/ground_detail*`, `engine/src/render/shadow.rs` | Richer close-up pictures, avg FPS >= 20 |
| 6 | **Near-only shadows + cheap far zombies.** Only near objects cast shadows; far or off-screen zombies update their animation less often (they still move and chase). | `rotland/src/props/library.rs`, zombie animation | Shadow triangles drop; zombies behave the same |

Each step: before/after FPS (same scene, two runs), before/after pictures, `tools/merge_wave.sh check` clean, commit + push.

## Results

**Builds (2026-12-08):** flint adopted (owner request), see DECISIONS 2026-12-08: edits rebuild ~35-45% faster.

**Step 2 (merged ad5042a2):** chunks' models grouped in 16 m cells (`data/view_culling.json`); whole cells outside the camera and sun views are skipped. A random test proves the same objects are drawn as before; forest picture before/after identical. Batching (render submit) was only ~2 ms before, so FPS did not move (forest 27/27, city 18/28, metro 20/31 avg FPS, noisy); the grid is groundwork for the far view (many more objects).
New CPU timers found the real city/forest CPU cost: **the path-finding map (navmesh, R90) takes 24 ms (city) to 30-40 ms (forest) of main-thread time every frame** in `NavPlay::update` after `update_focus`. Step 2b fixes it.

**Step 2b (merged 92e4310e + 6ed7c8e2):** empty path tiles were requested again every frame; fixed (tests). It was not the main cost.
Real cause (Claude, timers): the forest and city scene files run with `fixed_dt`, so the path map builds one tile per frame on the main thread (25-45 ms each), and loading 49 chunks queues **361 tiles** while only ~49 are needed (72 m radius). In normal play the build is in the background, but preparing each tile still takes ~25 ms on the main thread, and far tiles are queued after every chunk load. Note: forest/city benchmark numbers since R90 include this cost. Step 2c: queue only near tiles, make tile preparation cheap.

**Step 2c (merged aa05501a):** path tiles are queued only within the active radius (+1 tile); far changes wait until the player comes near; tile preparation asks the physics broad-phase for nearby colliders only (2000 colliders: 0.53 -> 0.05 ms). After (release, 2 runs, fixed-dt scene files):

| Scene | avg FPS before (step 2) | avg FPS after | path-map CPU ms/frame before -> after |
|---|---|---|---|
| forest | 27.4 / 26.8 | **36.1 / 42.6** | 26-28 -> 9-10 |
| city | 18.3 / 27.6 | **23.7 / 45.2** | 32-47 -> 10-15 |
| metro | 19.9 / 31.1 | 30.5 / 29.6 | 3-4 -> 0.3-0.5 |

The 9-15 ms left is the tile build itself, which runs on the main thread only in fixed-dt runs (scene files); in normal play it runs in the background worker. Forest and metro are now GPU-limited (world 3D 20-32 ms): steps 3-6 work there.

## Owner goal from 2026-12-08: best quality at 30 FPS average (Claude + Haiku, steps T1-T6)
Measured with `tools/fps5.sh` (5 areas, real-play wall clock, 1920x1080, release, cool machine; average FPS only).
A hot laptop is ~30% slower, so the worst area is kept at ~40+ on a cool machine (= ~30 hot).

- **T1** indexed meshes + flat normals from screen derivatives (4-5x fewer vertices).
- **T2** meshoptimizer vertex-cache order for all meshes; automatic far levels for characters; near-only character shadows.
- **T3** view distance is a graphics setting (fog, LOD distance scale, load radius up to 8).
- **T4** occlusion fixes (little gain: the GPU cost is triangles, not overdraw).
- **T5** stutter fixes found with `--spikes`: ground clutter was remade (~70 ms) every time a chunk loaded; the far skyline was remade (~26 ms) per chunk. Lobby / tower-interior / subway models stop drawing past 20-30 m (`rangeCaps`).
- **T6** the freed time spent on detail (High preset): detailed models 3.0x as far (`lodDistanceScale`), ground clutter 3.0x (`groundDensity`), load radius 6 (384 m), fog 260-400 m. Shadows stay at 70 m (100 m made blocky far shadow edges).

| Area | v2.1 start | after T2 | after T5 (stutter fixed) | **T6 final** | triangles final |
|---|---|---|---|---|---|
| forest | ~43 | 83* | 65 | **55** | 1.06M |
| city | ~43 | - | 72 | **66** | 0.85M |
| metro | ~33 | 67* | 54 | **44** | 2.98M |
| camp | ~47 | - | 74 | **66** | 0.65M |
| zombies | ~25 | 75* | 60 | **53** | 1.10M |

\* T2 numbers were at the old, shorter view distance (load radius 3, fog 190 m).
