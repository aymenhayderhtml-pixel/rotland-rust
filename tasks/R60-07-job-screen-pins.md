# R60-07: camp screen, one tracker, job pins on the map (wiring, wave 3)

Wave 3 (after wave 2, R60-06, is merged). Runs in parallel with R60-08 (hub); the file lists do not overlap. Read first: `tasks/R60-common.md`, `rotland/src/app/frame_ui/camp.rs:20-60` (the view literal and the tracker call), `rotland/src/app/frame_guild.rs:100-140`, `rotland/src/app/frame_ui/job_view.rs` (06's), `rotland/src/app/minimap.rs:95-130` and `:215-240`, `game_camp/src/map/minimap.rs:100-150`, `rotland_ui/src/map_ui/draw.rs:140-200`, `rotland_ui/src/map_ui/view.rs` (struct), `game_camp/src/map/job_pins.rs` (04's).

Test: job_screen

Files: rotland/src/app/frame_ui/camp.rs, rotland/src/app/frame_guild.rs, rotland/src/app/frame_ui/job_view.rs, rotland/src/app/minimap.rs, game_camp/src/map/minimap.rs, rotland_ui/src/map_ui/draw.rs, rotland_ui/src/map_ui/view.rs, tasks/R60-07-job-screen-pins.md

## Goal
The camp board gets its real distress data. One tracker for all three sources. Job pins reach the minimap and the map screen. The old bounty tracker call goes.

## Do
1. `frame_ui/camp.rs:27-44`: replace the `distress: Default::default()` stub with `job_view::distress_info(&play_state.camp.distress)`. Remove the call `camp_ui::draw_bounty_tracker(ctx, &view);` (`:46`). Keep the function in `rotland_ui` (unused functions are an error: if the unused check fails, delete `draw_bounty_tracker` and its `pub use` in `camp_ui/mod.rs` and say so). Note in Worker notes: the bounty tracker is no longer shown while a camp screen is open; the new tracker follows the guild tracker rule (hidden under camp screens, hub, menus).
2. `frame_guild.rs` (R60-03 placeholder `&[]`): pass `job_view::distress_names(&pl.camp.distress)` as the third argument; the cap comes from `TrackerConfig` as R60-03 set it up.
3. `job_view.rs` (add, do not change `distress_info`/`distress_names`): `pub fn job_pin_sources(...)` and `pub fn job_pins(play: &PlayState, player_xz: Vec2, places: &[NamedPlace], explore_names: &[String]) -> (Vec<MapMarker>, Vec<String>)` building the `JobPinSources` from: guild active Explore place names, guild active Clear building types (`GuildTaskKind::Clear { poi_id }`), `play.camp.map_state.found` (grep the map state accessor), distress accepted positions as `[x, y, z]` from `play.camp.distress.accepted()`. Explore positions come from `guild_panel.places` (`NamedPlace`); pass them in.
4. `game_camp/src/map/minimap.rs` `collect_minimap_markers`: it has 7 parameters now. Add `extra: &[MapMarker]` and group `radius_metres`, `radius_px`, `rim_radius_px` into `pub struct MinimapScale { pub radius_metres: f32, pub radius_px: f32, pub rim_radius_px: f32 }` so the count stays under 8 (clippy). Append `extra` to the list before the conversion. Update the caller in `rotland/src/app/minimap.rs:225` (`MinimapScale { .. }`, pass the job pins built with `job_view::job_pins`).
   Keep the `Bounty` pins as they are (`collect_markers`).
5. `rotland_ui/src/map_ui/view.rs`: add `pub job_pins: &'a [MapMarker]` and `pub job_notes: &'a [String]` (or the owned equivalent the struct already uses). `rotland/src/app/...` where the map view is built: fill them (grep `MapView {` / the map view literal). `map_ui/draw.rs:165-200`: draw `view.job_pins` after the normal markers with the same match arms (Job = bounty icon from R60-04). Draw `job_notes` as small text lines in the top-left of the map (one line each, muted colour, `theme` constants).
6. Notices from `job_pins` (e.g. "No known house on the map yet") are shown in the map (step 5) only; no HUD toast.

## Tests (`rotland/src/app/frame_ui/job_screen_tests.rs` or a pure fn test in `job_view.rs`'s test module, NEW; prefix `job_screen_`)
- `job_screen_job_pins_follow_accepted_guild_and_distress` (one Explore, one Clear with a known house, one distress: 3 pins; no Kill/Fetch pins).
- `job_screen_clear_without_known_building_is_notice_only`.
- `job_screen_minimap_scale_struct_keeps_markers` (`collect_minimap_markers` with one extra pin returns one more marker than without).
Existing `game/tests/all/map_tests.rs` must still pass (the minimap signature changed: update its calls).

## Do not
- Do not touch `frame_ui/hub.rs` or the hub files (R60-08). Do not touch the save code or `npc_prompts.rs`.
- No new light sources. Pins are cheap (a few markers).

## Worker notes
- Done: camp screen gets the real distress data (`job_view::distress_info(&camp.distress, camp.distress_config.max_accepted)`, `frame_ui/camp.rs`). The bounty tracker call `camp_ui::draw_bounty_tracker` is removed from `frame_ui/camp.rs`. The function stays in `rotland_ui` (a pub fn, so no unused warning; not deleted). The bounty tracker is no longer drawn under camp screens. The one tracker is the guild HUD tracker, hidden under camp screens, hub and menus as before.
- `frame_guild.rs`: the tracker gets `job_view::distress_names(&camp.distress)` as its third argument. `build_places` is now `pub` (used for Explore pins).
- `job_view.rs`: removed both `#[allow(dead_code)]` lines. `distress_info` keeps its real signature `(d, max_accepted)`. New: `job_pins(play, world, player_xz) -> (Vec<MapMarker>, Vec<String>)` and the pure `pins_from_parts(...)`. Tests `job_screen_job_pins_follow_accepted_guild_and_distress`, `job_screen_clear_without_known_building_is_notice_only` (inline test module).
- `rotland/src/app/minimap.rs`: `MinimapShapes` has `job_pins`; `draw_minimap_hud` computes them after the visibility check; the caller uses `game::MinimapScale`. Notices are discarded there (no map screen yet).
- `game_camp/src/map/minimap.rs`: `pub struct MinimapScale { radius_metres, radius_px, rim_radius_px }`; `collect_minimap_markers(map, camps, bounties, player_xz, scale: MinimapScale, extra: &[MapMarker])` (6 params). Job pins are appended before the conversion, so they follow the rim rule (no Job pin is pinned at the rim).

### LEAD-ONLY LINES (not committed; the branch does not compile alone until these are added)
The gate scope check flags exactly these two files, which are outside `Files:`. I reverted them and the lead must add them at merge:
1. `game_camp/src/map/mod.rs`: in `pub use minimap::{ ... }` add `MinimapScale,` after `MinimapMarker,` (line 42).
2. `game/tests/all/minimap_tests.rs`: import `MapMarker` (in the `use game::{...}` list, after `MinimapCorner,`) and `MinimapScale` (after `world_to_minimap_offset,`). The existing call `collect_minimap_markers(&map, [Vec2::new(120.0, 0.0)], &[], Vec2::ZERO, 60.0, 86.0, 78.0)` becomes `..., Vec2::ZERO, MinimapScale { radius_metres: 60.0, radius_px: 86.0, rim_radius_px: 78.0 }, &[])`. Add the new test `job_screen_minimap_scale_struct_keeps_markers` at the end of the file (exact text is in the worker's scratch diff: `/tmp/claude-1000/-home-aymen--t3-worktrees-rotland-rust-t3-dbd9b7b5-28051660a14c8b4b/4c351616-b0e4-44f8-a4c5-b5229ac947f4/scratchpad/shared-lines.diff`).
With both lines in, quick and full gate run: clippy PASS, test PASS (2728 passed, filter job_screen 3 passed), unused PASS, numbers PASS, scope FAIL only for those two files.

### Not done (known problems)
- Map screen pins and notices (step 5) are NOT done. The only `MapView {` literal is in `rotland/src/app/frame_ui/hub.rs:96`, which is R60-08's file. Adding `job_pins` / `job_notes` fields to `MapView` breaks that literal. Lead, after R60-08: add the two fields to `rotland_ui/src/map_ui/view.rs`, fill them in hub.rs from `job_view::job_pins`, and draw them in `map_ui/draw.rs` (the `Job` arm already exists there).
- The "No known gas_station on the map yet" notice uses the raw building id. The text is made in `game_camp/src/map/job_pins.rs` (R60-04's file), so I did not change it. The notices are not shown anywhere yet.
- `job_pins` runs each frame while the mini-map is visible. The Explore place lookup (`build_places`) runs only when an Explore job is accepted.
- No numbers added to Rust code.

## Gate report
(the gate writes this)
