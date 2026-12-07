# V2.0.1 wave 4-A notes (B035, B037, B043)

Pure move: no behaviour change, no new numbers, no renamed public items.

## B035 `rotland/src/app/frame_input.rs` (506 -> 24-line hub)

Hub keeps `InputOutcome` and `build_mode`, and re-exports `apply_hand` and `process_input`.
The children live in `rotland/src/app/frame_input/`:

| File | Lines | Holds |
|---|---|---|
| `frame_input.rs` | 24 | hub: `InputOutcome`, `build_mode`, re-exports |
| `frame_input/keys.rs` | 312 | `binding_pressed`, `process_input`, and its key/menu/look phases + the two dog-key tests |
| `frame_input/build.rs` | 121 | build-mode input (`select_slot`, `place_and_remove`) |
| `frame_input/equipment.rs` | 192 | `apply_hand` and one helper per hand change |
| `frame_input/hotbar.rs` | 44 | hotbar hand change + attack flag (`finish`) |

`process_input` was cut into phases called in the original order:
`prepare_input` -> `handle_hotkeys` -> `handle_escape_and_menus` -> `build_actions`
-> dead check -> `handle_dog_keys` -> `handle_build_mode` -> `hotbar::finish`.
`apply_hand` keeps its match dispatcher and each arm body moved unchanged into its
own helper (`toggle_night_vision`, `use_adrenaline`, `start_surgery`,
`repair_car_parts`, `tool_in_hand`, `place_campfire`, `apply_health`).

## B037 `rotland/src/app/state.rs` (503 -> 30-line hub)

Hub keeps `R0` (and its `player_pose`) and re-exports every type.

| File | Lines | Holds |
|---|---|---|
| `state.rs` | 30 | hub: `R0`, glob re-exports |
| `state/player.rs` | 173 | `PlayerPose`, `KeyMap`, `weapon_model_name`, `ActorsState` |
| `state/world.rs` | 93 | `RenderState`, `WorldState` |
| `state/camp.rs` | 195 | `PlaySide`, `SessionState`, `AudioState` |
| `state/ui.rs` | 35 | `UiState` |

Bodies and defaults were copied verbatim; only the module imports changed.

## B043 `get_stats` (338 lines) in `rotland/src/app/stats.rs` (380 -> 36-line hub)

Hub keeps `display`, `cursor_grab`, `should_quit` and re-exports `get_stats`.

| File | Lines | Holds |
|---|---|---|
| `stats.rs` | 36 | hub: display/cursor/quit, re-export |
| `stats/collect.rs` | 190 | `get_stats` + `base_stats`, `audio_stats`, `stream_stats`, `actor_stats` |
| `stats/play.rs` | 97 | `play_state_stats`, `play_camp_stats` |
| `stats/world.rs` | 160 | `world_extra_stats`, `breach_stats`, `siege_stats` |

`get_stats` now creates the map and extends it with each group in the original order.
Each group function returns its own `GameStats` map; the inserts, conditionals and
`println!` lines are unchanged. The play block was split at the `profile` insert;
the siege block (with its print) is its own function.

## Skipped

None.

## Result

- Test count: 3282 (unchanged from the baseline run)
- `GATE: PASS` (clippy PASS, test PASS 3282, numbers PASS, unused PASS; scope SKIP, no task file)
