# R94: Changing prices + day simulator (S13)

Plan: `docs/PLAN_2.0.md` (R94 row). Idea: S13 in `docs/LOCKED_AFTER_R61.md` line 132 (bazaarBot, MIT, Lars A. Doucet; Rust rewrite, no copied code).
Shared facts: `tasks/R94-common.md`. Rules: `AGENTS.md`, `tasks/LEAD.md`.
Gate line in every task file: `Test: r94_`.

## Goal
Each trader's buy and sell prices move with its stock: low stock raises the price, overstock lowers it, the daily refill is unchanged. Plus a 30-day seeded simulator test that checks money, stock, prices, starvation and crashes. Owner sees the price change in the existing trade menus only.

## Wave order
| Wave | Task | Why this order |
|---|---|---|
| 1 | R94-01 supply-demand logic (pure functions, `SupplyDemand` struct) | Everything else uses its API |
| 2 | R94-02 economy.json section + trader state + old-save test | Needs the struct from 01 |
| 2 | R94-03 30-day day simulator | Needs 01's functions; its own file set is disjoint from 02 |
| 3 | R94-04 wiring into buy/sell and the trade menu text | Edits trader.rs after 02 |

Waves 2 items can run at the same time (disjoint files). Only `game/tests/all/main.rs` and `game_camp/src/economy/mod.rs` are shared; see the rule in common.

## File ownership
| File | Owner |
|---|---|
| `game_camp/src/economy/supply_demand.rs` (new) | 01 |
| `game/tests/all/supply_demand_tests.rs` (new) | 01 |
| `data/economy.json` | 02 |
| `game_camp/src/economy/config.rs` | 02 |
| `game_camp/src/economy/trader.rs` | 02 (wave 3 adds methods, see 04) |
| `game/tests/all/supply_economy_tests.rs` (new) | 02 |
| `data/day_sim.json` (new) | 03 |
| `game_camp/src/economy/day_sim.rs` (new) | 03 |
| `game/tests/all/day_simulator_tests.rs` (new) | 03 |
| `game_camp/src/economy/rules.rs` | 04 |
| `game_camp/src/economy/trader_prices.rs` (new, only if trader.rs gets too long) | 04 |
| `rotland/src/camp.rs` (one line in tick) | 04 |
| `rotland_ui/src/camp_ui/draw_shop.rs` (two price calls) | 04 |
| `game/tests/all/supply_wiring_tests.rs` (new) | 04 |
| `game_camp/src/economy/mod.rs` | 01 (2 lines), 03 (1 line), 04 (1-2 lines) |
| `game/tests/all/main.rs` | lead only (mod lines at merge) |

## Numbers (Claude defaults, all new: `// new: DECISIONS 2026-12-06` or `// data:` tags)
These go in `data/economy.json` `supplyDemand` (R94-02) and `data/day_sim.json` (R94-03). The lead writes one DECISIONS row for each group.
| Key | Value | Meaning |
|---|---|---|
| supplyDemand.enabled | true | switch for the whole model |
| supplyDemand.minMult | 0.5 | cheapest price is half the base |
| supplyDemand.maxMult | 2.0 | dearest price is double |
| supplyDemand.sensitivity | 1.0 | empty shelf = x2.0, full = x1.0 |
| supplyDemand.sellCapFactor | 1.5 | a sale can refill the shelf up to 1.5 x base |
| day_sim.days | 30 | simulated days |
| day_sim.seed | 94 | fixed seed |
| day_sim.playerActionsPerDay | 6 | random trades a day |
| day_sim.maxUnitsPerAction | 3 | units per trade |
| day_sim.startTillDollars | 300 | money each town holds for buying from the player |
| day_sim.consumePerPerson | 0.1 | food units a person eats a day |
| day_sim.towns | Dusthollow 40/6, Blackwater 25/4, Halden 60/9 | population / food a day |
| day_sim.starvingTown | Ghosttown 30/0 | starvation test only |

## Pictures
- None required by the round (no new screens). One optional picture: a trade menu (the camp shop) from an existing scene, only if an existing scene opens that menu. Not verified: no scene file with a shop key was found (open question 4).

## Checks (lead runs at the end)
1. Each helper: `tools/gate.sh --task tasks/R94-0N-*.md --quick` while fixing, full gate before commit.
2. Lead merge: `tools/merge_wave.sh check`, then the full `tools/gate.sh`.
3. `cargo build --profile play` (owner build), under `flock /tmp/rotland-heavy.lock`.
4. Simulator test runs in seconds (asserted inside the test).
5. No engine change, so no FPS rule for this round.
6. Save check: the old-save test in R94-02 and the wallet/bank tests must pass unchanged.
7. Log helper mistakes in `docs/JESTER.md` (lead).

## Not in this round
Caravans and towns overrun over time (R95). Gunsmith shop and rooftop trader price model beyond the default (see open questions). No sounds. No new screens.

## Open questions for the lead
1. **Per-town or per-camp?** Today there is one trader (`rotland/src/camp.rs:33`) and towns hold no trade state. R94 wires the model to that one trader. The simulator models three towns as three markets. Decide if per-town trade should wait for R95.
2. **Sales add stock (feel).** Today sold items do not join trader stock (`rules.rs` doc comment). Round default: a sale adds stock up to 1.5 x base, so selling into an empty shelf lowers the next sell price. Owner may want to be asked: does selling to the trader lower prices? (This is a how-it-feels question.)
3. **Rooftop trader.** It uses `TraderStock` too (`rotland/src/safe_house_play.rs` line 60) and gets the default supply config. Gunsmith (`game_camp/src/gunsmith/`) has its own prices and is not changed. Confirm both are fine.
4. **Trade-menu picture.** No scene with a shop key was found in `data/scenes/` (camp.json, camp_max.json, night_camp.json, rain_camp.json, camp_breach.json only). Helpers should not invent one; if none, skip the picture.
5. **Daily refill.** Round keeps the full daily refill (no slow drift). If the owner wants slow drift instead, that is a follow-up.
6. **Harness check.** Confirm the new `supplyDemand` key passes `data_integrity.rs` and `data_link_tests.rs` (helper 02 checks).

## Worker notes
(lead only)
