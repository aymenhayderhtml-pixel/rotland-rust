# PERF 3.2 Phase 0: measured speed (2026-12-17)

Build: `cargo build --release -p rotland` (7 min 18 s, rustc 1.100.1). Machine: i5-10310U, Intel UHD (CML GT2), 1920x1080 window, no picture.
Runs: `tools/hidden.sh` with `--no-picture --warmup=2 --seconds=12`, scratch saves. One run at a time (heavy lock).
Target: steady 60 FPS average. Correction (Phase 1): GPU timers DO work on this laptop; build with `--features engine/gpu-profiler` and read `gpuPassMs`.
Caveat: 12 s runs; "1% low" and "p99" include load hitches (many scenes show p99 near 100 ms), so trust avg FPS first.

## 1. All scenes, default settings (High preset)

| Scene | Avg FPS | 1% low FPS | p99 ms | Draws (shadow) |
|---|---|---|---|---|
| night_camp | 25.8 | 10.0 | 100.0 | 164 (0) |
| forest | 36.9 | 10.0 | 100.0 | 175 (35) |
| city | 37.9 | 10.1 | 91.6 | 23 (23) |
| camp | 38.6 | 10.0 | 100.0 | 166 (38) |
| night | 41.7 | 10.0 | 100.0 | 31 (0) |
| zombies | 40.0 | 10.2 | 80.2 | 164 (33) |
| metro | 37.3 | 11.3 | 59.5 | 345 (56) |
| plains | 44.7 | 13.7 | 40.6 | 165 (24) |
| island | 43.9 | 13.0 | 58.7 | 166 (28) |
| horde20 | 47.3 | 12.9 | 57.5 | 156 (19) |
| siege | 46.9 | 11.4 | 60.4 | 198 (0) |
| swamp | 47.9 | 11.5 | 70.9 | 102 (16) |
| mountains | 47.7 | 12.8 | 40.4 | 107 (22) |
| snow | 50.8 | 12.9 | 52.8 | 96 (15) |
| town_desert | 50.6 | 19.7 | 38.3 | 131 (40) |
| lake | 52.5 | 14.8 | 44.5 | 147 (27) |
| river | 56.4 | 13.1 | 45.7 | 122 (18) |
| town_snow | 56.5 | 14.4 | 46.3 | 130 (38) |
| desert | 58.3 | 20.4 | 32.7 | 106 (9) |

Every scene is below 60 FPS on average. The closest are `desert` (58.3) and `town_snow` (56.5).

## 2. CPU phases (ms per frame, `cpuPhaseMsAvg`)

Phases can overlap (parent "game update (all)" contains physics, nav, sim rest), so do not add them up.
"surface acquire" is the wait for the GPU to free a frame: it is large in every scene, so the GPU is the limit.

| Scene | Top phases (ms) |
|---|---|
| night_camp | surface acquire 24.3, game update 5.9, physics 5.2, sim rest 3.8, nav 3.8, render submit 2.0 |
| forest | surface acquire 9.0, game update 6.5, physics 6.5, sim rest 3.6, nav 3.5, render submit 2.5 |
| city | surface acquire 12.0, game update 10.0, physics 9.4, cars 3.9, sim rest 3.4, nav 3.2 |
| camp | surface acquire 11.2, game update 5.8, physics 4.8, sim rest 3.3, nav 3.2, render submit 2.4 |
| zombies | game update 8.2, physics 7.5, zombie core 6.1, surface acquire 4.4, zombie moves 3.0, ragdoll 2.5 |
| metro | surface acquire 11.3, render submit 3.3, game update 2.3, ui/egui 2.0, physics 1.7 |
| horde20 | surface acquire 5.8, game update 3.6, physics 3.1, render submit 2.4, zombie core 2.0 |

## 3. Half resolution (`--scale 0.5`) on the 3 slowest scenes

| Scene | Default avg FPS | Scale 0.5 avg FPS | Gain |
|---|---|---|---|
| night_camp | 25.8 | 42.5 | +65% |
| forest | 36.9 | 50.8 | +38% |
| city | 37.9 | 63.8 | +68% |

Big gain at half pixels: the frame is GPU fill/shading bound (CPU alone would not change).

## 4. Feature-off results (existing presets only; no code added)

Settings from `data/graphics_presets.json`: Low = no shadows, render scale 0.6, ground density 0.5, no glow, fog 120-190 m. Medium = shadows, scale 0.75, density 0.75, glow on.

| Scene | High | Medium | Low |
|---|---|---|---|
| night_camp | 25.8 | 42.6 | 57.9 |
| forest | 36.9 | 65.1 | 83.4 |
| city | 37.9 | 50.1 | 58.7 |

Notes:
- Low gives +55% to +126%. Its render size was 1152x608 for city and night_camp, but forest stayed at 1920x1013 (scene render scale not applied there), so forest's gain is from the other switches.
- Single switches (shadows only, glow only, clutter only, view distance only) are not reachable without code or a settings edit. Not measured; the Low/Medium split is the only feature split we have.

## 5. TOP 10 costs (ranked)

1. **Full-resolution GPU fill** (all scenes; night_camp 24 ms wait). Fix: dynamic render scale that holds 60 FPS, plus sharpen.
2. **Shadows** (23-56 shadow draws per frame in city, forest, camp, metro). Fix: fewer cascades, far shadows refreshed every 2-3 frames.
3. **Ground clutter and grass density** (High density 3.0 vs Low 0.5; forest Low = 83 FPS). Fix: density per distance band, lower far density.
4. **Detail distance on High** (`lodDistanceScale` 3.0, load radius 6). Fix: lower LOD scale for props, impostors beyond 60 m.
5. **Glow / post effects** (Medium and High only). Fix: half-res bloom. Not isolated yet.
6. **Metro draw calls** (345 per frame). Fix: merge static props into instanced batches.
7. **Physics CPU** (city 9.4 ms, zombies 7.5 ms, forest 6.5 ms). Fix: sleep idle bodies, fewer colliders in far chunks.
8. **Zombie core and moves** (zombies scene 6.1 + 3.0 ms). Fix: far zombies think at 2-5 Hz (`data/far_zombies.json` tick strides).
9. **Nav** (3.2-3.8 ms in every town/camp scene). Fix: spread path requests over frames, cap per frame.
10. **Cars and sim rest** (city cars 3.9 ms, sim rest 3.4-3.8 ms). Fix: LOD the parked cars, spread region sim over frames.

## 6. Spare budget (scenes at or near 60)

- Lake 52.5, river 56.4, desert 58.3, plains 44.7 FPS: no real headroom yet.
- Forest on the Low preset: 83.4 FPS, spare only if Low becomes the chosen preset.
- Ocean: not in `data/scenes`, not measured.
- Written to docs/PLAN_4.0.md under "Spare triangle budget".

## Next step

Phase 1 should start with items 1-4 (render scale and shadows are the biggest GPU costs). Isolate glow and clutter with a settings edit in Phase 1 before deciding.


## 7. Phase 1 results (2026-12-17)

How to measure here (learned the hard way):
- **Heat decides more than the code.** The same build gave 52 and 27 FPS in the city, the low one right after a compile.
  Pause 12-20 s before each run, alternate old/new/new/old, never measure right after a build.
- Compare `world 3D` ms divided by `post tonemap` ms (post is the same work every frame, so heat cancels out).
- `--seconds` includes `--warmup`. Charger or battery made no clear difference.

1080p, High preset, old and new code with the same GPU timers (night camp, city, metro: one pair; the others: two runs each):

| Scene | FPS before | FPS after | Drawing cost (world/post) |
|---|---:|---:|---|
| night_camp | 26 | 51 | lamps fixed |
| city | 43 | 60 | 3.5 -> 2.85 |
| metro | 34 | 46 | 5.5 -> 4.6 |
| camp | 58 | 62 | 2.95 -> 2.56 |
| forest | 54 | 54 | 3.68 -> 3.21 |
| zombies | 44 | 45 | 3.65 -> 3.38 |

Kept:
- **Lamp grid** (`engine/src/render/lit/lamp_grid.rs`): a pixel checks only the lamps that reach its patch of ground, not all 32. Same picture.
- **Draw order**: objects before ground (-5 to -8% drawing). Same picture.
- **Depth-first pass** in scenes of at most 400k triangles (city -20%); it costs +15% in forest/camp, so it stays off there.
- **`detailDistanceScale` 2.0** (High): the full model is kept 2x instead of 3x the base distance; how far things are seen is unchanged.
- **Automatic far versions for props** that had only one model (leaf piles, weeds, vines, cars...): metro 3.1M -> 1.6M triangles.
- Old bug fixed: when the grass limit was reached, random squares near the player stayed bald. Now the farthest grass is dropped.

Tried and dropped: near-to-far sorting (no gain), smaller HDR format Rg11b10 (no gain), render scale 0.85 / 0.75 (slower or equal: the
upscaler costs more than it saves).

Left for 60 FPS: metro (46), night camp (51), forest (54), zombies (45). The processor and graphics chip share one heat budget, so the
6-15 ms of physics per frame (Phase 2) also slows the drawing.
