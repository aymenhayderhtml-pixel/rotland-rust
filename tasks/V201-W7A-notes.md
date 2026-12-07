# V201-W7A notes: split motor ride tests, worldmap example, car body

Pure move: no behaviour change, no renamed public item, no new number, no test
added, renamed or deleted. Each original file stays the hub at the same path.

## Hubs (same path)

| File | Lines |
|---|---|
| `rotland/src/boat_world/motor_ride_tests.rs` | 65 |
| `game_player/src/vehicles/body.rs` | 109 |
| `world/examples/worldmap.rs` | 194 |

## New child files

| File | Lines |
|---|---|
| `rotland/src/boat_world/motor_ride_tests/enter.rs` | 20 |
| `rotland/src/boat_world/motor_ride_tests/motion.rs` | 127 |
| `rotland/src/boat_world/motor_ride_tests/damage.rs` | 149 |
| `rotland/src/boat_world/motor_ride_tests/riding.rs` | 162 |
| `rotland/src/boat_world/motor_ride_tests/save.rs` | 42 |
| `game_player/src/vehicles/body/substep.rs` | 265 |
| `game_player/src/vehicles/body/obstacles.rs` | 69 |
| `game_player/src/vehicles/body/tests.rs` | 32 |
| `world/examples/worldmap/args.rs` | 59 |
| `world/examples/worldmap/draw.rs` | 170 |
| `world/examples/worldmap/pixels.rs` | 19 |
| `world/examples/worldmap/png.rs` | 98 |

## Notes

- `motor_ride_tests.rs` keeps the shared helpers (`gen_world`, `repaired`,
  `world_with`, `motor_idx`, `no_ground`, `rider_input`, `DT`); children say
  `use super::*;`. The only textual edits in a moved test are the module paths
  `super::motor_rider` -> `super::super::motor_rider` (the old `super` was
  `boat_world`, and a child's `super` is now the hub). Test bodies are otherwise
  identical.
- `body.rs`: `substep` is moved whole into `body/substep.rs` (265 lines, still
  under 300), and `pushout_obstacles` into `body/obstacles.rs`. It was not cut
  into phase functions because the resulting file already fits the size rule, and
  moving it whole is the safest way to keep the car physics bit-identical. No
  line of maths changed.
- `worldmap.rs` uses `#[path = "worldmap/<name>.rs"]` because an example crate
  root resolves `mod` next to itself, not inside a folder named after it.

## Files left unchanged

None.

## Test count

- motor ride tests: 22 before -> 22 after.
- car body tests: 1 before -> 1 after.
- Whole repo `#[test]` attributes: 3310 before -> 3310 after.
- Full gate after: 3288 passed (same suite; nothing added or removed).

## Gate

GATE: PASS
