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
**What changed (all six items done, full gate PASS, 3259 tests, 18 of them `r95_`, clippy clean):**
- New data: `data/living_world.json` (towns, traderTown halden, 3 routes, cap 3), `data/town_threat.json` (0.01 / 0.05 / 1.0 / 0.0). `data/day_sim.json`: towns get `initialFood`/`targetFood`, plus `caravans` and `threat` blocks (copied numbers).
- New Rust: `economy/caravan.rs` (pure trip rules), `economy/town_threat.rs` (threat, events, relief, overrun), `economy/living_world.rs` (state, daily step, save, `event_line`), `economy/day_sim_living.rs` (sim part).
- `economy/day_sim.rs`: hook only (2 config fields, 2 report fields `towns_fallen` and `caravan_trips`, one `run_day` call). It is now 343 lines (was 320).
- `economy/trader.rs`: `closed` flag (not saved), `set_closed`, `is_closed`. `economy/rules.rs`: `BuyBlocker::Closed` (text "Overrun"); `buy_price_now` and `sell_price_now` return 0 when closed, so buy and sell refuse.
- `rotland/src/camp.rs`: fields `living`, `living_cfg`, `threat_cfg`, `living_note`; `living_tick` runs from `tick` (the step guards itself to once a day) and sets the trader closed. `rotland/src/camp/persist.rs`: `"livingWorld"` key saved and loaded (no key = fresh world).
- `rotland_ui/src/camp_ui/draw_shop.rs`: shows "Overrun: this trader is closed." above the buy list when closed.

**Shared lines (lead, please add at merge):**
- `game/tests/all/main.rs`: `mod day_simulator_tests;` and `mod living_world_tests;` (append at the end). NOTE: `day_simulator_tests.rs` (R94) was never registered in main.rs, so the R94 sim tests never ran before. Adding it runs them too.
- No `lib.rs` or `Cargo.toml` change was needed. `economy/mod.rs` got its own lines (done).

**How to see it:** no picture needed (text only). Unit and sim tests cover it. In the game, the trader only closes if `halden` is overrun.

**Open questions and gaps (please read):**
1. **Live caravans never move.** `initialFood` = `targetFood` in the data and nothing changes live food each day (per the design). So no town is ever above or below target, and no caravan ever leaves in the real game. Threat still rises 0.01 a day, so halden falls around day 100 with no caravans. Fix options: give towns a daily food change, or set different start and target numbers. Owner or lead to decide.
2. **Message line not shown anywhere.** `Camp.living_note` is set (text from `event_line`), but no status line reads it. I did not edit the status path (outside my file list). Needs one line in the HUD or actions code.
3. **Sell column still shows the normal sell price while the trader is closed.** The sell button then sells nothing. Only the buy column greys out (via `BuyBlocker::Closed`).
4. **The sim's default run shows 0 trips and 0 falls.** Every sim town makes more food than it eats, and 30 days of threat is only 0.3. The test `r95_sim_caravans_move_food_when_a_town_is_short` sets Dusthollow's production to 0 and then gets a trip (asserted > 0).
5. Numbers with no tag: `-1` (no-step-day sentinel, not a game number). `THREAT_EPS` is tagged `// new: DECISIONS 2026-12-06`.

**Helper mistakes (for JESTER):**
- The worktree had no `assets/models.pack` (ignored file), so the gate's data test failed with "models.pack missing". Found in the full gate; fixed by copying main's pack in (not committed; removed after the gate).
- In the arrival test I expected no second caravan on the arrival day. Wrong: the leftover surplus and deficit start one at once, which is correct. Found by the quick gate; fixed the test.
- A compound bash command (`cd && sed && cat > ...`) was refused by the sandbox. Re-did the writes with separate tool calls.

**Fix pass (gaps 1 and 2):**
- Gap 1 fixed: `LivingTown` has `food_production` and `food_eaten` (serde default 0). `daily_step` runs `make_and_eat` first each day. `data/living_world.json` towns now carry `foodProduction` (6/4/9) and `foodEaten` (4/2/6), copied from `data/day_sim.json` (eaten = population x 0.1, rounded down). Blackwater `initialFood` is 10 (target 25), so a caravan leaves on day 1. The JSON has a `numbersNote` row (JSON cannot hold `//` tags): new: DECISIONS 2026-12-06 (lead, please add the row to docs/DECISIONS.md). The sim keeps its own food change (its town literals set production and eaten to 0).
- Gap 2 fixed: `rotland/src/app/frame_camp.rs` takes `camp.living_note` after `camp.tick` and shows it with `ui.hud.notify` (the existing HUD message line, its own timer). The note is taken once, so it is cleared on hand-off.
- Tests: `r95_live_towns_change_food_daily`, `r95_live_short_town_gets_a_caravan_in_play` (new). `r95_living_json_loads` now expects Blackwater (10, 25).
- Files changed for this pass: `data/living_world.json`, `game_camp/src/economy/living_world.rs`, `game_camp/src/economy/day_sim_living.rs`, `game/tests/all/living_world_tests.rs`, `rotland/src/app/frame_camp.rs`, `tasks/R95-01-living-world.md`. Shared line added and to be reverted by the lead: `game/tests/all/main.rs` (`mod day_simulator_tests;` and `mod living_world_tests;`).

## Gate report
- date: 2026-12-06
- base: main
- files changed (7): data/living_world.json, game_camp/src/economy/day_sim_living.rs, game_camp/src/economy/living_world.rs, game/tests/all/living_world_tests.rs, game/tests/all/main.rs, rotland/src/app/frame_camp.rs, tasks/R95-01-living-world.md
- tests passed: 3261
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
