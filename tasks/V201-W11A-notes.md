# v2.0.1 wave 11-A notes

Pure-move split of the 8 longest non-test functions in `rotland_ui/`. No drawing
order, numbers or behaviour changed; no tests added or removed.

| File:function | Old lines | New longest |
|---|---|---|
| `rotland_ui/src/menus/menus_draw/menus_draw_settings.rs:draw_settings` | 134 | 59 (`draw_settings`) |
| `rotland_ui/src/menus/menus_draw/menus_draw_settings/video.rs:draw_video_tab` | 129 | 35 (`draw_graphics_row`) |
| `rotland_ui/src/gunsmith_ui/draw_sell.rs:draw_sell_row` | 128 | 60 (`draw_sell_row_info`) |
| `rotland_ui/src/camp_ui/draw_bounties.rs:draw_bounties` | 128 | 50 (`draw_active_bounty`) |
| `rotland_ui/src/hub_ui/draw_crafting.rs:draw_crafting_subpanel` | 127 | 49 (`draw_crafting_recipe_row`) |
| `rotland_ui/src/hud/warmth.rs:draw_warmth_bar` | 122 | 52 (`draw_warmth_bar`) |
| `rotland_ui/src/metro_ui/draw_map/draw.rs:draw_metro_map` | 117 | 36 (`draw_tower_labels`) |
| `rotland_ui/src/hud/vitals.rs:draw_vital_bars_polished` | 117 | 51 (`draw_health_bar` in `hud/vitals/polished.rs`) |

## Wiring notes

- `hud/vitals.rs` is over 300 lines, so the split function moved to the child file
  `hud/vitals/polished.rs` (hub keeps its path). `vitals.rs` declares `mod polished;`
  and re-exports `draw_vital_bars_polished`, so `vitals::draw_vital_bars_polished`
  call sites are unchanged. `hud/mod.rs` was not touched.
- `camp_ui/draw_bounties.rs` now imports `game::bounties::{BountyDef, BountyManager}`
  for helper signatures.
- `hub_ui/draw_crafting.rs` now imports `Inventory, RecipeDef, RecipeRegistry` from
  `game` for helper signatures.
- `metro_ui/draw_map/draw.rs` passes the local `to_screen` closure to helpers by
  reference (`&impl Fn(Vec2) -> Pos2`).

## Left unchanged

- Nothing in the 8 target functions was left unsplit; all helpers are now under 80
  lines. Other long functions in the crate were outside this batch.
