# R61-04: noise ring pool (pure, wave 1)

Wave 1. Read first: `tasks/R61-common.md` (Noise; Shared names 04), `game_camp/src/map/mod.rs` (the `pub use` list), `game_camp/src/map/markers.rs` (style of a small map module), `game_zombie/src/zombie/senses.rs:15-30` (the `Noise` struct: do NOT change it), `game/tests/all/map_buildings_tests.rs` (how map tests import `game::`).

Test: noise_ring_

Files: game_camp/src/map/noise_rings.rs, game_camp/src/map/mod.rs, data/noise_rings.json, game/tests/all/noise_ring_tests.rs, game/tests/all/main.rs (LEAD LINE ONLY), tasks/R61-04-noise-rings.md

## Goal
A small pool of minimap rings: kind, place, radius in metres, age. Capped and timed from data. Pure: no drawing, no game loop. Drawing and feeding are tasks 10.

## Do
1. `data/noise_rings.json` (NEW):
   ```json
   {
     "_why": {
       "cap": "Most rings alive at once. A full pool replaces the oldest. New: DECISIONS 2026-12-05 (lead default; owner to tune).",
       "lifetimeSeconds": "Seconds a ring stays on the minimap, then it fades out. New: DECISIONS 2026-12-05.",
       "colors": "Ring colour per kind, RGBA 0-255. Gun = orange, car = yellow, scream = violet. Lead default."
     },
     "cap": 24,
     "lifetimeSeconds": 6.0,
     "colors": { "gun": [255, 138, 61, 200], "car": [255, 210, 61, 200], "scream": [201, 139, 255, 200] }
   }
   ```
2. NEW `game_camp/src/map/noise_rings.rs` (under 200 lines):
   - `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum NoiseKind { Gun, Car, Scream }`.
   - `#[derive(Clone, Copy, Debug, PartialEq)] pub struct NoiseRing { pub kind: NoiseKind, pub position: Vec2, pub radius: f32, pub age: f32 }` (Vec2 from `glam`, as the other map files use).
   - `pub struct NoiseRingConfig { pub cap: usize, pub lifetime_seconds: f32 }` with `pub fn from_json(text: &str) -> Result<NoiseRingConfig, String>` (reads `cap` and `lifetimeSeconds`) and `pub fn validate(&self) -> Result<(), String>` (cap 1..=200, lifetime > 0).
   - `pub struct NoiseRings { cfg, rings: Vec<NoiseRing> }` with:
     - `new(cfg: NoiseRingConfig) -> Self`;
     - `push(&mut self, kind: NoiseKind, position: Vec2, radius: f32)`: ignores `radius <= 0.0`; if `rings.len() == cap`, the OLDEST ring (largest `age`) is replaced; otherwise appended;
     - `tick(&mut self, dt: f32)`: ages every ring by `dt.clamp(0.0, 1.0)` (a big frame step ages a ring by at most 1 s); drops rings with `age >= lifetime_seconds`;
     - `rings(&self) -> &[NoiseRing]`;
     - `clear(&mut self)`;
     - `fade(&self, ring: &NoiseRing) -> f32`: `1.0 - age / lifetime` (0..=1), so the draw can fade out.
   - `pub const` values: none in Rust. Every number comes from the config.
3. `game_camp/src/map/mod.rs`: `pub mod noise_rings;` plus `pub use noise_rings::{NoiseKind, NoiseRing, NoiseRingConfig, NoiseRings};` (match the style of the other `pub use` lines in that file).

## Tests (`game/tests/all/noise_ring_tests.rs`, NEW; prefix `noise_ring_`)
- `noise_ring_json_reads_cap_and_lifetime` (the real `data/noise_rings.json`: 24 and 6.0).
- `noise_ring_json_rejects_zero_cap` (`validate` error for cap 0 and 201).
- `noise_ring_push_ignores_zero_radius`.
- `noise_ring_pool_never_passes_the_cap` (push 100 rings into a cap-24 pool: len is 24).
- `noise_ring_full_pool_replaces_the_oldest` (push 24, tick 2.0 s, push 1 more: the ring with the largest age is gone; the new one has age 0).
- `noise_ring_tick_expires_after_lifetime` (lifetime 6.0: at 5.9 s still there; at 6.1 s gone).
- `noise_ring_tick_clamps_a_huge_step` (`tick(100.0)` ages by at most 1.0 s).
- `noise_ring_fade_goes_from_one_to_zero`.
- `noise_ring_keeps_kind_and_position` (push Car at (3,4) radius 40: the ring has those values).
- `noise_ring_clear_empties_the_pool`.

## Do not
- Do not change `Noise` in `game_zombie` or any call site (task 10 feeds the pool).
- No drawing, no `egui`, no minimap code (task 10).
- No logging. No save key: rings are not saved (they are seconds long).

## Worker notes
- Files: `data/noise_rings.json` (new), `game_camp/src/map/noise_rings.rs` (new), `game_camp/src/map/mod.rs` (`pub mod noise_rings;` and the `pub use noise_rings::{NoiseKind, NoiseRing, NoiseRingConfig, NoiseRings};` line), `game/tests/all/noise_ring_tests.rs` (new, 11 tests), this task file.
- LEAD LINE (revert before commit, add by lead): `game/tests/all/main.rs` needs `mod noise_ring_tests;` (after `mod minimap_tests;`). I added it for the gate and reverted it; the gate's scope check is the only thing that fails without it.
- Facade: `game/src/lib.rs` already has `pub use game_camp::map::*;`, so `game::map::{NoiseKind, NoiseRing, NoiseRingConfig, NoiseRings}` works. No extra re-export needed.
- Wiring for task 10: `NoiseRingConfig::from_json(text)` (it validates), `NoiseRings::new(cfg)`, `push(kind, xz, radius)`, `tick(dt)` once per frame, `rings()`, `fade(&ring)`, `clear()`. Colours are in `data/noise_rings.json` `colors` (not read by Rust; the draw task reads them).
- Numbers: `cap` 24 and `lifetimeSeconds` 6.0 come from `data/noise_rings.json`. Rust has no tuning numbers: `validate` uses the 1..=200 cap bound and `tick` uses the 1 s max step (both tagged `// new: DECISIONS 2026-12-05`).
- Test note: `tick` counts at most 1 s per call, so the tests tick in 1 s steps.
- Gate: quick PASS (clippy + 11 `noise_ring_` tests). Full gate: clippy PASS, tests PASS (2756), numbers PASS, unused PASS; only `scope` fails, for the lead line above.
- Environment note: `assets/models.pack` is gitignored and was missing in this worktree; I copied the main checkout's file in (not committed). Without it, horse_ride tests fail with `failed to read pack file`.

## Gate report
- date: 2026-12-05
- base: main
- files changed (6): data/noise_rings.json, game_camp/src/map/mod.rs, game_camp/src/map/noise_rings.rs, game/tests/all/main.rs, game/tests/all/noise_ring_tests.rs, tasks/R61-04-noise-rings.md
- tests passed: 2756
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
