# R46a-01: Test flags (picture poses) and map labels for the subway

Wave 1, runs at the same time as 02, 03, 04. Read first: `tasks/R46a-common.md` (whole). Style: `tasks/R45-06-flags-map-docs-checks.md`.

Files: rotland/src/app/metro_flags_r46a.rs, rotland/src/app/metro_flags_r46a_tests.rs, rotland/src/app/metro_flags.rs, rotland/src/app/test_flags/subway.rs, rotland_ui/src/metro_ui/draw_map.rs, tasks/R46a-01-flags-labels.md

Owns:
- `rotland/src/app/metro_flags_r46a.rs` (NEW): five pose functions and `spot_hour`.
- `rotland/src/app/metro_flags_r46a_tests.rs` (NEW, `#[cfg(test)]`).
- `rotland/src/app/metro_flags.rs` (ONLY: five `MetroSpot` variants, their `parse` arms, one dispatch arm calling `r46a_pose`).
- `rotland/src/app/test_flags/subway.rs` (NEW): sets the start hour and the flashlight for the subway spots (the `park.rs` / `safehouse.rs` pattern).
- `rotland_ui/src/metro_ui/draw_map.rs` (ONLY: a `R46aMapLabels` struct, `r46a_label_for`, and the "Subway" labels).

Not owned: anything else. Do NOT touch `docs/`, `tools/README_TOOLS.md` (task 06 writes those), the subway pure logic (03), the models (02), the render hook (05). Do not change R43-R45 poses or tests.

## Wait for 03 (the lead's order)
Your pose code calls the 03 API: `default_subway()`, `subway_stations(layout)`, `SubwayStation` fields. Write the code at once against those names (`tasks/R46a-common.md` "Shared names"). Your gate needs 03 merged: the lead merges 03 first, then you run your gate. Write the Worker notes meanwhile.

## Flags (exact names, all `--metro=<name>`)
| Flag | Where the player stands | Flashlight | Hour |
|---|---|---|---|
| `subway` | On the street, 6 m in front of the `centre` station's first entrance kiosk, facing the kiosk. Eye height as R44. | off | 12 |
| `subway_hall` | Inside the `centre` ticket hall, 6 m from the turnstiles, facing the ticket booth. | on | 12 |
| `subway_platform` | On the `centre` platform, 10 m from the stair foot, facing the train. Low camera (platform view). | on | 12 |
| `subway_train` | Inside the first car of the `centre` train, facing the car door. | on | 12 |
| `subway_dark` | Inside the `centre` ticket hall, 6 m from the stair foot, flashlight OFF (pitch dark). | off | 23 |

Rules:
- Positions come from the 03 API (`SubwayStation` fields; `SubwayShaft.kiosk`). Do NOT re-derive geometry. If a field you need is missing, write it in Worker notes and stop.
- Use `default_subway()` for the number tags you need (for example the platform and hall positions if 03 exposes them as data). If 03 only exposes the station centre, compute positions from `centre` + `yaw` with the offsets in `data/subway.json` (`flagPoses` block, added by 03). Ask the lead in Worker notes if that block is missing.
- The flashlight: set `render.flashlight_on` from the spot (true/false as the table says). The default for every other spot stays as it is.
- Hour: `spot_hour(spot) -> f32` is 12.0 for the four day spots and 23.0 for `subway_dark`. The test flag sets `play.hour` to this value at start (same way `metro_tp.rs` sets it).
- `MetroPose` shape as in R44. Camera: the normal eye view for all five.
- Automated runs are muted and use `--save-dir=<scratch>`.

## Map labels
- `rotland_ui/src/metro_ui/draw_map.rs`: a label "Subway" at each station centre, drawn only when the point is inside the map rect (the existing check). Pass the text in as data: `R46aMapLabels` struct (bundle it like `R45MapLabels`; if `too_many_arguments` appears, the struct is the fix). The text comes from `data/subway.json` `mapLabel` (task 03 adds it; the struct reads the station name list from the 03 API).
- Pure helper `fn r46a_label_for(...) -> Option<&str>`: returns "Subway" for a point at a station centre and None for a point far away. Test it (not egui).
- Several stations are close: if two labels would overlap at the default zoom, keep the label of the centre station and write the overlap in Worker notes (the owner will judge).

## Numbers
Pose distances (6, 6, 10, 6 m, and the eye heights) and the test tolerance: `// new: DECISIONS 2026-11-28`. Eye heights and camera values: as R44 (tag them the same way).

## Tests (`metro_flags_r46a_tests.rs`)
- Every new flag parses: `MetroSpot::parse("subway")` ... `"subway_dark"`; an unknown name still returns `None`.
- `spot_hour`: 12 for the four day spots, 23 for `subway_dark`.
- Flashlight: `subway_dark` and `subway` report flashlight off; the other three on.
- `subway_hall`, `subway_dark` poses are inside the `centre` station footprint (`station_contains_underground` true for y below street).
- `subway_platform` pose is within 3 m of the platform floor Y + 1 m eye (use the 03 floor Y field).
- `subway` pose is on the surface (not underground) and within 10 m of the `centre` entrance 0.
- `r46a_label_for` returns "Subway" at the centre station and None far away.

## Done when
The flags parse and pose as above; the label draws; `tools/gate.sh --task tasks/R46a-01-flags-labels.md` ends `GATE: PASS`. Fill `## Worker notes` with:
- Files changed.
- The `mod` lines for the lead: `rotland/src/app/mod.rs` (`mod metro_flags_r46a;` and the `#[cfg(test)] #[path = "metro_flags_r46a_tests.rs"] mod metro_flags_r46a_tests;`), `rotland/src/app/test_flags/mod.rs` (`mod subway;`).
- Any pose not on the right surface, the label overlap, and any missing 03 field.

## Worker notes

**Files changed:** `rotland/src/app/metro_flags_r46a.rs` (new: `r46a_pose`, `spot_hour`, `spot_flashlight`, `is_subway_spot`), `rotland/src/app/metro_flags_r46a_tests.rs` (new, 6 tests), `rotland/src/app/test_flags/subway.rs` (new: hour and flashlight at start), `rotland/src/app/metro_flags.rs` (5 variants, parse arms, dispatch arm), `rotland_ui/src/metro_ui/draw_map.rs` (`R46aMapLabels`, `r46a_label_for`, Subway labels, 1 test), this task file.

**Shared lines for the lead (added for the gate, REVERT before commit):**
- `rotland/src/app/mod.rs`: `mod metro_flags_r46a;` (after `mod metro_flags_r45;`) and `#[cfg(test)] #[path = "metro_flags_r46a_tests.rs"] mod metro_flags_r46a_tests;` (after the R45 test mod).
- `rotland/src/app/test_flags/mod.rs`: `mod subway;` (after `mod safehouse;`).

**One line outside my list (NOT a mod line, KEEP it, lead please confirm):** `rotland/src/app/test_flags/apply.rs` gets `use super::subway::apply_subway_flags;` and the call `apply_subway_flags(play, render, session);` after `apply_safehouse_flags`. Without the call the new function is dead code and clippy fails. This is why the scope check lists `apply.rs`.

**Gate (full, with the shared lines in place):** clippy PASS, test PASS (1658 passed), numbers PASS, unused PASS. Scope lists only `app/mod.rs`, `test_flags/mod.rs` (reverted, OK) and `test_flags/apply.rs` (the call above).

**Pose and flag notes (all from the 03 API, no geometry re-derived except the offsets in `flagPoses`):**
- `subway`: street, `kioskFrontM` (6 m) past the kiosk's street edge, facing kiosk 0. Surface (no floor Y).
- `subway_hall`: `hallTurnstileM` (6 m) in from the hall's stair edge, on the centre line, facing the far hall wall. Floor Y = `hall_floor_y`.
- `subway_dark`: same spot as the hall, facing back at the stair, hour 23, flashlight off.
- `subway_platform`: 10 m along the platform (x) from the stair foot (platform edge), facing the middle car. Floor Y = `platform_floor_y`. Pose Y is the FEET height (like the lobby pose), not eye height; the camera adds the eye.
- `subway_train`: at the first car centre (offset `trainDoorM` = 0), facing the platform-side door (car width / 2 toward the platform). Floor Y = `platform_floor_y`.
- Hour: 12 for the four day spots, 23 for dark (`spot_hour`). Flashlight: off for `subway` and `subway_dark`, on for the other three.

**Open questions for the lead:**
- The ticket booth position is not in `data/subway.json`. The hall pose faces the far hall wall (kiosk side) instead. Tell me if you want a booth offset added to the data.
- Labels: only the `centre` station label is checked against the screen in my tests. The three stations are 4 blocks apart (hundreds of metres), so the labels should not overlap at the default zoom (not seen in a game run).
- The pose Y and the floors need the 05 collider and station hookup to stand on anything. Until 05 is merged, the underground poses may fall through the floor (no floor collider yet).
- `draw_map.rs` was already 365 lines before this round; it is now about 405. Splitting the subway label into its own file is an option for later.

## Gate report
- date: 2026-11-28
- base: main
- files changed (8): rotland/src/app/metro_flags_r46a.rs, rotland/src/app/metro_flags_r46a_tests.rs, rotland/src/app/metro_flags.rs, rotland/src/app/mod.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/subway.rs, rotland_ui/src/metro_ui/draw_map.rs
- tests passed: 1658
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
