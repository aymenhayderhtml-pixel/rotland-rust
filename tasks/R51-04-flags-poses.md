# R51-04: `--horse=` test flags, plains pose finder, and F1 horse buttons

Wave 1 (compiles WITHOUT R51-01..03). Read first: `tasks/R51-common.md`, `rotland/src/app/test_flags/{mod,apply,boat,biome_pose}.rs`, `rotland/src/dev_panel/{mod,draw,actions,boat_spots}.rs`.

Test: horse_flag

Files: rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/horse_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/apply.rs, rotland/src/dev_panel/horse_spots.rs, rotland/src/dev_panel/mod.rs, rotland/src/dev_panel/draw.rs, rotland/src/dev_panel/actions.rs, tasks/R51-04-flags-poses.md

## Goal
Add `--horse=<spot>` CLI flag parsing, a deterministic plains picture-spot finder (using only `world::WorldGenerator` so Wave 1 compiles independently), and an F1 Dev Panel "Horse" button row. Wave 2/3 (`R51-06a`/`06b`) will wire the horse spawning and scripted tame runner into these poses.

## Do
1. `rotland/src/app/test_flags/horse.rs`:
   - `pub const HORSE_FLAG_NAMES: &str = "herd|coats|clips|approach|feed|follow|stay|tame";`
   - `pub enum HorseFlag { Herd, Coats, Clips, Approach, Feed, Follow, Stay, Tame }` with `parse(&str) -> Option<Self>` (case-insensitive) and `key(self) -> &'static str`.
   - `pub struct HorseFlagPose { pub pos: Vec3, pub yaw: f32, pub anchor_xz: Vec2 }`
   - `pub fn find_plains_anchor(gen: &world::WorldGenerator) -> Option<Vec2>`: scans outward in rings from camp (`120..1200 m`, step `32 m`) for an open flat `BiomeId::Plains` spot clear of lake water (`shore_distance > 12`), rivers (`water_at.is_none()`), roads (`distance_to_road` > 16 m), settlements, city, and `!gen.indoors(x,z)` over a 10 m radius.
   - `pub fn horse_flag_pose(gen: &world::WorldGenerator, flag: HorseFlag, ground_y: &dyn Fn(f32, f32) -> f32) -> Option<HorseFlagPose>`: places the player cleanly facing `anchor_xz` (`14 m` back for `herd`/`coats`/`clips`, `10 m` back for `approach`/`tame`, `2.0 m` back for `feed`/`follow`/`stay`), using Godot forward `(-sin yaw, -cos yaw)`.
2. `rotland/src/app/test_flags/mod.rs` and `apply.rs`:
   - Add `pub horse: Option<HorseFlag>` to `TestFlags` (`--horse=`), log warning with `HORSE_FLAG_NAMES` on unknown value.
   - In `apply.rs`: if `session.test_flags.horse` is `Some(flag)`, teleport player to `horse_flag_pose` (with `// R51-06a/06b hook: spawn pose horses / start tame run`).
3. `rotland/src/dev_panel/horse_spots.rs`, `mod.rs`, `draw.rs`, `actions.rs`:
   - `HORSE_BUTTONS: &[(&str, &str)]` with ONE button: `("Wild herd", "herd")` (LEAD FIXES 10; 06a connects it to the nearest real herd).
   - Build `horse_spots(world)` in `DevPanelView`, draw `horse_spots::draw_row` in `draw_teleport_section` using `DevAction::TeleportPose`.
4. `rotland/src/app/test_flags/horse_tests.rs`:
   - All 8 `HORSE_FLAG_NAMES` round-trip, unknown returns `None`.
   - On seeds `42` and `7`, `find_plains_anchor` succeeds, is `BiomeId::Plains`, dry, `!indoors`, and off roads.
   - Every `HorseFlag` pose stands on `Plains` at the stated distance and `forward(yaw)` faces `anchor_xz` (`dot > 0.99`).
   - `HORSE_BUTTONS` labels are unique and every key parses as a `HorseFlag`.

## Required checks
- `tools/gate.sh --task tasks/R51-04-flags-poses.md` in FOREGROUND -> `GATE: PASS`.

## Do NOT touch
`world/`, `game_world/`, `game/`, `rotland_ui/`, `tools/blender/`, `assets/`, `data/`, `LEAD.md`, `AGENTS.md`, `CLAUDE.md`, `.commandcode/`, `model`.

## LEAD FIXES (these win over the rest of this file)
- Until 06a is merged, `herd` uses the plains anchor. Put the "where does `herd` go" choice in one small function, so 06a can replace it in one place for both the flag and the F1 button.
- If no anchor is found, log a clear warning and leave the player where they are (no panic).

## Worker notes
- **Files changed:**
  - `rotland/src/app/test_flags/horse.rs` (new): `HORSE_FLAG_NAMES`, `HorseFlag`, `HorseFlagPose`, `find_plains_anchor`, `herd_anchor`, `horse_flag_pose`.
  - `rotland/src/app/test_flags/horse_tests.rs` (new): 5 unit tests covering flag round-trip, CLI parsing, seeds 42 and 7 plains anchors, all 8 poses/distances/facings, and `HORSE_BUTTONS`.
  - `rotland/src/app/test_flags/mod.rs`: added `horse: Option<HorseFlag>` (`--horse=`) to `TestFlags`.
  - `rotland/src/app/test_flags/apply.rs`: added `apply_horse_tp` with `// R51-06a/06b hook: spawn pose horses / start tame run`.
  - `rotland/src/dev_panel/horse_spots.rs` (new): `HORSE_BUTTONS` (`("Wild herd", "herd")`), `HorseSpot`, `horse_spots`, `draw_row`.
  - `rotland/src/dev_panel/mod.rs` and `rotland/src/dev_panel/draw.rs`: wired `horse_spots` into `DevPanelView` and `draw_teleport_section` using `DevAction::TeleportPose`. (`dev_panel/actions.rs` needed no edits since `TeleportPose` already handles `y: None`.)
- **Wiring notes for R51-06a / R51-06b:**
  - To send both `--horse=herd` and the F1 "Wild herd" button to a real herd, replace `rotland/src/app/test_flags/horse.rs::herd_anchor(wgen: &WorldGenerator) -> Option<Vec2>` (if it needs player position, pass `near: Vec2` into `herd_anchor` from `horse_flag_pose` / `apply.rs` / `horse_spots.rs`).
  - Pose horse spawning / scripted tame startup goes at `// R51-06a/06b hook: spawn pose horses / start tame run` in `rotland/src/app/test_flags/apply.rs::apply_horse_tp`.
- **Shared lines:** None (no shared files outside the task's `Files:` list were edited).
- **Known issues / skipped:** None; runtime game launch was not run (not requested for Wave 1).

## Gate report
- date: 2026-12-01
- base: main
- files changed (8): rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/horse.rs, rotland/src/app/test_flags/horse_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/dev_panel/draw.rs, rotland/src/dev_panel/horse_spots.rs, rotland/src/dev_panel/mod.rs, tasks/R51-04-flags-poses.md
- tests passed: 2020
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
