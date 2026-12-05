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
(fill in: the removed bounty tracker call and whether `draw_bounty_tracker` was deleted, the minimap signature change, the map view fields, lead-only lines (`pub use` in `camp_ui/mod.rs` if you removed a function; test `mod` lines), open questions)

## Gate report
(the gate writes this)
