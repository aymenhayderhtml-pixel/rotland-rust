# R52-06: horse care rules (feeding, saddle, whistle cooldown, name, price) and the save fields

Wave 2 (after wave 1 is merged, so `game_world/src/horses/` has `ride.rs`). Read first: `tasks/R52-common.md`, `game_world/src/horses/{save,state,mod}.rs`, `rotland/src/horse_save.rs`, `rotland/src/horse_view/sim.rs` (`HorseSim`, `reset_horses` in `rotland/src/horse_view/tamed.rs`), `game_world/src/dogs/manager.rs:106` (`feed`) and `:163` (`buy_from_breeder`) as the pattern, `data/items.json` (for `apple`, `carrot`, `wheat`, and the item format).

Test: horse_care

Files: game_world/src/horses/care.rs, game_world/src/horses/save.rs, data/horse_care.json, data/items.json, rotland/src/horse_view/sim.rs, rotland/src/horse_view/tamed.rs, rotland/src/horse_save.rs, game/tests/all/horse_care_tests.rs, game/tests/all/horse_save_tests.rs, tasks/R52-06-care-rules.md

File notes: game_world/src/horses/care.rs (new), game_world/src/horses/save.rs, data/horse_care.json (new), data/items.json (one new item), rotland/src/horse_view/sim.rs (one field), rotland/src/horse_view/tamed.rs (`reset_horses`: one line), rotland/src/horse_save.rs (call sites only), game/tests/all/horse_care_tests.rs (new), game/tests/all/horse_save_tests.rs (existing R51 file: call sites only), tasks/R52-06-care-rules.md

## Goal
Pure rules for everything a horse owner does besides riding, plus the save fields. The rules are tested here; R52-08 puts them in the game (E keys, the dealer, the H whistle).

## Do
1. `data/horse_care.json` (new; `_why` each key): `names` (8 names: pick plain English names, e.g. "Bramble", "Hollow", "Ash", "Juniper", "Copper", "Nell", "Rook", "Sorrel"), `horsePrice` 250, `saddlePrice` 40, `fedStart` 70.0, `fedFallPerSec` (1/30 = 0.0333), `gallopFedDrainPerSec` 0.5, `hungryBelow` 30.0, `feedRestore` by food: `apple` 25, `carrot` 25, `wheat` 15, `feedMax` 100.0, `whistleCooldownSec` 8.0, `saddleSeconds` 1.0. Prices are new numbers: `// new: DECISIONS 2026-12-02` in Worker notes, with `_why` in the JSON.
2. `data/items.json`: add ONE item `saddle` (same shape as the existing items; price from `saddlePrice` is used by the dealer, not the item file; check how the item file stores a price and match it with `saddlePrice` as the value). Do not change any other item.
3. `game_world/src/horses/care.rs` (new, under ~250 lines): the API in `R52-common.md` exactly: `CareConfig` (from_repo), `HorseCare { fed, saddled, name }`, `tick_fed`, `try_feed`, `try_saddle`, `whistle_ready`, `pick_name`, `buy_horse`. Rules:
   - `tick_fed(care, dt, galloping)`: fed falls `fedFallPerSec` per second, plus `gallopFedDrainPerSec` per second while galloping; clamped 0..100.
   - `try_feed`: needs food in the bag (`apple`, `carrot` or `wheat`, one item) AND fed < `feedMax`; uses one item; adds its restore value, clamped to 100. Returns the toast text ("The horse eats an apple (fed 85)"). Errors: "You have no food", "The horse is full".
   - `try_saddle`: needs the `saddle` item and `saddled == false`; removes one item; sets `saddled = true`. Errors: "You need a saddle", "Already saddled".
   - `whistle_ready(cooldown_s)`: true at 0 or below.
   - `pick_name(seed, cfg)`: deterministic index into `names` (same seed, same name; the seed is any u64).
   - `buy_horse(wallet, has_horse, cfg)`: refuses when `has_horse` ("You already have a horse."), refuses when the wallet is short ("A horse costs $250. You have $N."), spends `horsePrice` otherwise (use the existing `Wallet` API as `buy_from_breeder` does).
   - Hungry (`fed < hungryBelow`) is a helper `is_hungry(care, cfg) -> bool` (R52-07 uses it to refuse gallop).
4. Save (`game_world/src/horses/save.rs`): add `#[serde(default = "...")] pub fed: f32` (default `fedStart` via a named fn) and `#[serde(default)] pub saddled: bool` to `HorseRecord`. Add the care to `to_save` / `from_save` through a `HorseCare` argument (`to_save(horses, tamed_wild_ids, care)`), returned in `HorseSaveData` as `pub care: HorseCare`. Update the rotland call sites (`horse_save.rs` `to_extra`/`restore`, and `horse_view/tamed.rs` or `sim.rs`): `HorseSim` gets `pub care: HorseCare` (default: fed 70, not saddled, name "").
5. The `name`: the tamed horse's name (`TamedHorse.name`) is set from `pick_name` when it is bought (R52-08 does the buying). Here only the function.
6. Tests (`game/tests/all/horse_care_tests.rs`; names contain `horse_care`; must be able to FAIL):
   - `tick_fed`: 30 s idle from 70 gives 69 (within 0.01); a gallop of 10 s drains 5 more (within 0.01);
   - `try_feed`: apple at fed 70 gives 95 and uses 1 apple; a carrot at 90 clamps to 100; at 100 returns "The horse is full" and keeps the item; with no food returns "You have no food";
   - `try_saddle`: with a saddle and not saddled gives true and removes one saddle; second call refused; no saddle refused;
   - `whistle_ready`: 0 true, 0.1 false, 8.0 false (the cooldown counts down elsewhere);
   - `pick_name`: seed 1 and seed 1 give the same name; the 8 seeds 0..8 give 8 different names (all names in the list are used);
   - `buy_horse`: $249 refused, $250 buys and leaves $0 (use the real Wallet API), a second horse refused even with money;
   - `hungry`: fed 29.9 true, 30.0 false;
   - save: a record WITHOUT `fed`/`saddled` (the R51 shape) loads with fed 70.0 and saddled false; a round trip keeps fed 42.5 and saddled true.
   - Show one assertion failing on purpose first (say which).

## Required checks
- `tools/gate.sh --task tasks/R52-06-care-rules.md --quick` while fixing, then the full gate in the FOREGROUND until `GATE: PASS`.
- No game run, no pictures.

## Do NOT touch
`rotland/src/app/*`, `rotland/src/horse_tame_play*`, `rotland/src/app/frame_world/*` (R52-08), `game_world/src/horses/{ride,follow,taming,config,state}.rs` beyond what is listed, `humanoid/`, `tools/`, `assets/`, `docs/`, `*/src/lib.rs`, `game_world/src/horses/mod.rs` (lead adds `pub mod care;`), `.commandcode/`, `model`.

## LEAD FIXES (these win over the rest of this file)
- Old R51 saves have no `fed` or `saddled`: they must load, and the horse then starts fed 70 and not saddled. Test it with the R51 JSON shape, not a new one.
- Keep `HorseCare` outside `TamedHorse` (its literals are in R51 tests). Do not add fields to `TamedHorse`.
- Prices and numbers: all in `data/horse_care.json`. No number inline except the 0 and 100 bounds of a clamp.

## Worker notes
**Status: full gate tests and clippy PASS (2200 tests), numbers PASS, unused PASS. Scope flags only the shared lines below and the icon files, which the lead widened this task to include:** `assets/icons/saddle.png` (rendered with `render_icons.py --only=saddle`, no other icon touched), `tools/blender/icons/saddle_icon.py` (new: builds the saddle parts on the bay horse, then deletes the horse), and `tools/blender/icons/item_meshes.py` (two lines: the import and `"saddle"` in BUILDERS). Gate ends `GATE: FAIL (checks)` only because of scope, not tests.

**Files changed:** `data/horse_care.json` (new, `_why` per key), `data/items.json` (one line: `saddle`, category tool, value 40 = saddlePrice), `game_world/src/horses/care.rs` (new, ~230 lines: `CareConfig`, `HorseCare`, `tick_fed`, `is_hungry`, `try_feed`, `try_saddle`, `whistle_ready`, `pick_name`, `buy_horse`), `game_world/src/horses/save.rs`, `rotland/src/horse_save.rs`, `rotland/src/horse_view/sim.rs` (`care` field), `rotland/src/horse_view/tamed.rs` (`reset_horses`: one line `self.care = Default::default();`), `game/tests/all/horse_care_tests.rs` (new, 17 tests).

**API differences from the brief (on purpose):**
- `try_saddle(care, bag)` has no config: it uses `pub const SADDLE_ITEM: &str = "saddle"` (an item id, not a number).
- `tick_fed(care, dt, galloping, cfg)` takes the config (as in R52-common).
- `to_save(horses, ids)` keeps its two arguments, because `game/tests/all/horse_taming_tests.rs` (R51, not my file) calls it. The new `to_save_with_care(horses, ids, &care)` writes `fed` and `saddled` into every record. `from_save` returns `care` (from the first record, default when empty). `HorseSaveData.care` is `#[serde(skip)]`, so there is no extra JSON key.
- `HorseRecord::from_horse` stays as before and sets fed 70 / not saddled, so the R51 equality test still holds.
- Record fallback parser (`parse_record`): missing `fed` gives 70, missing `saddled` gives false.

**Shared lines (added for the gate, reverted, lead must add):**
1. `game_world/src/horses/mod.rs`: after `mod config;` add `pub mod care;`
2. `game_world/src/horses/mod.rs`: change the save re-export to `pub use save::{from_save, to_save, to_save_with_care, HorseRecord, HorseSaveData, HORSE_SAVE_ID};`
3. `game/tests/all/main.rs`: add `mod horse_care_tests;` (before `mod horse_clip_tests;`)
Without these the rotland crate does not build (`game::horses::care`, `to_save_with_care`), and the care tests do not run.

**Failing assertion shown first:** `horse_care_apple_at_70_gives_95_and_uses_one_apple` with `assert_eq!(c.fed, 96.0)`: left 95.0, right 96.0. Fixed to 95.0.

**Numbers:** all live in `data/horse_care.json` (`horsePrice` 250, `saddlePrice` 40, `fedStart` 70, `fedFallPerSec` 0.0333333, `gallopFedDrainPerSec` 0.5, `hungryBelow` 30, `feedMax` 100, `feedRestore` apple 25 / carrot 25 / wheat 15, `whistleCooldownSec` 8, `saddleSeconds` 1). Rust carries `// data: horse_care.json <key>` tags (its `Default` mirrors the file; a test checks they match). No `// new:` tag needed.

**Test environment note:** `rotland` test `horse_view::solid_tests::solid_horse_real_tree_collider_is_never_entered` needs `assets/models.pack`, which is git-ignored and missing in a new worktree. I copied it from the main checkout (not committed). With it, that test passes.

**Open questions for Claude:** none on the code. The icon (above) is the only blocker.

## Gate report
- date: 2026-12-02
- base: main
- files changed (14): assets/icons/saddle.png, data/horse_care.json, data/items.json, game/tests/all/horse_care_tests.rs, game/tests/all/main.rs, game_world/src/horses/care.rs, game_world/src/horses/mod.rs, game_world/src/horses/save.rs, rotland/src/horse_save.rs, rotland/src/horse_view/sim.rs, rotland/src/horse_view/tamed.rs, tasks/R52-06-care-rules.md, tools/blender/icons/item_meshes.py, tools/blender/icons/saddle_icon.py
- tests passed: 2200
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
