# R57-09: owner choices (water money, dog key)

Run after R57-08 is merged (shares `frame_input.rs`).

Test: owner_choice

Files: data/items.json, game_core/src/items/def.rs, game_camp/src/economy/rules.rs, game/src/keybinds/actions.rs, game/tests/all/keybinds_tests.rs, game/tests/all/dogs_tests.rs, game/tests/all/economy_tests.rs, rotland/src/app/state.rs, rotland/src/app/frame_input.rs, rotland/src/app/frame_ui/hud.rs, tools/README_TOOLS.md, tasks/R57-09-owner-choices.md

## Do
1. The water bottle sells for $0 (free river water boiled must not make money). Its BUY price must stay the same: add an optional per-item sell value (for example `sellValue: 0` on `water_bottle` in `data/items.json`, serde default = none = old behaviour), used by `sell_price` (`game_camp/src/economy/rules.rs:54`). Selling a $0 item must not take the item away for nothing: it cannot be sold. Test buy price unchanged, sell refused, other items unchanged.
2. Dog keys: G always means stay / follow, with or without Shift (so it works while sprinting). "Send home" moves to its own key. The owner asked for H, but H is already the horse whistle (`frame_world/horse_interact.rs:50`) and car horn. Use H only if it can be made to never clash (H whistles when a horse is tamed): it cannot, so use K if K is unused (check all key bindings and `data/`), else another free letter. Update binding defaults (`state.rs:61-62`), prompts or help text that mention Shift+G, and the existing key tests in `frame_input.rs:470-490`.

If a file you need is not in Files, STOP and list it in Worker notes.

## Worker notes
- Water: `data/items.json` water_bottle gets `"sellValue": 0`; new `ItemDef.sell_value: Option<u32>` (`game_core/src/items/def.rs`, None = use value). `sell_price` returns 0 for sellValue 0 (`game_camp/src/economy/rules.rs`); `sell_with_unloader` returns 0 and sells nothing when price is 0. Buy price stays $6. Other items unchanged.
- Dog keys: chosen key is **K** (no other binding or code uses K; checked `game/src/keybinds`, `rotland/src`, `data/`). `dog_home` = K, no Shift (`game/src/keybinds/actions.rs`). `dog_stay` = G, now ignores Shift (`input.pressed(keys.dog_stay)` in `frame_input.rs`), so it works while sprinting. `KeyMap.dog_stay` is now a plain `KeyCode` (`rotland/src/app/state.rs`).
- `default_code: 75` is tagged `// moved: game/src/keybinds/keycode_map.rs` (the Godot code for K is in that table). No DECISIONS row was needed, so `docs/DECISIONS.md` is untouched.
- Tests: `keybinds_tests.rs` defaults now expect dog_home = 75 / "K"; `economy_tests.rs` price test skips water sell check and adds `owner_choice_*` tests; `frame_input.rs` tests replace the Shift+G test with `owner_choice_dog_stay_g_works_with_or_without_shift` and `owner_choice_dog_home_is_k_and_ignores_shift`.
- Not changed (outside Files): `rotland_ui/src/camp_ui/draw_shop.rs:145` still shows the sell price, so water shows `$0` in the sell list. Selling it does nothing. Decide if the shop should show "Trader won't buy" instead.
- No other file mentions Shift+G as a player hint. `frame_ui.rs` `fill_keys` maps `{dog_stay}` to G, which is still right; no `{dog_home}` hint exists.

## Gate report
- date: 2026-12-04
- base: main
- files changed (9): data/items.json, game_camp/src/economy/rules.rs, game_core/src/items/def.rs, game/src/keybinds/actions.rs, game/tests/all/economy_tests.rs, game/tests/all/keybinds_tests.rs, rotland/src/app/frame_input.rs, rotland/src/app/state.rs, tasks/R57-09-owner-choices.md
- tests passed: 2537
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
