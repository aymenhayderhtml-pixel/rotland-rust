# R95: Living world (shared facts)

Plan: `docs/PLAN_2.0.md` (R95 row). Idea S14: `docs/LOCKED_AFTER_R61.md` line 133 (S.T.A.L.K.E.R. A-Life idea, own code).
Rules: `AGENTS.md`, `tasks/LEAD.md`. Gate line in the task file: `Test: r95_`. All R95 tests start with `r95_`.
Every new number: `// new: DECISIONS 2026-12-06 (why)` in Rust, or a row in the JSON file. The lead writes the DECISIONS rows.

## Facts checked in the code (2026-12-06, base commit 5ebee07b)

Economy (crate `game_camp`, re-exported by `game`), folder `game_camp/src/economy/`:
- `mod.rs` (20 lines): module list and `pub use` lines. New modules must be added here.
- `config.rs` (133 lines): `EconomyConfigData` (serde default + camelCase), `from_repo()`, `validate`. Loads `data/economy.json` (has `supplyDemand` from R94).
- `trader.rs` (214 lines): `TraderStock`. Fields `qty`, `order`, `last_restock_day`, `base_stock`, `restock_mult` and `supply` (both `#[serde(skip, default)]`, set by the camp each tick). `to_save` (line ~172) writes `{"qty": {...}, "restockDay": n}`; `from_save` (line ~185) reads them with `unwrap_or`. `from_save_value` (line ~209).
- `rules.rs` (218 lines): `buy`, `sell`, `buy_blocker`, prices. `buy_blocker` is what the shop greys out with.
- `day_sim.rs` (320 lines, ALREADY OVER 300): `DaySimConfig` (days, seed, towns, starvingTown), `DaySimReport` (line ~83: money, negative_stock, bad_price, starved_days, trades...), `run_day_sim` (line ~132). Its helpers are private to the file.
- `supply_demand.rs` (72 lines): R94 price model (`price_multiplier`, `adjusted_price`, `stock_after_sale`).
- `rooftop_stock.rs`, `wallet.rs`, `bank.rs`: not changed in R95.

Camp (crate `rotland`):
- `rotland/src/camp.rs` (189 lines): `Camp` struct (`economy` line ~30, `trader` line ~33), `tick(day, hour)` at line ~116 (sets `restock_mult` and `supply_demand`, then `trader.tick_with_config`). This is the daily tick hook.
- `rotland/src/camp/actions.rs`: `apply(...)` returns `Option<String>` (the status line text, e.g. "Bought 2 ..."). Not changed by R95 unless the helper must.
- `rotland/src/camp/persist.rs`: save and load of camp systems. Saved in `sys.extra` by key: `"bank"`, `"trader"`, `game::GUNSMITH_SAVE_ID`, `"skills"`. Missing key on load = nothing is read, so old saves keep the default. R95 adds the key `"livingWorld"` here (one `extra.insert` + one `if let Some(v) = sys.extra.get(...)` block).
- `rotland/src/app/frame_ui/camp.rs` builds `CampView` (line ~28). R95 does NOT change `CampView`: the closed flag lives on `TraderStock` instead (see Design).

UI (crate `rotland_ui`):
- `rotland_ui/src/camp_ui/draw_shop.rs` (192 lines): `draw_buy_column` (buy price line 41, `buy_blocker` line 45), `draw_sell_column` (sell price line 145). Greyed label text is built from `info_text` (line ~59).
- `rotland_ui/src/camp_ui/view.rs`: `CampView` (line 154) with `trader_stock: Option<&TraderStock>`. Use that to read the closed flag.

Towns:
- `world/src/towns/mod.rs` line 112: `TownSite` (world content). Towns have NO trade or food state in the game today. R95 keeps its own town list in `data/living_world.json` (ids: `dusthollow`, `blackwater`, `halden`). Do not read `TownSite` (not needed).

Save and defaults:
- Save structs live in `save/src/file.rs` (`SaveFile`, `Systems` with `extra` map). Old saves without a key use serde/`unwrap_or` defaults. Tests pattern: `from_save_value` in `game/tests/all/*_tests.rs` (see `game/tests/all/supply_economy_tests.rs` from R94).

Tests:
- `game/tests/all/main.rs` (lead only): last lines are `mod shop_fixes_tests;`, `mod storage_tests;`, `mod smart_companions_tests;`, plus R94's `mod` lines. Helpers add the line only to run the gate, then revert and write it under `## Worker notes`.
- Existing day-sim test file: `game/tests/all/day_simulator_tests.rs` (R94). Extend it; add new file `game/tests/all/living_world_tests.rs` for R95 (new).

Gate: `tools/gate.sh --task tasks/<file>.md` (full) or `--quick`. Workers run only the gate, never plain cargo.

## Numbers (Claude defaults; owner may tune by eye later)

| Key | Value | Where | Source tag |
|---|---|---|---|
| caravans.maxUnitsPerTrip | 3 | `data/living_world.json` | `// new: DECISIONS 2026-12-06` |
| caravans route travelDays | 1 or 2 per route | `data/living_world.json` routes | `// new: DECISIONS 2026-12-06` |
| towns[].initialFood | dusthollow 40, blackwater 25, halden 60 | `data/living_world.json` | `// new: DECISIONS 2026-12-06` |
| towns[].targetFood | dusthollow 40, blackwater 25, halden 60 | `data/living_world.json` | `// new: DECISIONS 2026-12-06` |
| traderTown | "halden" | `data/living_world.json` | `// new: DECISIONS 2026-12-06` (owner question 1) |
| threat.riseRatePerDay | 0.01 | `data/town_threat.json` | `// new: DECISIONS 2026-12-06` |
| threat.caravanRelief | 0.05 | `data/town_threat.json` | `// new: DECISIONS 2026-12-06` |
| threat.overrunAt | 1.0 | `data/town_threat.json` | `// new: DECISIONS 2026-12-06` |
| threat.startThreat | 0.0 | `data/town_threat.json` | `// new: DECISIONS 2026-12-06` |
| day_sim.caravans | same routes as living_world.json | `data/day_sim.json` (copied numbers, not a link) | `// new: DECISIONS 2026-12-06` |

Food is "food units" (the same unit the day sim uses, `foodId` canned_beans). The live game has no per-town food yet: the living world state holds one food number per town (new). It is not the camp trader stock.

## Design (shared)

- Daily step: runs once per in-game day from `Camp::tick` (guard: stored `last_step_day`, so it runs once even when `tick` runs every frame).
- Caravans move food from a town above its target to a town below its target, up to `maxUnitsPerTrip`, never more than the surplus or the deficit. Towns already overrun are skipped (both as source and as destination). Each trip is in flight for `travelDays` and then arrives (saved as a list of in-flight trips).
- Threat: each non-overrun town gets +0.01 per day. A caravan arrival at a town lowers its threat by 0.05 (floor 0.0). At threat >= 1.0 the town is overrun. Overrun never clears; it is saved.
- An overrun trader town: the camp trader is closed. Buys and sells are refused, the shop text says "Overrun". Implemented as `TraderStock::set_closed(bool)` / `is_closed()`, set each frame by `Camp::tick` (no change to `CampView`).
- One message line when a caravan arrives or a town falls. It is stored in `Camp.living_note: Option<String>` and shown only if the existing status path can show it without editing a file outside the ownership table; otherwise the helper writes the gap in Worker notes.
- Old saves: no `livingWorld` key means: food = initialFood, threat 0.0, overrun false, no trips in flight.

## Shared-line rule
- `game/tests/all/main.rs`, `game_camp/src/lib.rs`, `rotland/src/main.rs`: lead only.
- `game_camp/src/economy/mod.rs`: the owning task adds its own `mod` and `pub use` lines only.
- Do not edit `AGENTS.md`, `CLAUDE.md`, `docs/`. No sounds. No new screens.
