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

## Gate report
