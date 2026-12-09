# MINE-6: ore shop at the mine entrance (UI task)

Files (new files fine under these folders): game_camp/src/economy/mine_stock.rs (+ mod line), rotland_ui/src/shop_ui/** , rotland/src/mine_shop.rs (new) + its `mod` line in rotland/src/main.rs or lib, rotland/src/app/** (only the small wiring lines: key press, draw call, map marker), data/mine.json (new `shop` block only), data/items.json (only if a helmet lamp item is missing), game/tests/all/mine_shop.rs + mod line in game/tests/all/main.rs, data/scenes/mine_shop.json

Test: mine_shop

Read first: docs/PLAN_MINE.md, AGENTS.md rules. Look at how the existing rooftop trader works and copy that design:
game_camp/src/economy/rooftop_stock.rs, rotland_ui/src/shop_ui/mod.rs, rotland/src/safe_house_play.rs,
game/tests/all/rooftop_trade.rs, data/rooftop_trader.json. Mining items (coal, copper_ore, iron_ore, silver_ore,
quartz, gold_ore, raw_gem, pickaxe) are in data/items.json; mining code is game_player/src/mining. The mine site
(world position of the entrance pad) comes from world/src/mine/site.rs (`mine_placement()`, `MineSite::to_world`);
data/mine.json `game.entranceSpotM` is where the player spawns in front of the mouth.

## What to build
1. Pure logic `mine_stock.rs`: buy prices for each ore (sell-to-shop), sell prices for pickaxe and a helmet lamp
   (add `helmet_lamp` item if none exists; if a headlamp/flashlight item already exists, reuse it and say so).
   Prices in data/mine.json `shop` (rare = more: coal cheap, gold/raw_gem expensive). "Sell all ores" action.
   Unit tests in game/tests/all/mine_shop.rs (sell all, not enough money, stack counts).
2. A small shop stand on the entrance pad (place an existing prop model like a table/crate stall — e.g.
   mine_table + mine_crates_stack from assets/models/mine — beside the pad, NOT in front of the mouth; offset in
   data/mine.json `shop`). Press the normal interact key near it to open the shop screen.
3. Shop screen in rotland_ui/src/shop_ui: reuse the existing shop UI look. Two tabs or two columns: "Sell ores"
   (each ore row: icon, count, price, sell 1 / sell all) and "Buy" (pickaxe, helmet lamp). Show money. Clean,
   readable, same style as the rooftop trader. Escape closes.
4. Map marker for the mine shop on the map (see rotland_ui/src/map_ui how other places are marked).
5. Scene data/scenes/mine_shop.json: player standing on the pad looking at the stall (copy data/scenes/mine_entrance.json).

## Checks
Only `tools/gate.sh --task tasks/MINE-6.md --quick` until the last line is `GATE: PASS`. Then
`flock /tmp/rotland-heavy.lock tools/cargo.sh build -q` and one picture:
`flock /tmp/rotland-heavy.lock tools/hidden.sh target/debug/rotland --scene=data/scenes/mine_shop.json --save-dir=/tmp/mine6/saves --out=/tmp/mine6`
LOOK at it; describe honestly in Worker notes. If there is a way to open the shop screen from a flag (like other
shop UIs), take a picture of the screen too.

## Rules
Another helper works at the same time on world/src/mine/*, rotland/src/mine/*, assets/models, tools/blender,
render_frame.rs: DO NOT edit those. No sounds. Every new number in data/*.json or tagged `// new: DECISIONS 2026-12-09 (why)`.
Never run cargo directly except the build line above; never pkill -f; never git add/commit. Fill in `## Worker notes`
(what you built, wiring, files touched, questions).

## Worker notes
- **What was built:**
  1. `data/mine.json` `shop` block: ore buyback prices scaling by rarity (`coal` $4, `copper_ore` $8, `iron_ore` $10, `quartz` $14, `silver_ore` $24, `gold_ore` $45, `raw_gem` $70), gear stock (`pickaxe` $45 x5, `flashlight` $30 x5), stand offset `[8.0, 0.0, 6.5]` beside the flat pad, and stall props (`mine_table`, `mine_crates_stack`). Reused the existing `flashlight` item in `data/items.json` (already has icon `assets/icons/flashlight.png` and working light toggle) instead of adding a new `helmet_lamp` item.
  2. `game_camp/src/economy/mine_stock.rs` (`MineShopConfig`, `MineShopProp`, `MineShopGear`, `MineStock`): config loading/validation, sorted ore listing, `buy_blocker` / `buy` (stock, dollars, weight/slots), `sell_ore`, `sell_all_ores`, `bag_ores_value`, and save/load (`to_save` / `from_save`).
  3. `rotland_ui/src/shop_ui/mine_shop.rs` (`draw_mine_shop`, `MineShopView`, `MineShopUiState`, `MineShopAction`): centered two-column shop screen matching the camp/rooftop trader palette (`Sell ores` with icon/swatch, per-ore price, count, `Sell 1`, `Sell all`, and header `Sell all ores (+$...)`; `Buy` with Pickaxe & Flashlight icons, prices, stock, and `Buy 1` with disabled hover reasons; `Your dollars` header, status line, `Close (Esc)` footer + Escape key).
  4. `rotland_ui/src/map_ui/` (`MapView::mine_shop`, `draw_mine_shop_icon`, legend entry `Gold M: mine shop`): gold `M` square + `"Mine Shop"` label on the big map.
  5. `rotland/src/mine_shop.rs` (`MineShopPlay`): loads `shop` config, restores/saves `systems.extra["mine_shop"]`, places `mine_table` + `mine_crates_stack` on `gunsmith_world` scenery with static box colliders, handles `[E] Mine Shop` prompt & opening/walking-away close, builds `MineShopView`, applies shop actions, and provides `stand_pose_for_scene()` + `--mine-shop[=stand|open]` test flag.
  6. `data/scenes/mine_shop.json` and `game/tests/all/mine_shop.rs` (5 tests: config validation, rarity price ordering, sell 1 & sell all across multiple stacks, money/stack-count/save checks, stand pad placement).
- **Wiring:** `PlaySide::mine_shop` (`rotland/src/app/state/camp.rs`), `UiState::mine_shop` (`rotland/src/app/state/ui.rs`), `restore.rs` (load + `spawn_scenery`), `save_load.rs` (`save_into`), `frame_world/world_prompts.rs` (`[E] Mine Shop`), `frame_ui.rs` (`draw_mine_shop`), `frame_camp.rs` + `screens.rs` (auto-close when walking away), `frame_input/keys.rs` & `frame_ui/hud.rs` (block hotkeys/tracker while open), `frame_ui/hub.rs` + `hub/view.rs` (map marker), `test_flags/mod.rs` + `apply/startup.rs` (`--mine-shop=stand|open`).
- **Files touched:** `data/mine.json` (`shop` block), `data/scenes/mine_shop.json`, `game_camp/src/economy/mine_stock.rs`, `game_camp/src/economy/mod.rs`, `game/tests/all/mine_shop.rs`, `game/tests/all/main.rs`, `rotland_ui/src/lib.rs`, `rotland_ui/src/shop_ui/mod.rs`, `rotland_ui/src/shop_ui/mine_shop.rs`, `rotland_ui/src/map_ui/view.rs`, `rotland_ui/src/map_ui/draw_icons.rs`, `rotland_ui/src/map_ui/draw/helpers.rs`, `rotland/src/main.rs`, `rotland/src/mine_shop.rs`, `rotland/src/app/state/camp.rs`, `rotland/src/app/state/ui.rs`, `rotland/src/app/start_world/restore.rs`, `rotland/src/app/save_load.rs`, `rotland/src/app/frame_camp.rs`, `rotland/src/app/frame_camp/screens.rs`, `rotland/src/app/frame_input/keys.rs`, `rotland/src/app/frame_world/world_prompts.rs`, `rotland/src/app/frame_ui.rs`, `rotland/src/app/frame_ui/hud.rs`, `rotland/src/app/frame_ui/hub.rs`, `rotland/src/app/frame_ui/hub/view.rs`, `rotland/src/app/test_flags/mod.rs`, `rotland/src/app/test_flags/apply/startup.rs`, `rotland_ui/src/map_ui/draw.rs`.
- **Pictures inspected:**
  - `/tmp/mine6/mine_shop.png`: Player stands on the flat dirt entrance pad facing the `mine_table` (with lantern, papers, and yellow helmet on shelf) and `mine_crates_stack` ("ORE" crate) side-by-side, with `[E] Mine Shop` prompt centered cleanly over the table and the mine mouth/rock face clearly visible to the right (stall does not block the mouth).
  - `/tmp/mine6/mine_shop_ui.png`: Open "Mine Shop" overlay (`Your dollars: $20`), left column "Sell ores" showing all 7 ore rows with color swatches, prices, bag counts (`Coal x8`, `Copper Ore x3`, `Iron Ore x0`, `Quartz x0`, `Silver Ore x2`, `Gold Ore x1`, `Raw Gem x1`), `Sell 1` / `Sell all` buttons, and header `Sell all ores (+$219)`; right column "Buy" showing `Pickaxe ($45) x5` and `Flashlight ($30) x5` with PNG icons and disabled `Buy 1` buttons (since $20 < $30/$45); `Close (Esc)` footer button.
  - `/tmp/mine6/mine_shop_map.png`: Big map view showing the gold `M` square + `"Mine Shop"` label and legend entry `Gold M: mine shop` (overlaps the player arrow when standing directly beside the stall).
- **Known issues / open problems:**
  - Full `tools/gate.sh` passed clippy (`PASS`) and 3424 tests including all `mine_shop` tests, failing only on 8 pre-existing/WIP tests from the parallel helper's files (`every_weapon_id_has_sound_entry` for `pickaxe`, `data_integrity::every_item_has_icon_png` for ore PNGs, `weapon_wear_tests::weapon_wear_json_covers_all_weapons`, `stance_tests::every_weapon_and_fishing_rod_has_a_stance`, `two_hand_list_weapon_rules_matches_weapons_json`, and 3 `mine::dress_tests::*` tests).

## Gate report
- date: 2026-12-09
- base: main
- files changed (75): assets/icons/pickaxe.png, assets/models/mine/mine_barrel.glb, assets/models/mine/mine_crate.glb, assets/models/mine/mine_crates_stack.glb, assets/models/mine/mine_drill.glb, assets/models/mine/mine_ore_coal_broken.glb, assets/models/mine/mine_ore_coal.glb, assets/models/mine/mine_ore_copper_broken.glb, assets/models/mine/mine_ore_copper.glb, assets/models/mine/mine_ore_gem_broken.glb, assets/models/mine/mine_ore_gem.glb, assets/models/mine/mine_ore_gold_broken.glb, assets/models/mine/mine_ore_gold.glb, assets/models/mine/mine_ore_iron_broken.glb, assets/models/mine/mine_ore_iron.glb, assets/models/mine/mine_ore_quartz_broken.glb, assets/models/mine/mine_ore_quartz.glb, assets/models/mine/mine_ore_silver_broken.glb, assets/models/mine/mine_ore_silver.glb, assets/models/mine/mine_rubble.glb, assets/models/mine/mine_sign_danger.glb, assets/models/mine/mine_table.glb, assets/models/mine/mine_toolrack.glb, assets/models/weapons/pickaxe.glb, .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/mine.json, data/scenes/mine_drift.json, data/scenes/mine_shop.json, game_camp/src/economy/mine_stock.rs, game_camp/src/economy/mod.rs, game/tests/all/main.rs, game/tests/all/mine_shop.rs, model, rotland/src/app/frame_camp.rs, rotland/src/app/frame_camp/screens.rs, rotland/src/app/frame_input/keys.rs, rotland/src/app/frame_ui/hub.rs, rotland/src/app/frame_ui/hub/view.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/frame_ui.rs, rotland/src/app/frame_world/world_prompts.rs, rotland/src/app/render_frame.rs, rotland/src/app/save_load.rs, rotland/src/app/start_world/restore.rs, rotland/src/app/state/camp.rs, rotland/src/app/state/ui.rs, rotland/src/app/test_flags/apply/startup.rs, rotland/src/app/test_flags/mine.rs, rotland/src/app/test_flags/mod.rs, rotland/src/main.rs, rotland/src/mine/mod.rs, rotland/src/mine/props.rs, rotland/src/mine_shop.rs, rotland/src/mine/solid.rs, rotland/src/mine/spot.rs, rotland/src/mine/tests.rs, rotland_ui/src/lib.rs, rotland_ui/src/map_ui/draw/helpers.rs, rotland_ui/src/map_ui/draw_icons.rs, rotland_ui/src/map_ui/draw.rs, rotland_ui/src/map_ui/view.rs, rotland_ui/src/shop_ui/mine_shop.rs, rotland_ui/src/shop_ui/mod.rs, tasks/MINE-4B.md, tasks/MINE-4C.md, tasks/MINE-6.md, tools/blender/hq/mine_clutter.py, tools/blender/hq/mine_ores.py, tools/blender/hq/pickaxe.py, world/src/mine/config.rs, world/src/mine/dress_clutter.rs, world/src/mine/dress.rs, world/src/mine/dress_tests.rs, world/src/mine/mod.rs
- tests passed: 3424
- clippy: PASS
- test: FAIL
- checks: SKIP
- gate: FAIL (test)
