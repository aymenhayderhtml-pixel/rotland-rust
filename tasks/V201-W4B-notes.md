# V2.0.1 wave 4-B notes

Entries: B042 (`update_sim`), B044 (`update_camp_nights`), B045 (`update_world`) from `docs/BUGS_2.0.1.md`.
All three were still long at the start of this round; none was skipped.

## New / changed files and line counts

| File | Lines |
|---|---|
| `rotland/src/app/frame_sim.rs` (hub) | 147 |
| `rotland/src/app/frame_sim/input.rs` | 242 |
| `rotland/src/app/frame_sim/actors.rs` | 300 |
| `rotland/src/app/frame_camp_nights.rs` (hub) | 120 |
| `rotland/src/app/frame_camp_nights/phases.rs` | 176 |
| `rotland/src/app/frame_camp_nights/assault.rs` | 250 |
| `rotland/src/zombies/step.rs` (hub) | 77 |
| `rotland/src/zombies/step/frame.rs` | 150 |
| `rotland/src/zombies/step/body.rs` | 355 |

## B042 - `update_sim` (346 lines)

- Hub keeps `update_blood_marks` and a short `update_sim` that runs the pre-loop
  setup and the post-loop tail.
- `input.rs`: `collect_noises`, `prime_horse_noises`, `player_safe_zone`,
  `step_zombie_core` (mega herd, zombie world step, horses, toxic effects) and
  `apply_bites`. The core is further cut into `apply_toxic`.
- `actors.rs`: `step_poi_voices_guards`, `step_wildlife_and_spawn`, `step_cars`,
  `step_siege_buildings_nav`, `step_dogs`, `step_team_and_doors`,
  `step_guild_and_metro`.
- `bites`, `noises_scratch` and the zombie status rows are passed between the
  phases exactly where they were taken and restored before.

## B044 - `update_camp_nights` (328 lines)

- Hub keeps `should_reissue`, `to_camp_side`, the existing test and a short
  orchestrator.
- `phases.rs`: `NightSetup`, `force_test_night`, `update_defences`, `tick_night`.
- `assault.rs`: `handle_events`, `step_piles`, `send_orders`.
- `phases.rs` was first 418 lines, so it was split again into `phases.rs` +
  `assault.rs` to stay under the 400-line cap.

## B045 - `update_world` (302 lines)

- Hub keeps `update`, a short `update_world`, `ms_since` and `flat`.
- `frame.rs`: `LoopCtx`, `LoopAcc`, `begin_frame`, `update_flow`,
  `update_hordes_and_grid`, `finish_frame`.
- `body.rs`: `run_zombie_loop` and the per-zombie phases `schedule`,
  `run_brain`, `run_specials`, `move_step`, `anim_step`.
- The loop keeps the same order over the same zombies; only the way one
  zombie's body is reached (index instead of iterator) changed.

## Skipped entries

None.

## Test count

3282 passed, unchanged (same count before and after the move).

## Gate

`GATE: PASS`
