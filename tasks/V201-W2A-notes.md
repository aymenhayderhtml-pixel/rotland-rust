# V201 Wave 2-A Notes (B015, B020, B021, B022, B023)

## Entries

- **B015 — Fixed.** Added `pub fn yaw_facing(dir: Vec2) -> f32` (`(-dir.x).atan2(-dir.y)`) to `world/src/math.rs`, removed the duplicate `yaw_facing` in `world/src/lake/island_spots.rs` and imported `crate::math::yaw_facing`, and replaced the body in `game_core/src/dir.rs` with `pub use world::math::yaw_facing;` (keeping `game_core::dir::yaw_facing` and `game::yaw_facing` working). Exact same maths.
- **B020 — Fixed.** Removed `lerp_f32` and `smoothstep_01` in `world/src/weather/mod.rs` and switched callers to `crate::math::{lerp, smooth_step}` (`smoothstep_01(t)` -> `smooth_step(0.0, 1.0, t)`). Removed `smoothstep` in `rotland/src/car_visuals.rs` and switched its two smoke envelope calls to `world::math::smooth_step`. Exact same maths (the `weather` and `car_visuals` intervals have non-zero span `|to - from| > f32::EPSILON`).
- **B021 — Fixed.** Added `pub fn yaw_for_x(dir: Vec2) -> f32` (`(-dir.y).atan2(dir.x)`) to `world/src/math.rs` (since `world/src/metro/mod.rs` was outside the allowed file list and `world/src/math.rs` holds the shared 2D XZ math helpers). Replaced the three identical copies in `world/src/metro/damage.rs` (`pub(super) use crate::math::yaw_for_x;`, preserving `damage_props.rs` caller without editing it), `world/src/metro/life_wires.rs` (`use crate::math::yaw_for_x;`), and `world/src/metro/tunnel_path.rs` (`pub(crate) use crate::math::yaw_for_x as yaw_for_dir;`, preserving `tunnel.rs` and `tunnel_props.rs` callers without editing them). Exact same maths in all three. Note: `BUGS_2.0.1.md` listed `dir = -Y -> 0, +X -> -PI/2` in its test note, whereas `(-dir.y).atan2(dir.x)` actually turns `+X` (`(1, 0)`) to `0` and `-Y` (`(0, -1)`) to `+PI/2`; kept the exact code maths.
- **B022 — Fixed.** Added `pub fn right_of(d: Vec2) -> Vec2` (`Vec2::new(-d.y, d.x)`) to `world/src/math.rs` (same reason as B021). Replaced the three identical copies in `world/src/metro/jam.rs` (`use crate::math::right_of;`), `world/src/metro/traces.rs` (`pub(super) use crate::math::right_of;`, preserving `traces_camps.rs` and `traces_walls.rs` callers), and `world/src/metro/army_line.rs` (`use crate::math::right_of;`). Exact same maths in all three.
- **B023 — Fixed.** Added `pub fn yaw_forward_xz(yaw: f32) -> Vec2` (`let (sy, cy) = yaw.sin_cos(); Vec2::new(-sy, -cy)`) to `world/src/math.rs`, replaced `forward_of` in `world/src/metro/traces.rs` with `pub(super) use crate::math::yaw_forward_xz as forward_of;` (preserving `traces_camps.rs`), and updated `game_core::dir::yaw_forward` in `game_core/src/dir.rs` to build `Vec3::new(xz.x, 0.0, xz.y)` from `world::math::yaw_forward_xz(yaw)`. Exact same maths.

- **Skipped entries:** None.

## Tests Added
- `world/src/math.rs`:
  - `smooth_step_matches_endpoints_and_midpoint`
  - `lerp_matches_endpoints_and_midpoint`
  - `yaw_facing_cardinals`
  - `yaw_forward_xz_matches_godot_cardinals`
  - `yaw_for_x_turns_plus_x_onto_dir`
  - `right_of_is_perpendicular_and_unit`
- `game_core/src/dir.rs`:
  - Extended `test_yaw_facing_cardinal` with a diagonal check comparing `yaw_facing` and `world::math::yaw_facing`.

## Verification
- `tools/gate.sh --quick --test math`: `QUICK: PASS` (`clippy: PASS`, `test: PASS (26 passed, filter math)`).
- `tools/gate.sh`: `clippy: PASS`, `test: PASS (3273 passed)`, `scope: SKIP (no task Files: line)`, `numbers: PASS (0 checked)`, `unused: PASS`.
- Test count: `3273 passed`
- GATE line: `GATE: PASS`
