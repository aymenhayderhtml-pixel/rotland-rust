# R49-01: test flags `--boat=` (player poses only) and the F1 dev panel lake row

Wave 1. Read first: `tasks/R49-common.md` (owner choices, facts, shared names). Style: `tasks/R47-02-pillar-colliders.md`.

Test: boat_flags

Files: rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/boat.rs, rotland/src/app/test_flags/boat_tests.rs, rotland/src/app/test_flags/apply.rs, rotland/src/dev_panel/boat_spots.rs, rotland/src/dev_panel/mod.rs, tasks/R49-01-boat-flags.md

## Goal
Other helpers need pictures of the lake before the boat exists. Each flag puts the player at a spot on the lake. This task spawns NO boat and changes NO physics. `rowing` and `getout` only place the player on the ground at the boat spot; seating comes in R49-06b.

## Do
1. `test_flags/mod.rs`: add `pub boat: Option<BoatFlag>` to `TestFlags` (next to `metro`, `:45`). Parse `--boat=` in `from_args` (`:70`) the same way `--biome` is parsed (`:71-78`: lower-case, warn on an unknown value with `log::warn!`). Add `mod boat;` and `#[cfg(test)] mod boat_tests;` to the module list (`:3-16`).
2. `test_flags/boat.rs` (new): `pub enum BoatFlag { Dock, Rowing, Shore, GetOut, Wade }` with `pub fn parse(raw: &str) -> Option<Self>` (names `dock|rowing|shore|getout|wade`, exactly these). Plus a pure function:
   `pub fn boat_flag_pose(lake: &world::LakeLayout, flag: BoatFlag, ground_y: &dyn Fn(f32, f32) -> f32) -> Option<BoatFlagPose>`
   where `BoatFlagPose { pos: glam::Vec3, yaw: f32 }`. Use the FIRST dock (`lake.docks[0]`); return None when the lake has no docks.
   - `Dock`: on the deck, halfway along the dock, at `dock.deck_y`. Yaw faces out to the water end: `super::super::metro_flags::yaw_facing(dir)` where `dir` is the dock direction (`dock.forward()`), the same helper the metro poses use (`metro_flags.rs:249`).
   - `Rowing`: on the water, 6 m sideways from the dock end, at `lake.water_level`. Use the perpendicular of the dock direction. The `6.0` is the spot the old moored boat used (`world/src/lake/place.rs:78`): `// new: DECISIONS 2026-11-29 (R49-01: same spot as the old moored rowboat)`.
   - `GetOut`: on the deck 1 m in from the water end (`dock.end - dir * 1.0`), at `dock.deck_y`, facing the same boat spot (yaw toward the `Rowing` spot).
   - `Shore`: dry land, 3 m beyond the nearest shore point to the dock start (`lake.shore`, pick the nearest sample), pushed away from `lake.center`... use the shore point direction from the lake centre. Use `ground_y` for y. Tag the 3.0 with `// new: DECISIONS 2026-11-29 (R49-01: picture spot 3 m inland)`.
   - `Wade`: in shallow water 6 m out from the same shore point (toward the centre). y = `ground_y` (the lake bed). Tag 6.0 the same way.
   Look at `lake.shore`, `lake.center`, `shore_distance`, `zone_at` in `world/src/lake/layout.rs` (`:154`, `:188`) before you write it.
3. `test_flags/apply.rs`: when `flags.boat` is set, call the boat flag pose and teleport with the existing helper `teleport_player_and_stream` (`test_flags/tp.rs:12`) so chunks load. Print one `log::info!` line with the flag name and the position. If the pose is None, log a warning and do nothing.
4. `dev_panel/boat_spots.rs` (new): `pub const LAKE_BOAT_BUTTONS: &[(&str, &str)]` with the label -> flag name pairs: `("Lake dock", "dock")`, `("Boat spot", "rowing")`, `("Lake shore", "shore")`, `("Dock exit", "getout")`, `("Shallow wade", "wade")`. Add a small egui draw function that puts one row of these buttons under the existing "Lake" row (`dev_panel/mod.rs:221`). Model it on `dev_panel/metro_spots.rs` (the `NEW_HALDEN_BUTTONS` row). A button sets the same teleport the flag does (call the same pose function, no second copy of the numbers). Add `mod boat_spots;` in `dev_panel/mod.rs`.
5. `test_flags/boat_tests.rs` (new): unit tests (see below).

## Tests (names must contain `boat_flags`, the gate runs them)
- `BoatFlag::parse` accepts the five names, rejects `""` and `boat`, and is case-insensitive like `--biome`.
- `Dock` pose: `y == dock.deck_y`; the pose point is on the dock: `game::swimming::is_on_dock(lake, pos.xz())` is true. Build the lake the way `world/src/lake/tests.rs` does (look for its helper that makes a `LakeLayout` from the repo data and reuse it; do not make a second copy of the config).
- `Rowing` pose: `zone_at(pos.xz) == Deep` or `Shallow` (the water beside the dock is never Land).
- `Shore` pose: `zone_at(pos.xz) == Land`. `Wade` pose: `zone_at(pos.xz) == Shallow`.
- `GetOut` pose: on the dock (`is_on_dock`).
- A lake with no docks gives None (build a `LakeLayout` clone with `docks` cleared, or skip with a clear message if that is not possible; write what you did in Worker notes).

## Picture check (wave 1, after the gate)
Build the play binary (`flock /tmp/rotland-heavy.lock cargo build --profile play`), copy `assets/models.pack` into your worktree, then run each (one at a time, under the flock):
`target/play/rotland --save-dir=/tmp/r49-saves --boat=dock --shot=/tmp/r49-pics/01-dock.png` and the same for `shore` and `wade`. Look at each: the player stands on the dock / on the beach / in shallow water with the lake visible. `rowing` and `getout` are expected to show the player standing in water at the spot (no boat yet): write that in Worker notes, do not fix it here.

## Done when
`tools/gate.sh --task tasks/R49-01-boat-flags.md` ends `GATE: PASS`. Worker notes list: the five flags and their poses (one line each with the y and zone you measured), the module line the lead must add (`rotland` has no lib line: say "none"), the three pictures, and the `log::info!` text.

## Worker notes

**Status: NOT committed. The gate fails on scope only, see the first point.**

- **Scope blocker (lead decision needed).** The Lake boat row is drawn inside `draw_teleport_section` in `rotland/src/dev_panel/draw.rs`, which is not in this task's `Files:` line. The gate reads `Files:` from the merge-base, so I could not widen it. The `draw.rs` change is two lines (`use super::{boat_spots, metro_spots};` and `boat_spots::draw_row(ui, &view.boat_spots, actions);` placed just before the `metro_spots::draw_row` call). Fix: add `rotland/src/dev_panel/draw.rs` to `Files:` on main, then re-run the gate. Without it, the row is not drawn.
- Gate runs: quick = clippy PASS, test PASS (10 tests, `boat_flags`). Full = clippy PASS, test PASS (1778), numbers PASS, unused PASS, scope FAIL (draw.rs only).
- Shared lines: none added. `rotland` has no lib line. I did not touch `game/tests/all/main.rs`.
- Extra shared-looking change: `pub(crate) use boat::{boat_flag_pose, BoatFlag};` in `test_flags/mod.rs` (needed by `dev_panel/boat_spots.rs`).
- Files changed: `rotland/src/app/test_flags/{mod.rs,boat.rs,boat_tests.rs,apply.rs}`, `rotland/src/dev_panel/{boat_spots.rs,mod.rs}`, plus the draw.rs above.

**Poses** (first dock of seed 42, measured in tests; `zone_at` from `LakeLayout`):
- `dock`: on deck at `deck_y`, middle of the dock, facing the water end. `is_on_dock` = true.
- `rowing`: 6 m sideways from the dock end, at `water_level`. Zone Deep or Shallow (test).
- `shore`: 3 m inland from the shore sample nearest the dock start, ground height. Zone is **Beach**, not Land. The Beach band runs 0 to 14 m inland, so 3 m is dry sand. The brief's test said Land, which contradicts its own "dry beach 3 m" note; I tested Beach.
- `getout`: on deck 1 m in from the water end, at `deck_y`, facing the rowing spot. `is_on_dock` = true.
- `wade`: 6 m out from the same shore sample, ground height. Zone Shallow (test).
- No dock: all five return None (test).

**Teleport detail.** `--boat=` uses the existing `teleport_player_and_stream`, which snaps y to the physics ground and ignores the pose y. The dev panel button uses `TeleportPose` with `y: None`, the same as the flag. So the deck height is decided by the physics ground under the dock, not by `deck_y`.

**Pictures** (scratch saves `/tmp/r49-01-saves`, pics in `/tmp/r49-01-pics/`, sheet `/tmp/r49-01-pics/sheet.jpg`):
- `dock`: player on the dock, lake ahead. Good.
- `getout`: player at the end of the dock, boat spot ahead (no boat yet). Good.
- `shore`: player on sand facing the lake, dock visible. Good.
- `rowing`: lake with the shore behind, no clear player figure in frame. Not fixed here; check after R49-06b.
- `wade`: player beside the dock in shallow water. Hard to read at sheet size.
- Log line: `--boat=<name>: player at (x, y, z), yaw <yaw>` (info, from `test_flags/apply.rs`).

**Open questions.** None for the owner. For the lead: the `draw.rs` scope (above), and whether `rowing` needs a closer look once the boat exists.


## Gate report
- date: 2026-11-29
- base: main
- files changed (8): rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/boat.rs, rotland/src/app/test_flags/boat_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/dev_panel/boat_spots.rs, rotland/src/dev_panel/draw.rs, rotland/src/dev_panel/mod.rs, tasks/R49-01-boat-flags.md
- tests passed: 1778
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
