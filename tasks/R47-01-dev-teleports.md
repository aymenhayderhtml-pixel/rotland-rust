# R47-01: Dev panel teleports to the New Halden places

Owner ask (2026-11-29, play test): the F1 Dev Panel "Teleport" row only has Camp Spawn, Nearest POI,
City core / City entry / Camp road / Lake (those are OLD Ashford, `rotland/src/dev_panel/mod.rs` `city_spots`).
Add buttons for the new New Halden (metro) places so the owner can jump straight to them.

Files: rotland/src/dev_panel/metro_spots.rs, rotland/src/dev_panel/mod.rs, rotland/src/dev_panel/draw.rs, rotland/src/dev_panel/actions.rs, rotland/src/app/metro_flags.rs, tasks/R47-01-dev-teleports.md

## What to build
- NEW `rotland/src/dev_panel/metro_spots.rs`: `metro_spots(world) -> Vec<(&'static str, MetroPose-or-(Vec3,yaw,Option<y>))>`
  that REUSES the existing `--metro=<spot>` pose code (`rotland/src/app/metro_flags.rs` `metro_pose(spot, ...)` and the
  R44/R45/R46a/R46b pose helpers it dispatches to). Do NOT invent new coordinates. Read how `--metro=` is applied at
  startup (grep `metro_pose(` in `rotland/src/app/`) and copy how it gets `MetroWorld`, town centre, eye height.
- Buttons (label -> existing spot): "NH edge" -> edge, "NH centre" -> core, "Highway" -> highway, "Hospital" -> hospital,
  "Police" -> police, "Fire stn" -> fire, "Army line" -> armyline, "Climb tower" -> climb, "Radio mast" -> radio,
  "Safe house" -> safehouse, "Roof camp" -> rooftop_camp, "Park" -> park, "Stadium" -> stadium,
  "Subway" -> subway (street kiosk), "Platform" -> subway_platform, "Tunnel" -> tunnel.
  If a spot name does not exist, skip it and list it in Worker notes.
- Teleport must use the pose's Y when it has one (`MetroPose.y`: rooftops, underground). Look at `DevAction::Teleport`
  and `teleport_player` / `place_player` in `actions.rs`: if they snap to the ground height, add a variant
  (e.g. `DevAction::TeleportPose { pos: Vec3, yaw: f32, keep_y: bool }`) so roof and underground spots land on the
  roof / platform floor, not on the street or the terrain above the subway. Also set the player's yaw.
  `--metro=` poses set the facing; copy that.
- Draw: a second labelled row under the existing teleport buttons, title "New Halden", buttons wrap
  (`ui.horizontal_wrapped`). Keep `draw.rs` under ~340 lines: put the row drawing in `metro_spots.rs` if needed.
- Compute the spot list once (cache it like `city_spots` is used) not every frame if it is slow.
- Only if `metro_flags.rs` needs a tiny `pub` change to make a helper callable. No other edits there.

## Tests
- In `metro_spots.rs` `#[cfg(test)]`: if the poses need the full world, a pure test of the label -> spot table
  (every label maps to a spot name that `MetroSpot::parse` accepts) is enough.

## Rules
- No new numbers without a source tag (see AGENTS.md rule 8). No sounds. Never run the game without
  `--save-dir=/tmp/r47-saves`. Never `pkill -f`. Never `git add -A`.

## Worker notes
- Added 16 buttons under a "New Halden" title (wrapped row, under the Ashford city row): NH edge (edge), NH centre (core),
  Highway, Hospital, Police, Fire stn (fire), Army line (armyline), Climb tower (climb), Radio mast (radio),
  Safe house (safehouse), Roof camp (rooftop_camp), Park, Stadium, Subway (subway), Platform (subway_platform), Tunnel (tunnel).
  All 16 spot names exist in `MetroSpot::parse`; none skipped.
- Poses come from `metro_flags::metro_pose` (same as `--metro=`), built once when the world loads and cached in
  `DevPanelState.metro_spots`. Town centre lookup copied from `metro_tp.rs`.
- New `DevAction::TeleportPose { pos, yaw, y }`. With `y` (roof, platform, tunnel floor) the player is placed at that
  height and held there (new `landing_keep_y` flag), so the ground snap does not move them. Without `y` it uses the
  normal teleport. Both set the player's yaw and the camera rig yaw.
- NOT copied from `--metro=`: the camera `top` override (not used by these spots), the clock/hour and flashlight
  settings (`metro_flags_r45::spot_hour`). Subway and tunnel buttons keep the current hour and flashlight, so the
  tunnel and platform may look dark. Say if the owner wants those set too.
- SHARED LINE FOR LEAD (not committed by me, reverted): `rotland/src/app/mod.rs` line 30 must change
  `mod metro_flags;` to `pub(crate) mod metro_flags;`. Without it the dev panel cannot see `app::metro_flags` and clippy fails.
  The gate's scope check flags app/mod.rs for this reason only.
- `draw.rs` is 342 lines (one call line added). Over the ~340 guide by 2; not split.
- Unsure: none else. Test: pure label table test (every label parses to a spot) and a unique-label test in metro_spots.rs.
- Full gate with the shared line in place: clippy PASS, tests PASS (1747), scope FAIL on app/mod.rs only.


## Gate report
- date: 2026-11-29
- base: main
- files changed (5): rotland/src/app/mod.rs, rotland/src/dev_panel/actions.rs, rotland/src/dev_panel/draw.rs, rotland/src/dev_panel/metro_spots.rs, rotland/src/dev_panel/mod.rs
- tests passed: 1747
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
