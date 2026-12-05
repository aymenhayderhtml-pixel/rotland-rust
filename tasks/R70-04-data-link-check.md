# R70-04: data + model link check (one test over data/*.json and the model pack)

Wave 1. Read first: `tasks/R70-common.md` (Verified facts: Data and models; Shared names 04), `game/tests/all/data_integrity.rs` (the 3 existing tests, do NOT duplicate them; read `:17-30` for the allow-list pattern), `game/tests/all/loot_tests.rs` (loader use), `pack/src/model.rs:37-80` (ModelPack), `baker/src/main.rs:40-50` and `:80-90` (how a model name is made from a file name).

Test: data_link_

Files: game/tests/all/data_link_tests.rs (NEW), data/*.json, data/places/*.json (SAFE FIXES ONLY, see below), tasks/R70-04-data-link-check.md

Lead-only line (write it in Worker notes; add it only to run the gate, then revert): `game/tests/all/main.rs`: `mod data_link_tests;`.

## Goal
One test file that fails on the mistakes helpers make in data: unknown item ids, model names that are not in the pack, bad prices, duplicate keys, and recipes that cannot be made. Old `data_integrity.rs` checks stay as they are.

## Do
1. Read the real data first, and write a list of what the checks find (Worker notes). Then write the test so that it FAILS with a readable list for each kind of error.
2. Checks (each a separate `#[test]`, prefix `data_link_`):
   - `data_link_every_model_name_is_in_the_pack`: walk every `data/*.json` and `data/places/*.json` as `serde_json::Value`. Collect strings under keys named exactly `model` or `models` (arrays of strings too), and under keys ending `Model` or `Models` (e.g. `zombieModels`). Ignore numbers and keys like `modelOriginBelowWaterlineM` (they do not end with `Model`). Each name must exist in `assets/models.pack` (`pack::ModelPack::load(paths::repo_path("assets/models.pack"))`, then `find(name)`). If the pack is missing, FAIL with: "assets/models.pack missing: run `cargo run --release -p baker`" (a worktree needs a copy, see `tasks/R70-common.md`).
   - `data_link_item_prices_are_sane`: every entry in `data/items.json` has finite `value` and `sellValue` (when present) >= 0; every `stock` entry in `data/economy.json` has a finite price >= 0 (read the real key name first).
   - `data_link_no_duplicate_keys`: scan the RAW TEXT of `data/items.json` and `data/loot_tables.json` (top-level object keys) for a key that appears twice (serde keeps the last one silently). Use a small scanner in the test or `serde_json::Deserializer` with a visitor that records keys. For `data/recipes.json` (an array), check that no two recipes share an `id`.
   - `data_link_every_recipe_can_be_made`: start from the obtainable set (loot table entries, economy `stock` ids, `data/start_inventory.json` ids, and every recipe output), then repeat: a recipe is craftable when all its inputs are in the set; add its outputs. A recipe whose inputs never become obtainable is an error. Use `game::crafting::RecipeRegistry::from_repo()` and `game::loot::LootTableRegistry::from_repo()` as `data_integrity.rs` does.
   - `data_link_unknown_item_ids_in_loot_and_stock`: ids in loot tables and economy stock exist in `ItemRegistry` (`data_integrity.rs:137` covers recipes; do not repeat recipes).
3. Allow-list: if a real error cannot be fixed safely, add it to a `const ALLOWED: &[(&str, &str)]` list with the reason (same pattern as `UNOBTAINABLE_ALLOW_LIST` in `data_integrity.rs:17-26`). Each entry must say what it is, in the test file. No silent allow.
4. SAFE FIXES in `data/*.json` only when ALL of these hold: the fix is one value or one key name, the right answer is obvious from the code or from another entry (e.g. a typo of an existing item id, a negative price that is clearly a sign typo, a model name that differs from a pack name only by a known suffix), and the game still loads. Each change gets a line in Worker notes with the file, key and old and new value. Anything else goes in Worker notes as a question, and into the allow-list with a reason.
5. Test pass rule: the full gate must end `GATE: PASS` with the real data.

## Do not
- Do not change any `.rs` file other than `game/tests/all/data_link_tests.rs`. Do not change `game/tests/all/main.rs` (lead line only).
- Do not add numbers to `data/*.json` beyond fixing an existing value. No new items or models.
- Do not create or edit `assets/models.pack` (it is gitignored: copy it in, never commit it).
- Do not read the owner's save folders.

## Worker notes
- What changed: new `game/tests/all/data_link_tests.rs` (5 tests, prefix `data_link_`). No `data/*.json` edits: the real data passed every check, so there was nothing safe to fix. No `Cargo.lock` change.
- Data errors found: none that fail a check. Notes from the scan:
  - `res://assets/models/<dir>/<name>.glb` paths (weapons.json, attachments.json, towns.json) name a model by its file stem (`rotland/src/app/state.rs:87`). The test strips the prefix.
  - `farming.json` `crops/*/model` is a prefix: the game loads `<model>_sprout`, `_young`, `_ripe`. The test expands it to those three names.
  - `places/police.json` yard crates with `"model": ""` mean "draw nothing" (`rotland/src/crates.rs:18`). The test skips empty names.
  - `economy.json` stock has no price key. The trader price comes from `items.json` `value`, so the price test checks each stock id names an item, and every item's `value` is finite and >= 0.
  - `budgets.json` `models` is a map of folder to cap (numbers), not model names: not collected.
- Deviation from the brief: recipe craftability does NOT seed recipe outputs. Seeding them makes the check vacuous (it would only repeat `data_integrity.rs`). It seeds only world sources (loot, stock, start kit, butchering, farming) plus the two action items `fish_raw` and `dirty_water` (`ACTION_SOURCES`, same reasons as `data_integrity.rs`), then repeats until no new item appears. A recipe that is never reached fails.
- Allow-lists: `MODEL_ALLOW_LIST` is empty (no real model misses). `ACTION_SOURCES` documents the two action-only items.
- Duplicate keys: scans the raw text of every `data/*.json` and `data/places/*.json` for keys written twice at any depth (serde keeps the last one silently). Also checks recipe ids are unique. Nothing found.
- Model naming rule (`baker/src/main.rs:45`, `:87`): the pack name is the glb file stem, without folder or extension. Confirmed.
- Lead line (add to `game/tests/all/main.rs`, after `mod data_integrity;`): `mod data_link_tests;`. I added it only to run the gate and reverted it (`git checkout`), so `main.rs` is not in my commit.
- Gate: the full gate ends `GATE: FAIL (checks)` only because the scope check flags `game/tests/all/main.rs` (the lead line). Clippy PASS, tests PASS (2861 passed, including the 5 `data_link_` tests), numbers PASS, unused PASS.
- Open question for the lead: the scope check cannot pass without the lead line, so the lead should add `mod data_link_tests;` when merging. Nothing else is outstanding.
- `assets/models.pack` is a copy in the worktree only (gitignored, not committed).

## Gate report
- date: 2026-12-05
- base: main
- files changed (2): game/tests/all/data_link_tests.rs, game/tests/all/main.rs
- tests passed: 2861
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
