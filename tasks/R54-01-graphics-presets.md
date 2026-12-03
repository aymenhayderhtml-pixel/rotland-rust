# R54-01: graphics presets Low / Medium / High that do something (High = today)

Wave 1. Read first: `tasks/R54-common.md` (section A), `rotland_ui/src/settings.rs`, `rotland_ui/src/menus/menus_draw/menus_draw_settings.rs` (lines 170-245), `data/graphics_presets.json`, `rotland/src/streaming.rs` (lines 15-25 and every use of the two constants), `rotland/src/metro_render/parts.rs` (line 14-18), `world/src/ground_detail.rs` (density, lines 120-140), `rotland/src/ground_detail.rs`, `rotland/src/app/render_frame.rs` (lines 180-200), `rotland/src/app/stats.rs` (line 10).

Test: graphics_preset

Files: data/graphics_presets.json, rotland_ui/src/graphics_presets.rs (NEW), rotland_ui/src/settings.rs, rotland_ui/src/menus/menus_draw/menus_draw_settings.rs, rotland_ui/src/menus/menus_tests.rs, rotland/src/streaming.rs, rotland/src/metro_render/parts.rs, world/src/ground_detail.rs, rotland/src/ground_detail.rs, rotland/src/app/render_frame.rs, rotland/src/app/startup.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/graphics.rs (NEW), tasks/R54-01-graphics-presets.md

## Goal
The Graphics combobox changes the game. High is exactly today's look and the default. Low and Medium cut shadow distance, streaming radius, ground-clutter density and render scale. No city, road or ground colour changes on any preset.

## Do
1. `data/graphics_presets.json`: rewrite to these keys only: `shadows`, `shadowDistance`, `loadRadius`, `unloadRadius`, `renderScale`, `groundDensity`. Values: High: true, 50, 3, 4, 1.0, 1.0. Medium: true, 35, 3, 4, 0.75, 0.75. Low: false, 30, 2, 3, 0.6, 0.5. JSON has no comments, so put the source in a top-level `"_source"` string: "new: DECISIONS 2026-12-03 (High = today's values; Low and Medium are Claude defaults)". Drop `shadowBlur`, `shadowSplits`, `glow`, `fog` (no engine knob).
2. `rotland_ui/src/graphics_presets.rs` (NEW, under 200 lines): `GraphicsPresetsData` (serde, camelCase, `from_repo()` through `paths::repo_path("data/graphics_presets.json")`, `Default` = the High values as written in the JSON), `enum Preset { Low, Medium, High }` with `parse(&str) -> Option<Preset>` (case-insensitive), `preset_values(p, cfg) -> GraphicsPreset`. Unknown name -> High.
3. `settings.rs`: default and invalid fallback become `"high"` (line 67 and line 84). Add `pub fn apply_preset(&mut self, p: Preset, cfg)` that sets `render_scale` only. Nothing else in the settings file changes.
4. `menus_draw_settings.rs`: the combobox keeps its three rows. When the value changes it calls `apply_preset`. The label text stays.
5. `streaming.rs`: `LOAD_RADIUS` and `UNLOAD_RADIUS` stay as the High constants (`3`, `4`) with a `// data: graphics_presets.json high` tag. Add `pub struct StreamRadius { pub load: i32, pub unload: i32 }` with `Default` = the constants. `Streamer` gets a field and `pub fn set_radius(&mut self, r: StreamRadius)`; every use of the constants reads the field. `metro_render/parts.rs` takes the value from the streamer (or the same struct passed in). Keep `UNLOAD_RADIUS` name only if still used; else remove it.
6. `world/src/ground_detail.rs`: `place` (or the config) takes a `density_scale: f32` (1.0 = today) that multiplies `density_per_100m2`. `rotland/src/ground_detail.rs` passes the preset's `groundDensity`. Density 0 removes the tufts and flowers only; ground paint is not touched.
7. `render_frame.rs` (lines ~186-199): `renderer.shadows.enabled` and `renderer.shadows.distance` come from the active preset. The shadow map size stays 1024. Read the preset once when the settings screen closes and once at startup (`startup.rs`). Do NOT write the settings file from tests or from the picture flag.
8. `test_flags/graphics.rs` (NEW): `--graphics=low|medium|high` (parse only, unknown name -> warning, ignored). It sets the in-memory preset for that run only and never saves settings. Registered in `test_flags/mod.rs`.
9. Tests (`rotland_ui/src/graphics_presets.rs` inline, `rotland_ui/src/menus/menus_tests.rs` update):
   - High row equals today: shadows true, distance 50.0, radii 3/4, render scale 1.0, density 1.0 (the test fails if the JSON drifts).
   - Low < Medium < High on distance, radius, render scale, density (strictly).
   - `Settings::default().graphics_preset == "high"`; invalid string -> "high" (replaces the old "medium" assertion at `menus_tests.rs:247`).
   - `apply_preset` changes only `render_scale`.
   - `ground_detail` with density 0.5 gives about half the instances of 1.0 on a fixed cell set, and density 1.0 gives exactly the old output (golden: same count and same positions as before the change).
   - `--graphics=bogus` is ignored with no panic; `--graphics=low` sets Low.
   - `StreamRadius::default()` is 3 / 4.

## Pictures (only the lead needs these; the helper may skip the run)
Not required in this task. Report in Worker notes which flags exist for the lead to take pictures with `--graphics=low|medium|high`.

## Do not
- No change to city, road, terrain colour, biome paint, props or zombies.
- No sounds. No write to `~/.local/share/rotland-rust/settings.json` from any test or run.
- No new shared-file lines: list them in Worker notes (`rotland_ui/src/lib.rs` for the new module, `rotland/src/app/test_flags/mod.rs` if needed).

## Worker notes
(fill in: lead lines to add, the failing-test line, the flags for pictures)

## Gate report
