# R95: Living world (S14)

Plan: `docs/PLAN_2.0.md` (R95 row). Shared facts and numbers: `tasks/R95-common.md`. Rules: `AGENTS.md`, `tasks/LEAD.md`.
Gate line in the task file: `Test: r95_`.

## Goal
Towns trade food with each other by caravan, and their threat grows each day. A town whose threat reaches 1.0 is overrun: its trader closes for good, and caravans skip it. The world remembers (saved). The 30-day simulator covers caravans and threat and reports how many towns fall.

## Wave table
| Wave | Task | Why |
|---|---|---|
| 1 | R95-01 living world (all six items: caravan, threat, save, wiring, simulator, tests) | One helper for the whole round (owner rule: one helper per round, builds are slow) |

## File ownership (helper 01 owns all of these)
| File | Owner |
|---|---|
| `data/living_world.json` (new) | 01 |
| `data/town_threat.json` (new) | 01 |
| `data/day_sim.json` (add caravan routes and a threat block) | 01 |
| `game_camp/src/economy/caravan.rs` (new) | 01 |
| `game_camp/src/economy/town_threat.rs` (new) | 01 |
| `game_camp/src/economy/living_world.rs` (new: state, save, daily step) | 01 |
| `game_camp/src/economy/day_sim_living.rs` (new: caravan and threat part of the simulator; keeps `day_sim.rs` under 300 lines) | 01 |
| `game_camp/src/economy/day_sim.rs` (minimal hook only; it is already 320 lines) | 01 |
| `game_camp/src/economy/trader.rs` (`closed` flag, `set_closed`, `is_closed`) | 01 |
| `game_camp/src/economy/mod.rs` (`mod` and `pub use` lines) | 01 |
| `rotland/src/camp.rs` (daily step call, closed flag, living note: a few lines) | 01 |
| `rotland/src/camp/persist.rs` (`"livingWorld"` key, save and load) | 01 |
| `rotland_ui/src/camp_ui/draw_shop.rs` (text "Overrun" when closed) | 01 |
| `game/tests/all/living_world_tests.rs` (new) | 01 |
| `game/tests/all/day_simulator_tests.rs` (extend, from R94) | 01 |
| `game/tests/all/main.rs` | lead only (mod line at merge) |

## Numbers
See `tasks/R95-common.md` table. All are new (`// new: DECISIONS 2026-12-06`). The lead writes these DECISIONS rows:
1. Caravans: maxUnitsPerTrip 3, travelDays 1-2 per route, food per town (initial = target).
2. Threat: rise 0.01/day, caravan relief 0.05, overrun at 1.0, start 0.0, overrun is permanent.
3. Trader closes when its town is overrun (trader town is "halden" until the owner says otherwise).

## Pictures
- None required. No new screen. An optional trade-menu picture (overrun text) only if an existing scene opens the shop; none was found in `data/scenes/` in R94 (open question 4 of R94). Do not invent a scene. Honest default: skip the picture; test the text with a unit test instead.

## Checks (lead runs at the end)
1. Helper: `tools/gate.sh --task tasks/R95-01-living-world.md --quick` while fixing, full gate before commit.
2. Lead merge: `tools/merge_wave.sh check`, full `tools/gate.sh`.
3. `cargo build --profile play` (owner build), under `flock /tmp/rotland-heavy.lock`.
4. The simulator test runs in seconds (asserted inside the test). It must report the number of fallen towns.
5. Save check: an old save with no `livingWorld` key loads with threat 0.0 and overrun false (test in 01).
6. No engine change, so no FPS scene for this round unless the lead decides otherwise.
7. Log helper mistakes in `docs/JESTER.md` (lead).

## Open questions for the owner (defaults written in the task)
1. **Which town is the camp trader in?** Default: `halden`. If it falls, the camp trader closes. (How it feels: a closed trader is a big change.)
2. **Does an overrun town come back?** Default: NO (permanent; the world remembers). Owner may want recovery later.
3. **Do caravans show on the map or only as a message?** Default: message line only (no map icons this round).
4. **Does the player's sale or purchase change food in the towns?** Default: no. Only caravans move food.
5. **Is one message line enough for a fall?** Default: yes, one line per event.

## Worker notes
(lead only)
