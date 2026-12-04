# R57-01: camp test flags and camera poses (pictures per level)

Wave 1. Read first: `tasks/R57-common.md`, `rotland/src/camp_upgrade_view.rs:17-65` (existing `--camp-levels`), `rotland/src/app/test_flags/mod.rs:56-118` (`TestFlags`), `rotland/src/app/test_flags/apply.rs`, `rotland/src/app/test_flags/tp.rs`, `rotland/src/app/test_flags/broken_loops.rs:1-60` (flag style), `rotland/src/app/test_flags/biome_pose.rs:19-30` (pose style), `rotland/src/app/start_world.rs:98-99` (`camp = world_gen.settlements()[0]`).

Test: camp_pose

Files: rotland/src/app/test_flags/camp_pose.rs, rotland/src/app/test_flags/camp_pose_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/apply.rs, rotland/src/camp_upgrade_view.rs, tasks/R57-01-camp-flags.md

## Goal
Other helpers and the lead can take camp pictures for every upgrade level from a command line, before any new part exists. Nothing here changes gameplay.

## Do
1. `camp_upgrade_view.rs`: `parse_camp_levels` also accepts the word `max` (case-insensitive). `max` = the max level of each line from `CampUpgradesConfig::load_default()` (walls, guards, workshop, traders, gunsmith; use `max_level(line)`). Add the matching `#[test]` next to the existing `test_parse_camp_levels`.
2. `test_flags/camp_pose.rs` (NEW, under 200 lines):
   - `pub enum CampPose { North, East, South, West, Inside, Overview }` with `parse(&str) -> Option<Self>` (case-insensitive) and `key(self) -> &'static str`.
   - `pub const CAMP_POSE_FLAG_NAMES: &str = "north|east|south|west|inside|overview";`
   - `pub fn camp_pose_xz(pose, site_center: Vec2, site_yaw: f32, wall_radius: f32) -> (Vec2, f32)`: returns the player spot and Godot yaw facing the camp centre (yaw formula from AGENTS.md rule 7: forward = `(-sin yaw, -cos yaw)`). Outside poses stand `CAMP_POSE_OUT_M` = 26.0 m from the centre on the named side (north = -Z in local camp space, use `site_yaw` to rotate). `inside` stands 8.0 m south of the centre, looking north (toward the gate). `overview` stands 40.0 m out on the north side at height +0 (camera looks at centre). Put each number in a `// new: DECISIONS 2026-12-04 (test pose distance, not gameplay)` comment.
   - `pub fn camp_pose_label(pose, levels: world::CampLevels) -> String` returns `"Camp pose north, levels W1 G2 K0 T3 S0"`.
3. `test_flags/mod.rs`: add `pub camp_pose: Option<CampPose>` to `TestFlags` and parse `--camp-pose=<name>` in `from_args` (unknown value: `log::warn!` like the other flags, then `None`).
4. `test_flags/apply.rs`: when `camp_pose` is set and the play scene starts, teleport the player with the existing tp helper (copy the call pattern of `broken_loops.rs`), set the camera yaw toward the centre, and show the label with `ui.hud.notify(...)` (same call as `rotland/src/app/frame_camp.rs:155`). Levels come from the camp save/flags as they are; the label reads `play_state.camp.levels()`.
5. Tests (`camp_pose_tests.rs`, NEW, `#[cfg(test)]` module or file under `test_flags/`):
   - `parse` accepts each name in any case and rejects `"up"`.
   - North pose spot: distance to centre is 26.0 (within 0.01) and it lies on the -Z side for `site_yaw = 0`.
   - Each of the four sides is 90 degrees from the next (dot product of the offsets ~0).
   - `inside` is closer than the wall radius; `overview` is farther than 26.
   - The label contains all five levels for `CampLevels { walls: 1, guards: 2, workshop: 0, traders: 3, gunsmith: 0 }`.
   - Level parse: `max` gives `walls 3, guards 3, workshop 3, traders 4, gunsmith 3` (check the real config; if the JSON max differs, assert the JSON max instead).
   - Old form `1,2,0,3` and `1,2,0,3,1` still parse (existing test stays green).

## Do not
- No new gameplay numbers beyond the pose distances. No change to `CampLevels` or the save format.
- Do not edit `rotland/src/app/state.rs`, `rotland/src/main.rs`, any `mod.rs` that is not listed (except `test_flags/mod.rs`, listed).
- No sounds. No new camp models or data files.
- Do NOT run the game in this task; the lead runs the pictures in wave 3.

## How to see it (for the lead, after merge)
`flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/r57-saves --camp-levels=max --camp-pose=north --hour=12 --shot=/tmp/r57-pics/max_north.png`

## Worker notes
- Changed: `rotland/src/camp_upgrade_view.rs` (`max` word in `parse_camp_levels`, new helper `max_camp_levels`, test `camp_pose_levels_max_word`), `rotland/src/app/test_flags/camp_pose.rs` (NEW: `CampPose`, `camp_pose_xz`, `camp_pose_label`, `apply_camp_pose`), `rotland/src/app/test_flags/camp_pose_tests.rs` (NEW, 10 tests, all `camp_pose_*`), `rotland/src/app/test_flags/mod.rs` (`camp_pose` field, parse of `--camp-pose`, `CAMP_POSE_FLAG_NAMES` re-export), `rotland/src/app/test_flags/apply.rs` (one call, placed before the nvg block).
- Flag names: `--camp-levels=max`, `--camp-pose=north|east|south|west|inside|overview`.
- Shared lines: none needed. Nothing added to `game/tests/all/main.rs` or any other shared file.
- Pose details: the four sides use the wall radius from `CampLayoutConfigData::load_default()` as a minimum distance (`max(26, wall_radius)`). With the current `wallRadius` of 20 this is always 26 m, so it changes nothing today. Pose spots face the camp centre.
- Level label: `Camp pose <side>, levels W<walls> G<guards> K<workshop> T<traders> S<gunsmith>` (K = workshop, S = gunsmith; letters are mine, not from the brief).
- `max` reads `data/camp_upgrades.json`: walls 3, guards 3, workshop 3, traders 4, gunsmith 3.
- Gate needed `assets/models.pack` copied into the worktree (gitignored); no game run was done.
- Open question: none for the lead. Pictures are for wave 3 as the brief says.

## Gate report
- date: 2026-12-04
- base: main
- files changed (6): rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/camp_pose.rs, rotland/src/app/test_flags/camp_pose_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/camp_upgrade_view.rs, tasks/R57-01-camp-flags.md
- tests passed: 2491
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
