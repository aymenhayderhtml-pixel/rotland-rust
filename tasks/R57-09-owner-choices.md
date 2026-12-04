# R57-09: owner choices (water money, dog key)

Run after R57-08 is merged (shares `frame_input.rs`).

Test: owner_choice

Files: data/items.json, game_core/src/items/def.rs, game_camp/src/economy/rules.rs, game/src/keybinds/actions.rs, game/tests/all/keybinds_tests.rs, game/tests/all/dogs_tests.rs, game/tests/all/economy_tests.rs, rotland/src/app/state.rs, rotland/src/app/frame_input.rs, rotland/src/app/frame_ui/hud.rs, tools/README_TOOLS.md, tasks/R57-09-owner-choices.md

## Do
1. The water bottle sells for $0 (free river water boiled must not make money). Its BUY price must stay the same: add an optional per-item sell value (for example `sellValue: 0` on `water_bottle` in `data/items.json`, serde default = none = old behaviour), used by `sell_price` (`game_camp/src/economy/rules.rs:54`). Selling a $0 item must not take the item away for nothing: it cannot be sold. Test buy price unchanged, sell refused, other items unchanged.
2. Dog keys: G always means stay / follow, with or without Shift (so it works while sprinting). "Send home" moves to its own key. The owner asked for H, but H is already the horse whistle (`frame_world/horse_interact.rs:50`) and car horn. Use H only if it can be made to never clash (H whistles when a horse is tamed): it cannot, so use K if K is unused (check all key bindings and `data/`), else another free letter. Update binding defaults (`state.rs:61-62`), prompts or help text that mention Shift+G, and the existing key tests in `frame_input.rs:470-490`.

If a file you need is not in Files, STOP and list it in Worker notes.

## Worker notes
