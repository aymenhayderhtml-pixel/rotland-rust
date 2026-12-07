# V2.0.1 wave 8-A notes

Code quality only: no gameplay or behaviour changes, all numbers unchanged.

## Job 1 - duplicate test helper

`flat_world()` and `load_weapons()` were defined twice:
- `rotland/src/combat.rs` (`combat::test_helpers`)
- `rotland/src/shooting/tests_helpers.rs`

Kept the `combat::test_helpers` copy: `rotland/src/app/frame_actors_combat.rs` uses it and that
file is on the do-not-touch list. Deleted both functions from `shooting/tests_helpers.rs` (it
keeps its own `MockWorld` / `MockZombie`) and pointed the shooting callers at the combat helpers:
`shooting/tests.rs`, `shooting/update.rs`, `shooting/tests_auto.rs`, `shooting/tests_gun.rs`.
`shooting/tests_helpers.rs` is now only about the shooting mocks.

Left untouched as instructed: `game_player/src/vehicles/camera.rs`, `game/tests/all/test_util.rs`.

## Job 2 - long functions

The six longest non-test functions over 80 lines (checked across `game_camp`, `game_zombie`,
`rotland_ui`, `humanoid`) were all in `rotland_ui`. Each was split into private helpers in the
same file, or a child file when the hub would grow past ~300 lines. Pure move: same calls, same
order, same numbers.

- `rotland_ui/src/map_ui/draw.rs:draw_map` 222 -> 51 lines; helpers in the new child
  `map_ui/draw/helpers.rs` (longest there 52).
- `rotland_ui/src/hud/draw.rs:draw_hud` 219 -> 49 lines.
- `rotland_ui/src/camp_ui/guild/recruits_ui.rs:draw_recruits_column` 218 -> 57 lines.
- `rotland_ui/src/hud/vehicle.rs:draw_vehicle_hud` 206 -> 27 lines; dashboard helpers in the new
  child `hud/vehicle/helpers.rs` (longest there 63).
- `rotland_ui/src/hub_ui/draw_profile.rs:draw_profile` 203 -> 53 lines.
- `rotland_ui/src/camp_ui/draw_crafting.rs:draw_crafting` 198 -> 59 lines.

Nothing else was changed. The files on the do-not-touch list were not edited.
