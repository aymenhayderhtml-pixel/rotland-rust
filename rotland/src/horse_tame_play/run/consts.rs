
/// The `--horse=tame` pass rules (the owner's 1-2 minute visit, 3 feeds, the horse follows 15 m).
// new: DECISIONS 2026-12-01 (owner choice: a taming visit of 1-2 minutes, LEAD FIXES 1)
pub const PASS_MIN_S: f32 = 60.0;
// new: DECISIONS 2026-12-01 (owner choice: a taming visit of 1-2 minutes, LEAD FIXES 1)
pub const PASS_MAX_S: f32 = 120.0;
// data: horse.json feedsNeeded (the run checks the real count in the tests)
pub const FOOD_NEEDED: u32 = 3;
/// The horse must follow the player this far for the run to pass.
// new: DECISIONS 2026-12-01 (pass rule from the R51-06b brief: the horse follows 15 m)
pub const FOLLOW_NEED_M: f32 = 15.0;
/// The run gives this much apple food at the start (more than the 3 it needs).
// new: DECISIONS 2026-12-01 (food for the scripted run: five, so a wasted feed would show)
pub const START_APPLES: u32 = 5;
/// How long the tame run may take before it gives up.
// new: DECISIONS 2026-12-01 (run time limit, a little over the 120 s pass limit)
pub const RUN_LIMIT_S: f32 = 180.0;
/// How far the crouched player stands from the horse to feed it (inside the 2.5 m feed range).
// new: DECISIONS 2026-12-01 (feed standing distance, 0.5 m inside feedRangeM)
pub const STAND_M: f32 = 2.0;
/// The distance the tame pose stands from a real horse.
// new: DECISIONS 2026-12-01 (tame pose: start 10 m from a real horse, as the brief says)
pub const POSE_DIST_M: f32 = 10.0;
/// How far from a waypoint the home walk counts as reached.
// new: DECISIONS 2026-12-01 (waypoint reach distance on the home walk)
pub(super) const WAYPOINT_REACH_M: f32 = 2.0;
/// The home pass rule: within this many metres of the player, inside the camp's clear zone, in time.
// new: DECISIONS 2026-12-01 (home pass rule from the R51-06b brief: within 8 m)
pub const HOME_NEAR_M: f32 = 8.0;
/// Time limit of the home run.
// new: DECISIONS 2026-12-01 (home run time limit, from the R51-06b brief)
pub const HOME_LIMIT_S: f32 = 60.0;
/// How far outside the clear zone the home run starts.
// new: DECISIONS 2026-12-01 (home start, 40 m outside the clear zone, from the R51-06b brief)
pub const HOME_START_OUTSIDE_M: f32 = 40.0;
/// Mouse turn: camera yaw changes by `-dx * MOUSE_SENSITIVITY` (game/src/camera_rig.rs).
// data: camera_rig.rs MOUSE_SENSITIVITY 0.003
pub(super) const MOUSE_SENSITIVITY: f32 = 0.003;
/// Fraction of the remaining yaw error turned each frame.
// new: DECISIONS 2026-12-01 (scripted turn gain, a smooth look at the target)
pub(super) const TURN_GAIN: f32 = 0.5;
/// Most mouse pixels one frame may turn the view by.
// new: DECISIONS 2026-12-01 (most mouse pixels per frame for a scripted turn)
pub(super) const TURN_MAX_PX: f32 = 300.0;
/// Window over which the player's speed is measured.
// new: DECISIONS 2026-12-01 (speed measurement window, a quarter second)
pub(super) const SPEED_WINDOW_S: f32 = 0.25;
/// The id of the test tamed horse (`--horse=follow|stay`), far from every real id.
// new: DECISIONS 2026-12-01 (test tamed horse id, kept far from the wild ids)
pub(super) const TEST_TAMED_ID: u64 = 1 << 50;
/// How far to the side of the player the test tamed horse stands.
// new: DECISIONS 2026-12-01 (test tamed horse side offset)
pub(super) const SIDE_M: f32 = 3.0;
