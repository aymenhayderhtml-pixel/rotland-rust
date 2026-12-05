# Locked after R61 (owner, 2026-12-05)

**Read this before planning anything after R61.** These choices are locked by the owner.

## Locked
1. **R61 finishes as planned.** The helpers working on R61 are not stopped or changed.
2. **R62 to R69 are removed** (Field contracts, Ranks, Harsh biomes, Town outposts A/B, Signal Fire A/B, Difficulty + polish). Do not start them. Their rows in `docs/PLAN_1.3.md` stay as history only.
3. **Next is one new big update**, planned with the owner in a weekly review (Opus, high thinking). Nothing in it is decided yet.
4. **The big update is about large improvements from any source**: free code, ideas, tools, art, ways of working. One source under discussion: **parts of the Bevy engine** (free Rust code, MIT or Apache 2.0 licence).
5. **No code or task files** for the new update until the owner OKs `docs/PLAN_2.0.md`.
6. **Graphics upgrade agreed in principle** (details below). Starts only after R61 is merged. Owner is open to a new colour look, picked from side-by-side pictures.
7. **Free-code list and order agreed** (owner, 2026-12-05; details below). Owner is fine mixing free outside models with Rotland's own Blender models.
8. **Extra features agreed** (owner, 2026-12-05): all 9 in "Extra features" below. Safety items 1-2 come before any graphics work.
9. **Dev tools for AI helpers agreed** (owner, 2026-12-05, with an outside AI review): see "Dev tools" below. Phase A and B come before the graphics work, together with picture checks and save backups.
10. **Everything in this file is in the new big update** (owner, 2026-12-05: "can we do all"): graphics, free code, extra features, dev tools and all smart systems. The phase order is below. Wound gore level is still the owner's choice.

## Done after R61 (2026-12-05)
- `docs/STATUS.md` "Next": replace the R62 line with "R62-R69 removed; new big update being planned (see `docs/LOCKED_AFTER_R61.md`)".
- `docs/PLAN_1.3.md`: mark R62-R69 as removed.
- `docs/DECISIONS.md`: add a row for this change.
- `docs/IDEAS_HORDE.md` (giant horde idea) is still only an idea; discuss it as part of the new update.
- Round split written: `docs/PLAN_2.0.md` (R70-R96), waiting for the owner's OK.

## Still in force
- Laptop target: at least 20 FPS average at 1080p on integrated Intel graphics, detail first.
- Only use code whose licence does not force the owner to share Rotland's code (MIT, Apache 2.0, BSD, zlib, CC0 are fine; GPL is not). Write down the credit each one needs.

## Graphics upgrade plan (from an outside AI review + Claude, 2026-12-05)
Owner agreed with the review. Do not start until R61 is merged. Haiku helpers write the code; owner picks the colour look.

**Order (owner agreed 2026-12-05):** 1) speed meter, 2) bright-light image + glow + colour style, 3) sharp upscale (FSR 1), 4) small lights, 5) zombie crowd spread + bullet holes, 6) 200-zombie speed test, then cheap far zombies (VAT), 7) path finding later. Smooth edges (FXAA) goes with step 2; grass/clutter instancing after step 4.

**Never:** switch to Bevy, Bevy's ECS or animation system, Bevy's render graph, `naga_oil` imports, MSAA, SSAO, clustered/froxel lighting, point-light shadows.

### Step 1: HDR + tonemap + bloom + FXAA
- HDR frame target `Rg11b10Ufloat` if the GPU has `RG11B10UFLOAT_RENDERABLE` (request it in `engine/src/gpu.rs`, today `required_features` is empty); else `Rgba16Float`. Today: `COLOR_FORMAT = Rgba8UnormSrgb` in `engine/src/target.rs:14`.
- Move the tonemap out of the 4 shaders that do it today (`filmic()` in `lit.wgsl`, `sky.wgsl`, `water.wgsl`, `weather.wgsl`) and night vision (`apply_nvg` in `lit.wgsl`) into one new post pass (`engine/src/render/post.rs` + `post.wgsl`) that writes an LDR `Rgba8UnormSrgb` image. Screenshots (`engine/src/capture.rs`) read that LDR image. `Blit` keeps the render-scale stretch. egui is unaffected.
- Other pipelines drawing into the frame target must switch format: `rotland/src/sky_play.rs`, `rotland/src/boat_lid_pass.rs`, `rotland/src/weather_play.rs`.
- First keep today's Godot filmic curve in the post pass and compare pictures (must match; ground stays green). Then add ACES fitted (pure math) and an AgX option. Note: Bevy's AgX uses a 3D LUT file, not pure math; a math-only AgX needs its own licence check. Owner picks from forest/camp/night pictures.
- Bloom: copy only the WGSL math of Bevy's mip-chain bloom (Jimenez 13-tap down, tent up), 4-5 mips, strength in `data/`, off on Low preset.
- FXAA: single pass after tonemap; check the licence header of Bevy's `fxaa.wgsl` (based on NVIDIA FXAA 3.11) before porting. On/off in graphics settings.
- FPS check: camp, forest, night each average >= 20 at 1080p.

### Step 2: small lights
- CPU list of the nearest 16-32 point/spot lights, distance-sorted, in one uniform/storage buffer. Borrow only Bevy's attenuation and spot-cone WGSL math. Sun shadows only (maybe one spotlight shadow later).
- `game` crates stay free of render code: lights are plain data (position, colour, radius, cone) that `engine` reads.

### Step 3: many copies at once
- 3A: plain wgpu instancing (`VertexStepMode::Instance`) for grass, bushes, debris. No Bevy code needed.
- 3B: big zombie hordes: first a benchmark with 200+ zombies that separates CPU cost (animation, AI) from GPU draw cost; then design animation LOD or GPU skinning / vertex animation textures. See `docs/IDEAS_HORDE.md`.

### Credits
Bevy is MIT or Apache 2.0: keep its copyright notice and licence text in a credits file for every copied piece.

## Free code list (checked by Haiku helpers on the web and in the code, 2026-12-05)
Facts found in the code: models have no GPU textures (vertex colours only; the baker bakes texture colours into vertices, `baker/src/mesh.rs`); render scale exists (Low 0.6, Medium 0.75, High 1.0 in `data/graphics_presets.json`) with a plain stretch; no GPU timing exists (`engine/src/timing.rs` is CPU only); free zombies have no push-apart (only horde formations, `game_zombie/src/horde/boids.rs`); blood splats and explosion scorch exist, no bullet holes; trees/buildings/bushes already have LODs with dither fade; rig is 22 bones (zombies) / 30 bones (people), rigid weights, A-pose (`docs/RIG_CONTRACT.md`).

| # | What | Gives | Work | Licence / credit |
|---|---|---|---|---|
| 1 | Speed meter: `wgpu-profiler` 0.28 (needs wgpu 30: yes) + `tracy-client` 0.19 | GPU time per pass + CPU timeline; dev builds only | Small | MIT OR Apache-2.0; keep notice if shipped |
| 2 | Sharp upscale: AMD FidelityFX FSR 1.0 (EASU + RCAS), WGSL from github.com/pmndrs/upscaler or ported from github.com/GPUOpen-Effects/FidelityFX-FSR | Low/Medium presets look sharp instead of blurry; runs after tonemap, HUD stays full size | Small | MIT; keep AMD's copyright + MIT text (read the pmndrs LICENSE file before copying) |
| 3 | Crowd spread: `dodgy_2d` 0.5.5 (github.com/andriyDev/dodgy) | Free zombies flow around each other instead of stacking | Small | MIT OR Apache-2.0; keep notice |
| 4 | Bullet holes + more marks | Extend the existing blood pool (`rotland/src/blood_marks.rs`); own code | Small-medium | none |
| 5 | Cheap far zombies: VAT decode math from github.com/HK416/bevy_open_vat (Bevy 0.20 wrapper: copy WGSL math only) | Hundreds of far zombies cheaply; needs a small texture path and our own Blender VAT export script | Medium | Apache-2.0 OR MIT; keep notice |
| 6 | Path finding: `rerecast` 1.0 + `landmass` 0.9.3 (+ maybe `polyanya` 0.18) | Dog, companions, survivors walk through towns, doors, bridges; flow fields stay for hordes | Medium-big | MIT OR Apache-2.0; keep notice. Check that core crates don't pull in Bevy |
| 7 | Free models: Kenney, KayKit (CC0), Quaternius (check CC0 on the pack page) | More props/clutter via the baker; characters/animations need retargeting to our rig (big) | Small props, big characters | CC0: no credit needed |

**Dropped:** `ktx2` (no textures used); Bend screen-space shadows (licence not confirmed); octahedral impostors (Three.js, unfinished, LODs exist); `puffin_egui` (no egui 0.37 release); UnrealVATTools (it is an Unreal plugin, not Blender).

**Credits file:** keep a `LICENSES.txt` (or credits screen) listing every copied piece with its copyright line and licence text.

## Extra features (owner picked all, 2026-12-05)
Checked in the code by a Haiku helper the same day (what exists today is in brackets).

| # | Feature | Today | Work |
|---|---|---|---|
| 1 | **Automatic picture checks** (golden images of fixed spots; fail if the look changes, e.g. ground not green). Do BEFORE graphics work. | none (`golden/` only has `world.json`; `tools/pic_sheet.py` is for human eyes) | Small |
| 2 | **Save backups** (keep last 3 copies). Do BEFORE graphics work. | atomic `.tmp` + rename only, no backup (`save/src/slots.rs:265-288`) | Small |
| 3 | **Wind sway** for grass, bushes, leaves (vertex shader) | none (`lit.wgsl` vertex has no wind) | Small |
| 4 | **Fire, sparks, smoke, dust** (campfires, burning cars, bullet sparks on metal, dust when zombies fall); reuse the GPU weather particle system | weather particles + explosion puffs only | Medium |
| 5 | **Rain wetness, puddles, footprints in snow/mud** | none | Small-medium |
| 6 | **Stars at night** | moon only | Small |
| 7 | **Ragdolls** for nearby dead zombies (rapier joints, limited count), bodies stay longer | death clips, corpses removed after 12 s (`rotland/src/zombies/types.rs:15`) | Medium-big |
| 8 | **Visible wounds** (hit marks; strong hits knock off limbs). Gore level: owner to decide | directional death clips, leg hit -> crawl | Medium |
| 9 | **Furnished houses** to enter and loot, using free furniture models (Kenney CC0) | only hospital/police/fire station ground floors, towers, subway | Big |

Note: lights that exist today: flashlight (F), car headlights, camp floodlights, 0.05 s muzzle flash, moon. The "small lights" step adds many more (campfires, torches, street lamps, burning cars).

## Dev tools (owner + outside AI review, 2026-12-05)
Found in the code: ~92 test flags, `rotland/src/app/test_flags/` is 42 files / ~5,700 lines and grows every round; F1 dev panel has teleport, time, god mode, spawn; F12 saves a PNG; no crash handler; no state dump; no data hot-reload; `docs/CODEMAP.md` is hand-written; Blender scripts can render one preview per model.

| # | Tool | Rules from the review | Today |
|---|---|---|---|
| 1 | **Scene files** (JSON in `data/scenes/` or similar): place, time, weather, fixed RNG seed, zombies/items, camera poses, tick count, pictures | Every picture must be repeatable. Move old test flags into scene files and DELETE the old flag code as you go, so helpers stop copying the old pattern | one flag per feature |
| 2 | **Bug snapshot key**: picture + game state + save copy + last 5-10 s of events/inputs + FPS + player position, in one folder | The `report-issue` skill reads that folder | no state dump |
| 3 | **Crash catcher** (CPU only) | Do NOT read back the screen in the panic hook (a GPU/driver panic would hang). Save: panic message, backtrace, git hash, last 100 log lines, latest autosave | none |
| 4 | **Automatic code map** | Max ~200-300 lines: crate, file, key public types only. Never every function | hand-written |
| 5 | **Model picture sheets** (4 angles per model) | Show triangle count, height in metres, a dot at the origin. Needed before importing free model packs or LODs | Blender preview per model only |
| 6 | **Free-fly camera** in F1 | Button "copy camera to scene file" | F1 has teleport, no free camera |
| 7 | **Hot reload of `data/*.json`** (on file save via `notify`, or one reload key) | No big slider panels | No. `notify` is not in any `Cargo.toml` and no code uses it |
| 8 | **Fast day simulator**: 30 game days headless as a seeded `cargo test` | Catches economy leaks, starvation loops, rare crashes | unit tests only |
| 9 | **Record and replay** | Later; rapier + variable frame rate make it fragile | none |
| 10 | **WGSL shader check**: test that validates every `.wgsl` file offline with `naga` (match wgpu 30) + key to reload shaders while the game runs | Helpers find shader typos in a second, without launching the game | No. No `naga` in any `Cargo.toml`; no test loads `.wgsl` files |
| 11 | **Speed benchmark on scene files**: fixed stress scenes (night camp with 16 lights, 300-zombie horde, forest, city) write avg FPS, p99 ms and draw calls to a small JSON | Running it is a rule before merging any `engine` change; average must stay >= 20 | `--bench <file>` (`engine/src/cli.rs:67`, run via `rotland/src/app/startup.rs:29`) writes a bench run; `tools/perf_scenes.sh` runs named scenes in release and prints a table (avg FPS, 1% low, worst/p95 ms, draws); `tools/owner_fps.sh` runs the city 3 x 20 s and appends the average to `docs/OWNER_FPS.md` |
| 12 | **Picture difference check**: compare new scene pictures with saved golden pictures, fail above a threshold (same as Extra features item 1) | Catches broken shadows, washed-out glow, ground not green | none |
| 13 | **Data + model link check**: one test loads all `data/*.json` and the `models.pack` index; fails on unknown ids, missing models, NaN/negative prices, duplicate keys, recipes with ingredients you can't get | Catches silent data mistakes from helpers | Partly. `game/tests/all/data_integrity.rs` exists, but no test checks ids against `models.pack` or looks for "unknown item" / "model_id" (loot and recipe tests exist, e.g. `game/tests/all/loot_tests.rs`) |
| 14 | **F1 debug views**: collider boxes, light radii, zombie flow/path lines, LOD colours (green full, yellow LOD1, red VAT) | Needed for crowd, path finding, lights and LOD work | none |

**Build order**
- **Phase A (first):** 1 scene files, 4 code map, 10 shader check, 13 data link check.
- **Phase B (before graphics and horde work):** 11 speed benchmark, 2 bug snapshot, 3 crash catcher, 5 model sheets (with save backups and picture checks from "Extra features").
- **Phase C (during tuning):** 6 free-fly camera, 7 + 10 hot reload, 14 debug views, 8 day simulator.
- **Later:** 9 record and replay.

## Smart systems (owner picked all, 2026-12-05; links and licences checked by Haiku helpers)
Found in the code: a director already exists (Calm/Building/Wave/Relax, `game_zombie/src/director/system.rs`) but ignores kills, nearby zombies and noise; zombies see (cone + ray) and hear (R61 noise) and search the last seen spot (`game_zombie/src/zombie/senses.rs`), no smell; street herds despawn when far (`game_zombie/src/street_herds.rs`); zombie clips all start at t=0 (`game_zombie/src/zombie/anim_fade.rs`); zombies have feeler steering, dogs/companions none; companions use fixed orders (`game_camp/src/guild/companion/tick.rs`); weather is random spells per biome, wind only visual; no fire spread; fixed prices (`data/economy.json`); camp chat is random lines (`data/camp_life.json`); cars already have custom raycast suspension on rapier3d 0.36.1.

| # | System | Gives | Work | Source / licence |
|---|---|---|---|---|
| S1 | Better director | Waves react to kills, noise, nearby zombies, time | Small | Idea: Valve "The AI Systems of Left 4 Dead" (Mike Booth 2009, steamcdn-a.akamaihd.net/apps/valve/2009/ai_systems_of_l4d_mike_booth.pdf) |
| S2 | Zombies out of step | Random clip start + variants so crowds don't move in sync | Tiny | Own code (idea: Game AI Pro 2 ch. 6, animation twinning) |
| S3 | Smell + heat maps | Blood/scent trail, noise heat, avoid kill zones, find the weak camp wall | Small-medium | Idea: Game AI Pro 2 ch. 30 "Modular Tactical Influence Maps" (free PDF, gameaipro.com) |
| S4 | Wandering mega-herds | Herds keep walking map routes when far (cheap group data), real zombies only near; can be lured by noise | Medium | Own code + `pathfinding` 4.17 (MIT OR Apache-2.0); idea: LOD Trader (Game AI Pro 1 ch. 14) |
| S5 | Smooth steering for all | Zombies, dogs, companions weave around obstacles without jitter | Small | Idea: Game AI Pro 2 ch. 18 "Context Steering" (free PDF) |
| S6 | Wet world | = Extra features #5 | Small | Idea: Lagarde "Water drop 3a" blog |
| S7 | Smart companions | Cover, heal, reload, retreat, protect, by scoring | Medium | Own utility scoring + `bonsai-bt` 0.14 (MIT) |
| S8 | Context lines (text) | "Low on ammo!", "Brute coming!" instead of random chat. Text only: owner removed all sounds | Small-medium | Idea: Valve GDC 2012 Elan Ruskin dynamic dialog (cdn.fastly.steamstatic.com/apps/valve/2012/GDC2012_Ruskin_Elan_DynamicDialog.pdf) |
| S9 | Springs + smooth blends | Smoother hits, recoil, animation changes | Small | Spring-It-On (MIT, credit Daniel Holden) |
| S10 | Active ragdolls | = Extra features #7; close zombies stumble and fall physically | Medium | `active-ragdoll-rs` 0.1.1 (Apache-2.0 OR MIT, uses rapier3d 0.36) |
| S11 | Storms over days | Weather fronts; wind carries fire, smell, sound | Small-medium | `fastnoise-lite` (already used in `world/src/noise.rs`) |
| S12 | Fire spread | Grass fires, molotovs, wind pushes, rain stops | Medium | Own code |
| S13 | Changing prices | Supply and demand per town | Medium | bazaarBot (MIT, Lars A. Doucet 2013; Haxe, rewrite in Rust) |
| S14 | Living world | Caravans between towns, towns overrun over time, world remembers | Big | Own code (idea: S.T.A.L.K.E.R. A-Life) |
| S15 | Horde tactics | Runners flank, brutes hit the weakest wall, crawlers low, zombies pile up to climb walls | Medium-big | Own code (uses S3) |
| S16 | Zombies learn habits | Next siege comes from the side you defend least | Medium | Own code (uses S3) |
| S17 | Smart animals | Birds/deer flee from zombies (early warning), wolf packs | Small-medium | Own code |
| S18 | Breaking and blocking | Zombies push through doors/windows/barricades together; player boards windows | Medium | Own code |

**Dropped:** `dogoap` (pulls in `bevy_reflect`); `ozz-animation-rs` (MPL-2.0); Motion-Matching (big; its data is CC BY-NC-ND); rapier vehicle controller (cars already have suspension); `rstar` (own spatial hash exists); `k` (own IK exists); Fluid HTN (C#, camp already has a planner).

## Phase order for the whole update (proposal, owner to confirm at planning)
1. **Safety + dev tools A/B:** picture checks, save backups, scene files, code map, shader check, data link check, speed benchmark, bug snapshot, crash catcher, model sheets.
2. **Graphics:** speed meter, HDR + glow + colour style + FXAA, sharp upscale, small lights, wind sway, stars.
3. **Smart horde:** S2, S1, S3, S5, crowd spread (`dodgy_2d`), 200-zombie test, S4, cheap far zombies (VAT), S15, S16, S18.
4. **Fight feel:** S9, S10 ragdolls, wounds, bullet holes, fire/sparks/smoke, S12, S6, S11.
5. **Smart people and world:** S7, S8, path finding (rerecast + landmass), S17, S13, furnished houses, S14.
Dev tools phase C (free-fly camera, hot reload, debug views, day simulator) are added when the phase that needs them starts. Record and replay: later.
Rough size: about 20-25 rounds.


