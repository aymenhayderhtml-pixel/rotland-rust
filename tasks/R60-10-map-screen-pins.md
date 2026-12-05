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

## Gate report
(the gate writes this)
