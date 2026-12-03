# R54 common: graphics presets, cabin ground pads, cabin crates, file splits

Rules: `AGENTS.md`, `tasks/LEAD.md`. Plan: `docs/PLAN_1.2.md` (R54 row). Decisions: `docs/DECISIONS.md` (2026-12-03 R54 row, written by the scout). Previous round: `tasks/R53-common.md`. Open owner issue: `docs/ISSUES.md` row 009.

## Owner scope (locked, 2026-12-03, nothing else)
- **A. Graphics**: Low / Medium / High must work. **High = exactly today's look and the default.** Grass and ground stay green. Never strip city detail on High.
- **B. Long files**: split the worst code files, pure moves, no behaviour change, baked models identical.
- **C. Ground through cabin floors** (ISSUES 009, owner said YES fix): a flat pad under POI cabins only, blended edges, old saves still load.
- **D. Loot crates in SOME normal cabins** (about half, deterministic from the seed, data-driven), reusing the island cabin crate code and table. Door corridor kept free.

## A. What the setting is today (checked)
- The setting is `Settings.graphics_preset` (`rotland_ui/src/settings.rs:47-48`), a string "low" | "medium" | "high". Default `"medium"` at `settings.rs:67`; invalid values reset to "medium" at `settings.rs:82-85`.
- UI: Video tab combobox "Graphics" at `rotland_ui/src/menus/menus_draw/menus_draw_settings.rs:179-205`. It writes the string and does nothing else.
- Nothing in `rotland/` or `engine/` reads `graphics_preset`. Only the settings screen and its tests read it (`rotland_ui/src/menus/menus_tests.rs:196,237,247,261,268`).
- A data file exists: `data/graphics_presets.json` (low / medium / high). No code reads it (`docs/CODEMAP.md:92`, `docs/WEEKLY_REVIEW.md:39`).
- **Its High row is NOT today's look.** Today: shadow distance 50 m (`engine/src/render/shadow.rs:19`, `ShadowSettings::default` enabled, size 1024, distance 50), streaming radii 3 / 4 (`rotland/src/streaming.rs:21-22`, `LOAD_RADIUS`, `UNLOAD_RADIUS`). The JSON High says 65 m and 4 / 5. Medium in the JSON matches today's radii only.
- JSON keys with NO engine knob: `shadowBlur` (the sun shadow is one hardware 2x2 PCF tap, `engine/src/render/lit.wgsl:66`), `shadowSplits` (one shadow map, `shadow.rs:9`), `glow` (the self-lit term is always on, `lit.wgsl:198`), `fog` (always on). They are dropped or documented as unused.
- Render scale: `Settings.render_scale` (default 1.0, clamped 0.5-1.0, `settings.rs` + `rotland_ui/src/display.rs:32-39`). A slider already exists in the same tab (`menus_draw_settings.rs:238`).
- Owner's real settings file (read only, not written): `~/.local/share/rotland-rust/settings.json` already says `"graphics_preset": "high"`, `"render_scale": 1.0`. So changing the default does not change the owner's file.
- Grass and clutter density knob: `data/ground_detail.json` (`density_per_100m2` per biome and model; read in `world/src/ground_detail.rs:128-131`; radius 38 m, `max_instances` 12000).
- Streaming constants are used in `rotland/src/streaming.rs` (about 11 places) and `rotland/src/metro_render/parts.rs:17`.
- Shadow map size is fixed at creation (`engine/src/render/lit.rs:159`), `renderer.shadows` is a public field (`lit.rs:139`) so enabled and distance can change at runtime.

## C. Ground under cabins (checked)
- Settlement flattening is `SettlementGround::flatten` (`world/src/settlement.rs:117-141`). It handles settlements only (`data/settlements.json` flatRadius 24, blendRadius 36). POI cabins have NO pad.
- Height pipeline `WorldGenerator::sample` (`world/src/generator.rs:201-238`): `shape.sample_height` (settlement flatten inside, line 214) -> `apply_outer_height` when `sample.outer > 0` (line 239, town blend, then `apply_roads_and_water` line 262, metro flatten). `height()` at line 290 returns the sampled value. `raw_height()` at line 292 is unflattened.
- **POI placement reads the flattened height**, not the raw height: `world/src/poi.rs` `try_place` (about lines 263-300) calls `generator.height` for each footprint corner and `ScatterPlacer::ground_normal` for flatness. Its y is the LOWEST corner. Rule: `highest - lowest <= maxSink` (`data/poi.json` line 3, `maxSink` 1.5). A pad that depends on placement would be circular, so placement must read the unpadded height.
- Cabin: `data/poi.json` line 7, building index 0 (first in `buildings`), lot `[6, 5]`, `lootTable: "cabin"`, `zombies [1, 2]`. Index 0 means `has_slot` (`poi.rs` ~line 253) allows it only in chunks with even x and even z (64 m chunks).
- Footprint convention: `world/src/poi.rs:151-162` (`PoiGeometry::footprint`) and `world/src/lake/island_spots.rs:53-56` (`local_to_world`) use the SAME formula, so the island cabin frame (x across, z forward) applies to normal cabins with `yaw = poi.yaw`.
- Issue 009 (R50-12 probe): floor top is ground-at-centre + 0.1; a corner is above the floor in 198 of 199 normal cabins (worst 1.52 m). `poi.position.y` is the lowest corner, so a pad at that height only CUTS (never fills) and the floor sits above all corners.
- Island cabin is separate (`world/src/lake/island_loot.rs`, `lake/island_spots.rs`); R50-12 measured it clean. C does not touch it.

## D. Loot crates (checked)
- Random crates: `world/src/loot.rs` `LootPlacer::place` (line 80), ids `"{x}_{z}_{n}"` (about line 146), skip POI lots (`PoiGeometry::is_in_any_lot`). Called from `world/src/generator_contents.rs` `chunk_crates_from` (about lines 385-420).
- Island cabin crates: `world/src/lake/island_loot.rs` `crate_spot` (line 16), `island_cabin_loot` (line 32, ids `island_cabin_{i}`, y = `generator.height` + `cabinFloorM`), constants `CRATE_MODEL` (line 12) and `CABIN_TABLE` (line 14, `"cabin"`). Local positions: `data/island_content.json` `cabinCrates` line 27 `[[1.5, -1.0], [-1.9, -0.9], [-0.3, 1.2]]` (door is on the negative z side; R50-12 test keeps the door corridor free).
- Normal cabins have NO crate in 184 of 199 cases (R50-12 probe). Random crates never fall in a POI lot.
- Saves store containers by id: new ids must never reuse an old one.

## B. Long files (checked by `wc -l`, production code, not tests)
Over 300 lines, worst first: `humanoid/src/animator.rs` 1064 (one `impl HumanoidAnimator`, lines 96-1064); `tools/blender/animals/horse_mesh.py` 849; `tools/blender/animals/build_horse.py` 654; `engine/src/app.rs` 637; `engine/src/render/water.rs` 629; `rotland/src/app/metro_flags.rs` 583; `humanoid/src/motion.rs` 577; `humanoid/src/foot_ik.rs` 547; `rotland/src/horse_tame_play/run.rs` 539; `world/src/metro/climb.rs` 524. Blender characters are also long (`poses_hurt.py` 1339, `fire_station.py` 1086): not in R54.
Chosen for B (none overlaps A, C, D): `animator.rs` (R54-05) and `horse_mesh.py` + `build_horse.py` (R54-04). `engine/src/app.rs`, `water.rs` and the others are left for a later round.

## Design defaults (proposed, tagged `// data:` or `// new: DECISIONS 2026-12-03`)
- Presets (`data/graphics_presets.json`, rewritten to the knobs that exist):
  - High: shadows on, shadow distance 50, load 3 / unload 4, render scale 1.0, ground density 1.0 (= today).
  - Medium: shadows on, distance 35, load 3 / unload 4, render scale 0.75, density 0.75.
  - Low: shadows off, load 2 / unload 3, render scale 0.6, density 0.5.
- Choosing a preset writes its render scale into the settings; the slider can still move it afterwards.
- Default preset: "high". Invalid name falls back to "high".
- Cabin pad: flat zone = lot + `flatMarginM` 0.5; blend to raw ground over `blendM` 4.0; pad height = the POI's lowest corner (cut only, at most `maxSink` 1.5).
- Cabin crates: `cabinCrateShare` 0.5 of normal cabins (deterministic: `ScatterPlacer::stable_seed(seed, chunk) ^ SALT`); 3 crates each, same local positions and table as the island (`cabinCrates`, `"cabin"`), y = `poi.position.y + cabinFloorM` (0.1).

## Facts for the tasks (re-check before relying on a line)
- `tools/gate.sh --task` runs clippy, the `Test:` filter, and scope/number/unused checks. `GATE: PASS` is the last line.
- Test homes that exist: `world/tests/` (`r50_12_cabin_floor_tests.rs` is the cabin floor example), `game/tests/all/` (one module per file, register in `main.rs`, lead-only), `rotland_ui/src/menus/menus_tests.rs`.
- The owner's `settings.json` must never be written by a test or a scripted run. Pictures use a test flag that sets the preset in memory only.

## Shared names (tasks must match EXACTLY)
- R54-01: `rotland_ui/src/graphics_presets.rs` (new): `pub struct GraphicsPreset { pub shadows: bool, pub shadow_distance: f32, pub load_radius: i32, pub unload_radius: i32, pub render_scale: f32, pub ground_density: f32 }`, `pub enum Preset { Low, Medium, High }`, `pub fn preset_values(p: Preset, cfg: &GraphicsPresetsData) -> GraphicsPreset`, `GraphicsPresetsData::from_repo() -> Result<Self, String>`.
- R54-02: `world/src/poi_pad.rs` (new): `pub struct PoiPadConfig { pub flat_margin_m: f32, pub blend_m: f32 }` (`from_repo`, `Default`), `pub fn pad_height(poi, ...)`, `pub fn pad_blend(raw: f32, x: f32, z: f32, pois: &[PoiInstance], ...) -> f32` (pure). Unpadded height: `WorldGenerator::height_unpadded(x, z)` (new, used by placement only).
- R54-03: `world/src/poi_loot.rs` (new): `pub fn cabin_crates(generator: &WorldGenerator, pois: &[PoiInstance]) -> Vec<LootSpot>`, `pub fn cabin_has_crates(seed: i32, poi_id: &str, share: f32) -> bool`. `world/src/lake/island_loot.rs` exposes `pub fn cabin_crate_spots(origin: Vec2, yaw: f32, floor_y: f32, locals: &[[f32; 2]], table: &str, id_prefix: &str, generator) -> Vec<LootSpot>` and its island caller keeps the same output.

## Rules for R54 helpers
- Gate: `tools/gate.sh --task tasks/<your task>.md --quick` while fixing, the full gate once before committing. Never run `cargo` or the game outside the gate unless your task says so. Every cargo/game command under `flock /tmp/rotland-heavy.lock`.
- Edit only the files your task owns. Shared files (`*/src/lib.rs`, `rotland/src/main.rs`, `rotland/src/app/{state,mod}.rs`, `game/tests/all/main.rs`, `humanoid/src/lib.rs`, `world/src/lib.rs`, any `Cargo.toml`) belong to the lead: add the lines only to run the gate, revert them, and write the exact lines in `## Worker notes`.
- Every new non-exempt number gets a source tag (`// data: file.json key` or `// new: DECISIONS 2026-12-03`), and a row is in `docs/DECISIONS.md` (lead writes it).
- New files stay under about 300 lines, one topic each. Tests must be able to FAIL: show the failing case first (one line in Worker notes).
- No sounds, ever. No background waits. No game run longer than 3 minutes. Never write to real save folders (`~/.local/share/godot/...`, `~/.local/share/rotland-rust`). Use `--save-dir=/tmp/<task>-saves` for any run.
- Never `pkill -f`. Never `git add -A`: add only your files. Commit once to your own branch; never push; never touch `main`, `.commandcode/`, `model`.
- Detail first: average FPS of the changed scene at least 20 at 1080p. Terrain and grass stay green.
- Blender: only `flock /tmp/rotland-blender.lock blender -b --python <script>`.
