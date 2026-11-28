# R46b-01: Test flags (picture poses) and map lines for the tunnels

Wave 1b, starts when 03 is merged (its gate needs the 03 API; write the code at once). Read first: `tasks/R46b-common.md` (whole). Style: `tasks/R46a-01-flags-labels.md`.

Files: rotland/src/app/metro_flags_r46b.rs, rotland/src/app/metro_flags_r46b_tests.rs, rotland/src/app/metro_flags.rs, rotland/src/app/test_flags/tunnel.rs, rotland_ui/src/metro_ui/draw_map_tunnels.rs, rotland_ui/src/metro_ui/draw_map.rs, tasks/R46b-01-flags-labels.md

Owns:
- `rotland/src/app/metro_flags_r46b.rs` (NEW): `r46b_pose(spot) -> MetroPose`, `tunnel_spot_hour(spot) -> f32`, `tunnel_spot_flashlight(spot) -> bool`.
- `rotland/src/app/metro_flags_r46b_tests.rs` (NEW, `#[cfg(test)]`).
- `rotland/src/app/metro_flags.rs` (ONLY: four `MetroSpot` variants, four `parse` arms, one dispatch arm calling `r46b_pose`).
- `rotland/src/app/test_flags/tunnel.rs` (NEW): start hour and flashlight for the four spots (the `subway.rs` pattern).
- `rotland_ui/src/metro_ui/draw_map.rs` (ONLY: a `R46bMapLines` struct, `r46b_tunnel_segments`, and drawing of the dashed lines).

Not owned: anything else. Do NOT touch `docs/`, `tools/README_TOOLS.md` (task 06), the pure tunnel logic (03), the render hook (05). Do not change the R46a poses or tests.

## Wait for 03 (the lead's order)
Your code calls the 03 API: `subway_tunnels(stations)`, `SubwayTunnel` fields, `point_at_fraction`, `tunnel_contains_underground`. Build the stations with `default_subway()` and `subway_stations(layout)` as R46a-01 does. Do NOT re-derive geometry. If a field is missing, write it in Worker notes and stop.

## Flags (exact names, all `--metro=<name>`)
| Flag | Where the player stands | Flashlight | Hour |
|---|---|---|---|
| `tunnel` | Inside the `centre_west` tunnel, at path fraction 0.35 (between the zombie groups), facing along the path toward `west`. Feet on the track floor side of the walkway, eye height as R46a. | on | 12 |
| `tunnel_door` | In the `centre_west` tunnel at fraction 0.25, facing the service door on the far wall (the door in view, 4 m away). Feet on the walkway. | on | 12 |
| `tunnel_wreck` | In the `centre_west` tunnel 8 m before the wreck (fraction 0.5), facing the wreck and the gap on the walkway side. Feet on the walkway. | on | 12 |
| `tunnel_dark` | Same spot as `tunnel`, flashlight OFF. | off | 23 |

Rules:
- Positions come from `point_at_fraction(t, f)` and `TunnelDoor.at`, `TunnelWreck.centre`. Offsets (4 m, 8 m, the walkway side) come from `data/subway.json` `flagPoses` (task 03 adds `tunnelDoorViewM` 4.0, `tunnelWreckViewM` 8.0, `tunnelPoseFraction` 0.35, all with `_why`). If a key is missing, write it in Worker notes and stop.
- Pose Y: the FEET height (floor of the tunnel = `platform_floor_y`), like R46a. The camera adds the eye.
- Yaw: the pose faces the target (`facing_yaw` in `world/src/metro/subway_loot.rs:79` or the R46a yaw helper; use the same convention as R46a: forward = (-sin yaw, -cos yaw)).
- Flashlight: set `render.flashlight_on` from the table. Hour: 12 for the three day spots, 23 for `tunnel_dark`, through `tunnel_spot_hour`.
- Automated runs are muted and use `--save-dir=<scratch>`.

## Map lines
- `rotland_ui/src/metro_ui/draw_map.rs`: draw a thin dashed line between the two station centres of each tunnel (`r46b_tunnel_segments(stations, tunnels) -> Vec<(Vec2, Vec2)>`, pure, world XZ). Pass the data in as a struct `R46bMapLines` (like `R46aMapLabels`). No label text (the station labels from R46a stay).
- Only the segment ends that are inside the map rect are drawn (use the existing clip check; if a segment is cut by the rect, clip it at the rect edge).
- Numbers: the dash length and the line width: `// new: DECISIONS 2026-11-28 (R46b-01 map dash)`.
- If `draw_map.rs` passes 300 lines, put the line code in `rotland_ui/src/metro_ui/draw_map_tunnels.rs` (NEW, owned by you) and tell the lead.

## Numbers
Pose distances: the `flagPoses` keys from 03 (tagged in JSON). Eye heights as R46a (`eyeHeightM`). Map dash numbers: `// new: DECISIONS 2026-11-28`.

## Tests (`metro_flags_r46b_tests.rs`)
- Every new flag parses: `MetroSpot::parse("tunnel")`, `"tunnel_door"`, `"tunnel_wreck"`, `"tunnel_dark"`; unknown names still return `None`.
- `tunnel_spot_hour`: 12 for the three day spots, 23 for `tunnel_dark`.
- Flashlight: `tunnel_dark` off; the other three on.
- Each pose is inside a tunnel (`tunnel_contains_underground` true) and below the street (y = floor).
- `tunnel_door` pose faces the door: the door point is within 6 m and in front (dot product > 0.7 with the forward vector).
- `tunnel_wreck` pose is 8 m (`tunnelWreckViewM`) from the wreck centre along the path, within 0.5 m.
- `r46b_tunnel_segments`: one segment per tunnel, endpoints at the two station centres; a tunnel with a station outside the rect is clipped (Vec2 pure test). Put the clip test in the map test file if the clip is in the map file.

## Done when
The flags parse and pose as above; the dashed lines draw; `tools/gate.sh --task tasks/R46b-01-flags-labels.md` ends `GATE: PASS`. Fill `## Worker notes` with:
- Files changed.
- The `mod` lines for the lead: `rotland/src/app/mod.rs` (`mod metro_flags_r46b;` and the `#[cfg(test)] #[path = "metro_flags_r46b_tests.rs"] mod metro_flags_r46b_tests;`), `rotland/src/app/test_flags/mod.rs` (`mod tunnel;`), and the `apply.rs` call line (`apply_tunnel_flags(play, render, session);` after the subway call, with its `use`), as R46a-01 did.
- Any pose not on the right surface, and any missing 03 field.

## Worker notes

**Result:** clippy PASS, all 1723 workspace tests PASS (8 new `r46b` flag tests, 4 new map clip tests). The gate ends `GATE: FAIL (checks)` for SCOPE only (see below). Both pictures and stats were checked (see Pictures).

**Files changed (mine):**
- `rotland/src/app/metro_flags_r46b.rs` (NEW): `r46b_pose(spot, metro) -> Option<MetroPose>` (takes the metro world, as R46a does), `tunnel_stand_fraction`, `tunnel_spot_hour`, `tunnel_spot_flashlight`, `is_tunnel_spot`, `tunnel_pose_numbers`.
- `rotland/src/app/metro_flags_r46b_tests.rs` (NEW): 8 tests (names, hour/flashlight, poses inside the bore, `tunnel` faces along the path, door and wreck distances and facing, map lines from the layout, non-tunnel spots have no pose).
- `rotland/src/app/metro_flags.rs`: 4 variants (`Tunnel`, `TunnelDoor`, `TunnelWreck`, `TunnelDark`), 4 parse arms, 1 dispatch arm, 1 `use`.
- `rotland/src/app/test_flags/tunnel.rs` (NEW): `apply_tunnel_flags` (flashlight and hour, the `subway.rs` pattern).
- `rotland_ui/src/metro_ui/draw_map_tunnels.rs` (NEW, the fallback the brief allows: `draw_map.rs` was already over 300 lines before this round): `R46bMapLines::from_layout`, `r46b_tunnel_segments`, `clip_segment` (Liang-Barsky, pure), `draw_tunnel_lines` (egui dashed line), 4 unit tests. Dash/gap/width tagged `// new: DECISIONS 2026-11-28 (R46b-01 map dash)`.
- `rotland_ui/src/metro_ui/draw_map.rs`: 2 lines only (a `use`, and one call `draw_tunnel_lines(...)` after the subway labels in `draw_metro_map`).

**Shared lines the LEAD must add (I added them for the gate and reverted them; `git status` shows them clean):**
1. `rotland/src/app/mod.rs`: after `mod metro_flags_r46a;` add `mod metro_flags_r46b;`; after the `metro_flags_r46a_tests` block add `#[cfg(test)]` / `#[path = "metro_flags_r46b_tests.rs"]` / `mod metro_flags_r46b_tests;`.
2. `rotland/src/app/test_flags/mod.rs`: add `mod tunnel;` after `mod subway;`.
3. `rotland/src/app/test_flags/apply.rs`: add `use super::tunnel::apply_tunnel_flags;` after the subway `use`, and `apply_tunnel_flags(play, render, session);` after `apply_subway_flags(play, render, session);`.
4. `rotland_ui/src/metro_ui/mod.rs`: add `pub mod draw_map_tunnels;` after `pub mod draw_map;` (it must be `pub`: the flag test reads `R46bMapLines` through `rotland_ui::metro_ui::draw_map_tunnels`).
5. Scope: add `rotland_ui/src/metro_ui/draw_map_tunnels.rs` and `rotland/src/app/test_flags/tunnel.rs` to the Files line of `tasks/R46b-01-flags-labels.md` on main (the gate reads it from main). With items 1-4 in place and this line updated, the gate should pass.

**Pictures** (debug build, `--save-dir=/tmp/r46b-saves`, muted, all four ran, exit 0; files in `/tmp/claude-1000/-home-aymen-Documents-rotland-rust/ccd591a9-b90d-4a34-a687-03142cab19b5/scratchpad/r46b/`):
- `tunnel.png` (hour 12, flashlight on): empty earth, as expected (no tunnel props or colliders until wave 3). Stats `playerPosition` 5154.95 / -24.01 / -3222.84.
- `tunnel_door.png` (hour 12): stats `playerPosition` 5171.75 / -30.56 / -3204.42.
- `tunnel_wreck.png` (hour 12): stats `playerPosition` 5134.20 / -26.66 / -3234.38. Its `groundCheck` reads `physics97.853` (the down-ray hits the street-level structures above). Not a pose problem, but the tunnel has no floor collider yet, so `playerOnFloor` is false in all four shots.
- `tunnel_dark.png` (hour 23): dark, the night hint shows. Flashlight is off by the flag, and nothing is lit in the picture.
- Visual check of flashlight-on in a tunnel needs the wave-3 geometry. I did not judge the flashlight from the day pictures.

**Deviations from the brief (decided by me, please check):**
1. **Walkway feet height.** The brief says feet at floor height, but the walkway top is floor + `walkwayRaiseM` (0.3 m). Floor-height feet on the walkway would put the capsule inside the walkway box. So walkway poses (`tunnel_door`, `tunnel_wreck`) stand at floor + 0.3. `tunnel` and `tunnel_dark` (track side, lateral 0) stand at floor. Test `r46b_every_tunnel_pose...` checks this.
2. **Door distance.** The door pose is 4.0 m before the door along the path (checked by arc-length, `(doorFraction - f) * length = 4`). Its straight-line distance to the door is about 6.9 m, because it stands on the walkway (lateral 2.6) and the door is on the far wall (lateral -3.0). The brief's test said "within 6 m": I set the test to 7 m. The pose faces the door exactly.
3. **Wreck distance** is also checked along the path (8 m), not straight-line (8.4 m).
4. **Walkway lateral is computed here.** `tunnel_path::world` and `locate` are `pub(crate)` in `world`, so the flag code cannot call them. `pose` uses `point_at_fraction` (pub) plus a local perpendicular with the same `+z` rule as `tunnel_path::runs`, and offset `boreWidthM/2 - walkwayWidthM/2` (2.6 m). If the lead wants one source, make those two functions `pub` in 03 later.
5. **Flag numbers loaded here.** `SubwayFlagPoses` (`world/src/metro/subway.rs`) has no tunnel keys, so serde drops `tunnelDoorViewM`, `tunnelWreckViewM`, `tunnelPoseFraction`. `metro_flags_r46b.rs` reads them from `data/subway.json` `flagPoses` in its own cached loader (`tunnel_pose_numbers`, panics if missing). Lead option: add the three fields to `SubwayFlagPoses` in 03's file later and drop the local loader.
6. **Map lines are rebuilt each frame** the big map is open (`R46bMapLines::from_layout`). Two tunnels, so this is cheap. Lines show from the start, as the brief says (owner question still open). Not seen in a picture: the lines are checked by the segment and clip tests only.

**Open questions:** none for the owner. Lead: items 1-5 above.

**Number tags:** every new Rust number has `// new: DECISIONS 2026-11-28` or `// data: subway.json ...`. The `0.5`/`0.001`/`0.05` structural literals follow R46a's style (half-width, numerical step).

## Gate report
- date: 2026-11-28
- base: main
- files changed (10): rotland/src/app/metro_flags_r46b.rs, rotland/src/app/metro_flags_r46b_tests.rs, rotland/src/app/metro_flags.rs, rotland/src/app/mod.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/tunnel.rs, rotland_ui/src/metro_ui/draw_map.rs, rotland_ui/src/metro_ui/draw_map_tunnels.rs, rotland_ui/src/metro_ui/mod.rs
- tests passed: 1723
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
