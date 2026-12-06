# R95-01: Living world (caravans, town threat, overrun, save, wiring, simulator)

Wave 1 (the only helper this round). Plan: `docs/PLAN_2.0.md` R95 row. Shared facts, numbers and file list: `tasks/R95-common.md` and `tasks/R95-round.md`. Rules: `AGENTS.md`, `tasks/LEAD.md`.
Test: r95_

## Start check (do this first)
1. `git log --oneline -1` must show `5ebee07b` or later. If not: `git merge --ff-only origin/main` on your own branch.
2. Work in your own git worktree (`git worktree add`), run `tools/seed_target.sh` once. Never touch `main`. Never `git add -A`. Never push.

## Goal
Six items, in this order:
1. **Caravans (pure logic).** `game_camp/src/economy/caravan.rs` (new). Routes from `data/living_world.json` `caravans`. Each day, for each route not in flight: if the `from` town is above its target and the `to` town is below its target (and neither is overrun), move `min(maxUnitsPerTrip, surplus, deficit)` food units. The trip is in flight for `travelDays` days, then arrives (adds food to `to`). Pure functions, unit tests.
2. **Town threat (pure logic).** `game_camp/src/economy/town_threat.rs` (new). Numbers from `data/town_threat.json`: +0.01 per day for each non-overrun town; caravan arrival at a town lowers its threat by 0.05 (floor 0.0); threat >= 1.0 means overrun. Overrun never clears. Returns events: `CaravanArrived { town, units }` and `TownFell { town }`.
3. **Living state + save.** `game_camp/src/economy/living_world.rs` (new). Holds per-town food, threat, overrun flags, in-flight trips, `last_step_day`. `to_save` / `from_save_value` under key `"livingWorld"`. No key = defaults (food = initialFood, threat 0.0, overrun false, no trips, `last_step_day` = -1).
4. **Wiring.** `rotland/src/camp.rs`: in `tick`, once per day (`last_step_day` guard), run the daily step (caravans then threat). Set `trader.set_closed(living.is_overrun(traderTown))` every frame. Store the event text in `Camp.living_note: Option<String>` (text: "Caravan brought N food to <Town>" / "<Town> has been overrun"). `rotland/src/camp/persist.rs`: save and load the `"livingWorld"` key. `rotland_ui/src/camp_ui/draw_shop.rs`: when `trader_stock` is closed, show "Overrun" in the shop header and grey out buy and sell (use `buy_blocker`-style text, no new layout). Closed trader refuses `game::buy` and `game::sell` (check in `trader.rs` or `rules.rs` wrapper, one check).
5. **Simulator.** Extend the 30-day day simulator with caravans and threat. Put the caravan and threat part in `game_camp/src/economy/day_sim_living.rs` (new), because `day_sim.rs` is already 320 lines. Add to `DaySimReport`: `towns_fallen: u32` and `caravan_trips: u32`. Keep the money, stock, price and starvation checks exactly as they are. The starvation town (`starvingTown`) must still starve. Add a `caravans` route list and a threat block to `data/day_sim.json` (same numbers as living_world.json).
6. **Tests.** Each item has at least one `r95_` test. New file `game/tests/all/living_world_tests.rs`. Extend `game/tests/all/day_simulator_tests.rs` with one `r95_` test.

## Test list (names must start with `r95_`)
- `r95_caravan_moves_max_three_units` : surplus 10, deficit 10 -> 3 units move.
- `r95_caravan_moves_only_surplus` : surplus 2 -> 2 units; deficit 1 -> 1 unit.
- `r95_caravan_skips_overrun_town` : overrun source or destination -> no trip.
- `r95_caravan_arrives_after_travel_days` : travelDays 2 -> food arrives on day +2, not before.
- `r95_threat_rises_point_zero_one_a_day`.
- `r95_caravan_arrival_lowers_threat_by_point_zero_five` and floors at 0.0.
- `r95_threat_reaching_one_overruns_town_once` : event TownFell fires once.
- `r95_overrun_never_clears` : arrivals and days do not bring threat or flag back.
- `r95_trader_closed_refuses_buy_and_sell` (use `TraderStock` closed flag and `game::buy`/`game::sell` return 0).
- `r95_living_world_save_round_trip` : to_save -> from_save_value keeps food, threat, overrun, trips.
- `r95_old_save_without_living_world_loads_defaults` : empty value and a save with only `trader` keys -> threat 0.0, overrun false, food = initialFood.
- `r95_living_world_json_loads` and `r95_town_threat_json_loads` : from_repo works; values equal the numbers in common file.
- `r95_daily_step_runs_once_per_day` : calling the step 5 times on the same day runs it once.
- `r95_day_sim_reports_towns_fallen` : the 30-day run returns `towns_fallen` (a number) and passes money, stock, price, starvation checks.

## Numbers
All in `data/living_world.json` and `data/town_threat.json` (new files, see common table). Rust code reads them with `from_repo()`-style loaders, no literals except 0 and 1 and array indexes. Any other number in Rust: `// new: DECISIONS 2026-12-06 (why)`.

## Files
- NEW `data/living_world.json`, `data/town_threat.json`
- EDIT `data/day_sim.json`
- NEW `game_camp/src/economy/caravan.rs`, `town_threat.rs`, `living_world.rs`, `day_sim_living.rs`, `game/tests/all/living_world_tests.rs`
- EDIT `game_camp/src/economy/day_sim.rs` (minimal hook), `trader.rs` (closed flag), `mod.rs` (mod and pub use lines), `game/tests/all/day_simulator_tests.rs`
- EDIT `rotland/src/camp.rs`, `rotland/src/camp/persist.rs`, `rotland_ui/src/camp_ui/draw_shop.rs`
- Shared, revert after gate: `game/tests/all/main.rs` (add `mod living_world_tests;`)
- Read only: `game_camp/src/economy/config.rs`, `rules.rs`, `supply_demand.rs`

## Rules
- Files under ~300 lines. One topic per module. Pure logic has no engine or UI imports.
- No sounds. No new screens. Text only.
- Do not change `CampView` (`rotland_ui/src/camp_ui/view.rs`) or `rotland/src/app/frame_ui/camp.rs`.
- If you need a file outside this list, do not edit it: write the reason under Worker notes and skip that bit.
- Pictures: none required. Skip any scene work.
- Commit only your files (`git add <files>`), once, on your branch, after the full gate says `GATE: PASS`. Never push.

## Step order
1. Data files and loaders (`living_world.json`, `town_threat.json`, `living_world.rs` config part) + tests `r95_*_json_loads`.
2. `caravan.rs` + tests 1-4.
3. `town_threat.rs` + tests 5-8.
4. `living_world.rs` state, daily step, save + tests 9-12, 14.
5. `trader.rs` closed flag + test 9 (`r95_trader_closed_refuses_buy_and_sell`).
6. `rotland/src/camp.rs`, `persist.rs`, `draw_shop.rs` wiring (no new tests; compile and clippy only).
7. `day_sim_living.rs` + `day_sim.rs` hook + test 15.
8. Full gate until `GATE: PASS`. Commit.

## Worker notes
(helper fills this in: what changed, the shared line for main.rs, anything skipped, the message-line route used, open questions. Also list your mistakes here, one line each: what went wrong, how found, fix.)
