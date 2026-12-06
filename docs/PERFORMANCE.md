# Performance log

Frame-rate results for each speed round, newest first. The target is at least 30 FPS at 1080p on the owner's laptop (Intel i5-10310U, Intel UHD graphics), with 60 FPS as the goal.

How the numbers are made:
- Scene runs come from `tools/perf_scenes.sh` (the play build, `target/play/rotland`), one scene at a time, after a warm-up.
- "Avg FPS" is the average frame rate. "1% Low FPS" is the average of the slowest 1% of frames (a stutter measure).
- Older rounds (R30, R30.5) used the release build and other scene lengths; the table notes say which.

## R83 (2026-12-06, play + release builds, 1920x1080, 30 s per scene, horde tactics + learning)

Hardware: Intel i5-10310U, Intel UHD Graphics (Vulkan, Mesa), 14 GB RAM. Note on load: the laptop was busy during parts of these runs (`load average: 4.35, 5.40, 4.24` on `stress`; `1.87, 3.79, 3.84` on `crowds` + `siege100`).

### Stress + crowds (`tools/perf_scenes.sh`, play build) + `siege100` (release build)

| Set / Scene | Avg FPS | 1% Low FPS | Worst Frame (ms) | p95 (ms) | Draws (Shadow) | Target (>= 20 FPS) |
|---|---:|---:|---:|---:|---|---|
| stress / `zombies` | 46.8 | 10.0 | 161.4 | 34.8 | 68 (25) | PASS |
| stress / `horde20` | 51.9 | 29.0 | 174.6 | 25.5 | 69 (20) | PASS |
| stress / `metro` | 39.0 | 14.8 | 267.2 | 36.3 | 152 (43) | PASS |
| stress / `siege` | 56.0 | 23.6 | 289.5 | 25.1 | 95 (0) | PASS |
| stress / `night_camp` | 31.3 | 13.6 | 126.0 | 51.5 | 73 (0) | PASS |
| crowds / `crowd100` | 47.3 | 23.9 | 135.1 | 28.3 | 71 (32) | PASS |
| crowds / `crowd200` | 37.5 | 28.0 | 107.7 | 32.5 | 71 (32) | PASS |
| `siege100` (release, 1920x980) | 55.7 | 35.0 | — (p99 24.8) | 23.6 | 92 (0) | PASS |

Notes:
- `siege100` (`data/scenes/siege100.json`, 30 s, 100 night siege attackers, `game update (all)` 2.93 ms, `physics` 2.36 ms, `zombie moves` 1.70 ms, `zombie AI` 0.09 ms, `zombiesAlive` 52, `zombiesFar` 29): **55.7 avg FPS** (up from 47.0 in R81, well above the 20 FPS floor), with `SIEGE SPLIT focus=south pos=[N:4 E:14 S:20 W:14] targets=[N:23 E:25 S:27 W:25] climbers=2 climbed_over=3`.

## R81 (2026-12-06, release build, 1920x1080, 30 s per scene, far zombies kinematic LOD)

Hardware: Intel i5-10310U, Intel UHD Graphics (Vulkan, Mesa), 14 GB RAM. Real zombies beyond `enterDistanceM` (35 m; hysteresis back to near below `exitDistanceM` 28 m) skip `move_and_slide`, ORCA crowd push, and feeler raycasts, stepping kinematically every 2nd-4th tick with terrain snapping and `FlowField::is_cell_blocked` checks (`data/far_zombies.json`).

### Before vs After (crowds + new 100-zombie siege)

| Scene | Phase | Avg FPS | p99 frame ms | Game update ms | Physics ms | Zombie moves ms | Zombie AI ms | Zombie anim ms | Render submit ms | UI ms | Draw calls (shadow) | Alive (Far) at end |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|
| crowd100 | Before | 44.5 | 30.6 | 7.98 | 7.60 | 6.20 | 0.51 | 0.07 | 1.47 | 0.85 | 71 (32) | 40 (0) |
| crowd100 | After | 43.7 | 41.2 | 6.94 | 6.56 | 5.19 | 0.41 | 0.06 | 1.43 | 0.89 | 71 (32) | 40 (14) |
| crowd200 | Before | 30.5 | 42.9 | 15.55 | 15.22 | 13.14 | 1.18 | 0.10 | 1.45 | 0.98 | 71 (32) | 136 (0) |
| crowd200 | After | 34.3 | 35.4 | 12.73 | 12.42 | 10.64 | 0.90 | 0.09 | 1.27 | 0.86 | 71 (32) | 135 (48) |
| siege100 | After | 47.0 | 33.8 | 4.50 | 4.04 | 3.11 | 0.24 | 0.04 | 1.68 | 1.12 | 91 (0) | 52 (12) |

Notes:
- `tools/perf_scenes.sh --set crowds` (separate run): `crowd100` 46.3 avg FPS (1% low 32.0, p95 26.4 ms, 71 (32) draws); `crowd200` 25.8 avg FPS (1% low 16.5, p95 50.0 ms, 70 (32) draws). Load average varied during the session (1.94 before vs 7.66 right after release build during the first after-run).
- `siege100` (`data/scenes/siege100.json`, 100 night siege attackers arriving from 6 sides at 45-95 m): **47.0 avg FPS** (target >= 20 FPS).
- Stress scenes (`tools/perf_scenes.sh --set stress --seconds 30`): `zombies` 52.1, `horde20` 47.4, `metro` 39.5, `siege` 50.8, `night_camp` 30.3 avg FPS (all >= 20 FPS).
- Per-phase CPU ms show `zombie anim` (0.04-0.09 ms) and `render submit` (1.27-1.68 ms) are NOT the bottleneck; collision movement (`zombie moves`) remains the main CPU cost for near (< 28-35 m) zombies, and `surface acquire` (~11.4-12.2 ms) is the GPU/present wait. VAT texture work is not needed yet.

## R79 (2026-12-06, release build, 1920x1080, 30 s per scene, one run each)

Hardware: Intel i5-10310U, Intel UHD Graphics (Vulkan, Mesa), 14 GB RAM. Other programs were open (AI tools, builds), so numbers are rough. Command per scene: `target/release/rotland --scene=data/scenes/<scene>.json --no-picture --size=1920x1080 --warmup=2 --seconds=30`. Scene `crowd100` and `crowd200` are new: N zombies on a standing player, with `--god-mode` so the player survives the whole run.

CPU ms are per frame, averaged over the run (`cpuPhaseMsAvg` in each stats file). "physics" contains "zombie moves" (the zombie mover `move_and_slide`). "zombie AI" is the brains and crowd push; "zombie anim" the clip fades. GPU time is NOT measured: this Intel driver gave no GPU pass timers (`gpuPassMs` empty), so the GPU column is missing.

| Scene | Avg FPS | p99 frame ms | Game update ms | Physics ms | Zombie moves ms | Zombie AI ms | Zombie anim ms | Render submit ms | UI ms | Draw calls (shadow) | Zombies alive at end |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---:|
| crowd100 | 42.8 | 30 | 15.9 | 15.4 | 12.6 | 0.9 | 0.1 | 2.4 | 1.4 | 71 (32) | 39 |
| crowd200 | 23.1 | 52 | 34.9 | 34.2 | 30.1 | 2.2 | 0.1 | 2.5 | 1.5 | 71 (32) | 136 |
| zombies100 | 45.1 | 50 | 4.2 | 3.9 | 3.1 | 0.2 | 0.0 | 1.0 | 0.7 | 68 (25) | 13 |
| zombies200 | 28.9 | 100 | 17.9 | 17.5 | 15.3 | 0.8 | 0.1 | 1.6 | 1.6 | 69 (25) | 57 |
| zombies | 48.7 | 100 | 9.9 | 9.3 | 7.4 | 0.2 | 0.0 | 2.6 | 2.2 | 69 (24) | 8 |
| horde20 | 65.4 | 20 | 5.9 | 5.3 | 3.7 | 0.2 | 0.0 | 2.7 | 1.5 | 69 (20) | 8 |
| metro | 45.7 | 93 | 2.0 | 1.2 | 0.4 | 0.0 | 0.0 | 3.4 | 2.7 | 155 (40) | 7 |
| siege | 66.1 | 19 | 5.6 | 5.1 | 3.3 | 0.3 | 0.0 | 2.6 | 2.0 | 95 (0) | 24 |
| night_camp | 42.7 | 42 | 3.5 | 3.0 | 1.3 | 0.1 | 0.0 | 2.0 | 1.3 | 73 (0) | 24 |

Notes:
- `zombies100` and `zombies200` (autowalk town walk) lose most of their zombies within 30 s as the player walks away (no kills, 13 and 57 left). They are not a steady 100 or 200 crowd, so use `crowd100` and `crowd200` for the answer.
- `p99 frame ms` of 100 is the same cap seen in older runs, not a real 100 ms frame in every case.
- Single runs, other programs open: expect about +/- 10% between runs.

**Answer 1: do 100 real zombies already run at average FPS >= 20?** Yes. `crowd100` averages 42.8 FPS (23 ms per frame) with 100 zombies round the player. `crowd200` averages 23.1 FPS, just over the floor.

**Answer 2: what costs most, AI, animation or drawing?** Neither AI nor animation. The biggest cost is zombie movement: `zombie moves` (the per-zombie collision mover) takes 12.6 ms of the 23 ms frame at 100 zombies and 30.1 ms of 43 ms at 200. Zombie AI is 0.9 ms and animation 0.1 ms. Drawing on the CPU (render submit) is 2.4 ms. GPU cost is unknown (not measured).

**Decision for R81 and R82 (VAT far zombies):** R81 and R82 **shrink to one round**, and VAT is not the first fix. Baked animation (VAT) would save about 0.1 ms of animation, and drawing is only 2.4 ms of CPU submit. The real lever is far zombies that skip the per-zombie collision mover (group movement from R80, or cheap far steps) so that only the zombies near the player pay for `move_and_slide`. Do VAT only if a GPU timer later shows drawing as the limit.

Also measured in R79: `horde20` 65.4, `zombies` 48.7 (walk), `metro` 45.7, `siege` 66.1, `night_camp` 42.7 (all >= 20). Earlier R78 helper numbers were 53, 63, 46, 71, 42.

## R37 (2026-11-26, play build, 20 s per scene)

| Scene | Avg FPS | 1% Low FPS |
|---|---:|---:|
| camp | 108.1 | 71.1 |
| forest | 74.7 | 44.1 |
| city | 68.4 | 16.8 |
| night | 93.0 | 23.8 |
| zombies | 86.0 | 43.6 |

## R35 (all-out detail, `tools/perf_scenes.sh --set all --seconds 20 --bin target/play/rotland`)

### Before (R34 baseline)

| Scene | Avg FPS | 1% Low FPS | Worst Frame (ms) | p95 (ms) | Draws (Shadow) |
|---|---|---|---|---|---|
| camp | 137.6 | 33.7 | 136.8 | 9.9 | 58 (24) |
| forest | 106.3 | 45.0 | 165.8 | 12.9 | 71 (19) |
| city | 103.4 | 31.7 | 241.7 | 15.3 | 61 (26) |
| night | 127.3 | 37.9 | 158.4 | 10.9 | 60 (0) |
| zombies | 93.8 | 32.7 | 106.4 | 16.6 | 51 (18) |
| desert | 162.6 | 44.6 | 138.9 | 10.2 | 39 (14) |
| snow | 133.4 | 31.3 | 148.8 | 13.0 | 48 (18) |
| swamp | 141.8 | 42.4 | 144.6 | 11.8 | 49 (20) |
| mountains | 131.5 | 44.2 | 164.9 | 12.0 | 45 (19) |
| town_desert | 125.0 | 42.4 | 138.7 | 12.6 | 50 (20) |
| town_snow | 115.5 | 43.8 | 249.3 | 13.9 | 47 (23) |

### After (R35 all-out detail, tuned `data/ground_detail.json`)

| Scene | Avg FPS | 1% Low FPS | Worst Frame (ms) | p95 (ms) | Draws (Shadow) |
|---|---|---|---|---|---|
| camp | 123.4 | 47.6 | 115.9 | 12.1 | 60 (24) |
| forest | 86.9 | 34.1 | 155.7 | 15.7 | 71 (19) |
| city | 97.7 | 34.2 | 166.9 | 16.2 | 62 (26) |
| night | 128.0 | 56.4 | 154.2 | 11.4 | 61 (0) |
| zombies | 68.7 | 25.7 | 109.4 | 21.3 | 52 (18) |
| desert | 121.7 | 34.6 | 216.5 | 14.2 | 40 (14) |
| snow | 113.1 | 36.3 | 148.7 | 15.7 | 46 (19) |
| swamp | 93.0 | 27.7 | 172.3 | 18.7 | 52 (21) |
| mountains | 97.9 | 29.1 | 194.3 | 16.9 | 48 (19) |
| town_desert | 107.7 | 37.9 | 186.0 | 15.4 | 65 (33) |
| town_snow | 75.3 | 26.5 | 233.2 | 21.9 | 59 (33) |

## R34 (forest and culling speed work, `target/play/rotland`, 20 s per scene)

### Before (Phase 0 baseline)

| Scene | Avg FPS | 1% Low FPS | Worst Frame (ms) | p95 (ms) | Draws (Shadow) |
|---|---|---|---|---|---|
| camp | 132.7 | 52.8 | 100.0 | 11.7 | 56 (27) |
| forest | 86.7 | 25.6 | 100.0 | 20.7 | 75 (21) |
| city | 100.5 | 24.9 | 153.7 | 16.6 | 61 (31) |
| night | 146.2 | 68.9 | 214.4 | 9.4 | 61 (0) |
| zombies | 102.0 | 37.8 | 103.9 | 14.7 | 53 (22) |
| desert | 169.8 | 58.2 | 120.2 | 8.9 | 37 (14) |
| snow | 139.6 | 40.5 | 130.4 | 11.2 | 43 (18) |
| swamp | 154.5 | 47.6 | 169.1 | 10.1 | 49 (21) |
| mountains | 143.8 | 47.6 | 136.6 | 10.2 | 46 (20) |
| town_desert | 140.9 | 53.3 | 128.1 | 11.0 | 51 (22) |
| town_snow | 120.8 | 45.2 | 133.6 | 12.8 | 48 (23) |

### After (post-gate)

| Scene | Avg FPS | 1% Low FPS | Worst Frame (ms) | p95 (ms) | Draws (Shadow) |
|---|---|---|---|---|---|
| camp | 137.6 | 33.7 | 136.8 | 9.9 | 58 (24) |
| forest | 106.3 | 45.0 | 165.8 | 12.9 | 71 (19) |
| city | 103.4 | 31.7 | 241.7 | 15.3 | 61 (26) |
| night | 127.3 | 37.9 | 158.4 | 10.9 | 60 (0) |
| zombies | 93.8 | 32.7 | 106.4 | 16.6 | 51 (18) |
| desert | 162.6 | 44.6 | 138.9 | 10.2 | 39 (14) |
| snow | 133.4 | 31.3 | 148.8 | 13.0 | 48 (18) |
| swamp | 141.8 | 42.4 | 144.6 | 11.8 | 49 (20) |
| mountains | 131.5 | 44.2 | 164.9 | 12.0 | 45 (19) |
| town_desert | 125.0 | 42.4 | 138.7 | 12.6 | 50 (20) |
| town_snow | 115.5 | 43.8 | 249.3 | 13.9 | 47 (23) |

## R30.5 (speed round, release build, 30 s per scene; play profile checked separately)

Hardware: Intel i5-10310U, Intel UHD Graphics (Vulkan, Mesa), 14 GB RAM, 1920x986.

### Before (main, release build)

| Scene | Avg FPS | 1% Low FPS | Worst Frame (ms) | p95 (ms) | Draws (Shadow) |
|---|---:|---:|---:|---:|---|
| camp | 120.3 | 45.5 | 100.0 | 11.8 | 56 (27) |
| forest | 73.4 | 24.8 | 100.0 | 23.4 | 75 (21) |
| city | 83.4 | 20.3 | 100.0 | 17.4 | 60 (34) |
| night | 141.4 | 64.3 | 105.0 | 9.7 | 63 (0) |
| zombies | 90.0 | 35.5 | 100.0 | 16.0 | 61 (22) |

Diagnosis: the forest scene is GPU-bound. At half resolution (`--scale=0.5`) it went from 73.4 to 131.0 avg FPS (1% low 24.8 to 70.7). Night (no shadow draws) runs much faster than city in the same spot.

### After (release build)

| Scene | Avg FPS | 1% Low FPS | Worst Frame (ms) | p95 (ms) | Draws (Shadow) |
|---|---:|---:|---:|---:|---|
| camp | 151.4 | 77.6 | 100.0 | 8.0 | 56 (27) |
| forest | 103.4 | 55.1 | 100.0 | 13.9 | 75 (21) |
| city | 107.8 | 53.3 | 142.3 | 12.5 | 62 (30) |
| night | 155.7 | 89.0 | 100.0 | 8.3 | 62 (0) |
| zombies | 121.3 | 51.6 | 100.0 | 13.3 | 62 (21) |

Play profile (`forest`, 15 s): 114.0 avg FPS, 66.5 1% low, 10.23 ms p95.

## R30 (stutter investigation, release build, 40 s autowalk run)

Measured with the built-in `--spikes` log and the `--stats` summary.

| Measure | Before | After |
|---|---:|---:|
| Avg FPS | 117.7 | 138.4 |
| Worst 1% FPS | 31.9 | 54.2 |
| p95 frame (ms) | 14.54 | 10.29 |
| Frames over 20 ms | 148 | 39 |
| Frames over 33 ms | 26 | 10 |
| Max "world streaming" phase (ms) | 25.56 | 2.80 |

Main causes fixed: the physics broad phase was rebuilt once per collider during chunk loading (now deferred to one rebuild per frame), and chunk uploads were spread out (1 per frame). The remaining slow frames came from swapchain acquire stalls on the Intel driver, which were left alone.
