# R94: Changing prices + day simulator (shared facts)

Plan: `docs/PLAN_2.0.md` (R94 row). Idea S13: `docs/LOCKED_AFTER_R61.md` line 132 (bazaarBot, MIT, Lars A. Doucet; Rust rewrite, no copied code).
Rules: `AGENTS.md`, `tasks/LEAD.md`. Every new number: `// new: DECISIONS 2026-12-06` or `// data: economy.json supplyDemand.<key>`. The lead writes the DECISIONS rows (list in `tasks/R94-round.md`).
All R94 tests start with `r94_`. Gate line in every task file: `Test: r94_`.

## Facts checked in the code (2026-12-06)

Trading lives in `game_camp/src/economy/` (crate `game_camp`, re-exported by `game`):
- `config.rs`: `EconomyConfigData` struct at line 47 (`#[serde(default, rename_all = "camelCase")]`, fields startDollars 20, sellRate 0.5, buyRate 1.0, restockHour 6, bankSlots 40, interactRange 4.0, stock list). `validate` at line 100. Loaded by `from_repo()` (line 80) from `data/economy.json`.
- `trader.rs`: `TraderStock` struct at line 12. Fields: `qty` (BTreeMap id -> u32), `order`, `last_restock_day`, `base_stock: Vec<StockEntry>` (the base counts), `restock_mult` (`#[serde(skip, default)]`, set by the camp each tick, lines 17-19). `tick` at line 106 refills all stock to base once per day after restock_hour. `to_save` line 133 and `from_save` line 146 are hand-written JSON (`"qty"`, `"restockDay"`), so new keys are safe.
- `rules.rs`: `scaled_value` line 42 (floor, min 1); `buy_price` line 52 (`value x buy_rate`); `sell_price` line 59 (uses `sellValue`; 0 = never sold); `buy_blocker` line 69; `buy` line 99; `sell` line 136; `sell_with_unloader` line 149. "Sold items do not join trader stock" (doc comment, line ~134).
- `wallet.rs` (`Wallet`, dollars), `bank.rs` (`Bank`, deposit/withdraw move dollars from the wallet).
- `mod.rs` re-exports the public names (lines 1-15). New modules must be added there.

Callers:
- One trader per camp: `rotland/src/camp.rs:33` (`pub trader: TraderStock`), created at line 90, ticked at line 116 (`tick(day, hour)`, sets `restock_mult` first).
- Buy/sell button presses: `rotland/src/camp/actions.rs` line 11 (`game::buy(... self.economy.buy_rate ...)`) and line 15 (`game::sell(... sell_rate ...)`).
- Shop UI: `rotland_ui/src/camp_ui/draw_shop.rs` line 41 (buy price text, `buy_price(d, view.buy_rate())`), line 45 (`buy_blocker`), line 145 (sell price text). `rotland_ui/src/camp_ui/view.rs` lines 224-229 (`buy_rate()`, `sell_rate()`).
- Rooftop trader (`rotland/src/safe_house_play.rs` line 60, `rooftop_stock`) and gunsmith (`game_camp/src/gunsmith/stock.rs`, `ShopStock = TraderStock`) also use `TraderStock`. Out of scope for R94 (see open questions).

Tests:
- `game/tests/all/economy_tests.rs` (price math, buy/sell, restock tests) uses `game::economy::*`.
- Save tests pattern: `from_save_value` in other `game/tests/all/*_tests.rs` files.
- Shared file `game/tests/all/main.rs`: last line today is `mod smart_companions_tests;` (line 138). Each helper's test file needs one `mod` line there (lead writes it).

Data (`data/economy.json`, 33 lines): startDollars 20, sellRate 0.5, buyRate 1.0, restockHour 6, bankSlots 40, interactRange 4, stock = 23 lines of `{id, qty}`.

Gate: `tools/gate.sh --task tasks/<file>.md` (full) or `--quick` (clippy + the `Test:` filter). Workers run only the gate; never plain cargo.

## Design (Claude defaults, the owner can change the feel numbers later)

- One market = one `TraderStock`. Towns have no trade state today (grep: towns only feed world content). The simulator models several towns as several markets (pure data), so per-town trade can come later without a rewrite. Open question 1.
- Price multiplier from stock ratio `r = stock / base`:
  `mult = clamp(1 + sensitivity * (1 - r), minMult, maxMult)`; base 0 gives 1.0.
  Defaults (`data/economy.json` `supplyDemand`): `enabled` true, `minMult` 0.5, `maxMult` 2.0, `sensitivity` 1.0, `sellCapFactor` 1.5.
  Effect: empty shelf = x2.0, full = x1.0, overstocked = down to x0.5.
- Price = `buy_price` or `sell_price` (existing formula) times `mult`, floored, at least $1 when the base price is above 0, and 0 stays 0 (never sold).
- Drift back to base: the existing daily full refill does this. No new drift rule in R94.
- Sales add stock: a sold unit adds to trader stock, capped at `base x sellCapFactor`. (This changes the current "sold items do not join trader stock" rule. Open question 2.)
- Old saves: every new field has a serde default; `enabled` true by default in code too.

## Shared-line rule
- `game/tests/all/main.rs`, `game_camp/src/lib.rs`: lead only. Helpers add the line they need only to run the gate, revert it, and write the exact line under `## Worker notes`.
- `game_camp/src/economy/mod.rs`: the owning task adds its own `mod` and `pub use` lines (see the ownership table in `tasks/R94-round.md`). Nothing else.
- Do not edit `AGENTS.md`, `CLAUDE.md`, `docs/`.
- Do not change the sound or UI layout; text only.
