# R60-10: job pins and notes on the map screen (fix pass)

Read first: `tasks/R60-common.md`, the "Not done" part of Worker notes in `tasks/R60-07-job-screen-pins.md`.

Test: job_map

Files: rotland_ui/src/map_ui/view.rs, rotland_ui/src/map_ui/draw.rs, rotland/src/app/frame_ui/hub.rs, rotland/src/app/frame_ui/job_view.rs, game_camp/src/map/job_pins.rs, game/tests/all/job_pin_tests.rs, tasks/R60-10-map-screen-pins.md

## Do
1. `map_ui/view.rs`: add `job_pins` and `job_notes` to `MapView`. Fill them where the view is built (`frame_ui/hub.rs`) from `job_view::job_pins`.
2. `map_ui/draw.rs`: draw `job_pins` after the normal markers (the `Job` arm exists). Draw `job_notes` as small muted lines in the top-left of the map.
3. `job_pins.rs`: the notice shows a readable building name ("No known gas station on the map yet", "house" for `house_small`), not the raw id. Names come from existing data or label code if there is one; otherwise replace `_` with a space and drop a trailing size word. Update the `job_pin_` tests that check the text.

## Tests (prefix `job_map_`, in `job_pin_tests.rs`)
- `job_map_notice_uses_readable_building_name`.

## Worker notes
- Done step 1: `MapView` (`rotland_ui/src/map_ui/view.rs`) has `job_pins: &[game::MapMarker]` and `job_notes: &[String]`. Filled in `rotland/src/app/frame_ui/hub.rs` from `job_view::job_pins(play_state, world, player_xz)`.
- Done step 2: `rotland_ui/src/map_ui/draw.rs` draws `job_pins` with `draw_bounty_icon` after the normal markers; `job_notes` are drawn as muted 12 px lines from the top-left (6 px in, 14 px apart).
- Done step 3: `game_camp/src/map/job_pins.rs` has `pub fn building_label` (drops a trailing `small` / `large` / `big`, `_` becomes a space). Notice now reads "No known gas station on the map yet" and "No known house on the map yet". Test `job_pin_clear_with_none_known_gives_notice_and_no_pin` updated to "gas station".
- New test: `job_map_notice_uses_readable_building_name` in `game/tests/all/job_pin_tests.rs`. It checks through `job_pin_markers` only, because `game_camp::map` does not re-export `building_label` (that would need the lead-only `game_camp/src/map/mod.rs` line).
- No shared lines added. No numbers added to Rust (the 6 / 14 / 12 / 170 pixel and colour values are drawing layout only; no data numbers).
- Known: the notices are only drawn on the big map page, not on the mini-map.
- Known: `rustfmt --check` reports a diff in `hub.rs` at the top of the file (`use super::dog_command;`). That is an existing line and was not reformatted, to keep the diff small.

## Gate report
- date: 2026-12-05
- base: main
- files changed (5): game_camp/src/map/job_pins.rs, game/tests/all/job_pin_tests.rs, rotland/src/app/frame_ui/hub.rs, rotland_ui/src/map_ui/draw.rs, rotland_ui/src/map_ui/view.rs
- tests passed: 2733
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
