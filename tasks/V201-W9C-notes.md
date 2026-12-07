# V201-W9C notes — split long functions in test_flags / metro_flags / world

Pure move: logic, order of operations, floating-point maths and numbers are unchanged.
No tests added or removed.

## Functions split (file:function, old lines -> new longest)

| file:function | old | new |
|---|---|---|
| `rotland/src/app/test_flags/from_scene.rs:check_scene_setup` | 202 | 59 (`check_travel_and_spots`) |
| `rotland/src/app/test_flags/siege_horde.rs:apply_siege_horde` | 193 | 70 (`spawn_sector_wave`) |
| `rotland/src/app/metro_flags/pose.rs:metro_pose` | 182 | 65 (`metro_pose`, now a dispatcher) |
| `world/examples/worldmap.rs:main` | 166 | 49 (`main`) |
| `rotland/src/app/test_flags/tick.rs:tick_timers` | 156 | 40 (`report_horse_runs`) |
| `rotland/src/app/test_flags/apply/startup.rs:apply_startup` | 143 | 55 (`apply_place_flags`) |

## How each was split

- `from_scene.rs`: the 202-line check moved to the child file `from_scene/checks.rs`
  (folder named after the hub `from_scene.rs`) into six private check helpers
  (fire/camera, travel/spots, feel/gear, camp/UI, placement, siege/breach).
  The hub re-exports `check_scene_setup` so its path is unchanged.
- `siege_horde.rs`: `seed_defence` (wall numbers + defence seeding), `spawn_flank_and_pile`,
  `spawn_sector_wave`, plus `flank_kind` / `flank_placement`. A small `Wave` struct carries
  the shared site/wall values.
- `metro_flags/pose.rs`: `metro_pose` is now a match that dispatches each arm to a private
  helper (`edge_spot`, `core_spot`, `fallen_spot`, ...). Delegated spots stay as they were.
- `world/examples/worldmap.rs`: `main` now calls `sample_map`, `shade_map`, `draw_edges`,
  `draw_camp`, `write_output`, `print_summary`; `MapData` carries the samples between passes.
- `tick.rs`: `tick_timers` calls `tick_down_at`, `report_horse_runs`, `step_camp_night`,
  `tick_downed_recruit`, `tick_pen_run`, `report_camp_night`.
- `apply/startup.rs`: `apply_startup` calls `apply_travel_flags`, `apply_place_flags`,
  `apply_camp_ui_flags`, `apply_herd_nav_flags`, in the original order.

## Left unchanged and why

- Delegation arms in `metro_pose` (Herd, Crows, Army, r42-r47 groups) were already one-line
  calls to existing helpers, so they were not split further.
- `worldmap.rs`'s two per-pixel loops keep their exact indexing and `f32` maths; only their
  surrounding statements moved into helpers.
