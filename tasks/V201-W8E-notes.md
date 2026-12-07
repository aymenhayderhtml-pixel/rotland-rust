# v2.0.1 wave 8-E notes

Task: split the 6 longest non-test functions still over 80 lines in `world`,
`engine`, `rotland_ui`, `game_player`, `game_world`, `save`, `physics`. Pure
moves only: same logic, order of operations, numbers and maths.

## Functions split

| file:function | old lines | new longest |
|---|---|---|
| rotland_ui/src/camp_ui/guild/shop_ui.rs:draw_shop_column | 184 | 41 (draw_shop_column); 46 (draw_locked_stock) |
| rotland_ui/src/menus/menus_draw/menus_draw_slots.rs:draw_slot_card | 181 | 58 (draw_slot_card); 60 (draw_filled_card in child) |
| rotland_ui/src/hub_ui/draw_trunk.rs:draw_trunk | 181 | 51 (draw_trunk); 58 (draw_storage_column) |
| rotland_ui/src/map_ui/draw_city.rs:draw_city_and_road | 180 | 46 (draw_city_and_road); 58 (draw_district_labels in child) |
| rotland_ui/src/camp_ui/guild/tasks_ui.rs:draw_tasks_column | 176 | 47 (draw_tasks_column); 63 (draw_active_task) |
| rotland_ui/src/hub_ui/draw_bag_details.rs:draw_details_panel | 168 | 49 (draw_details_panel); 64 (draw_item_details) |

New helpers per file:

- shop_ui.rs: draw_shop_header, draw_shop_item, draw_shop_item_header,
  draw_shop_item_stock, draw_shop_item_buy, draw_locked_stock.
- menus_draw_slots.rs: card drawing moved to the child
  `menus_draw/menus_draw_slots/card.rs` (file was already ~400 lines):
  draw_slot_card, draw_card_header, draw_filled_card, draw_empty_card,
  draw_damaged_card, meta_row.
- draw_trunk.rs: draw_trunk_backdrop, draw_trunk_title, draw_bag_column,
  draw_storage_column, draw_trunk_footer.
- draw_city.rs: street/road/label helpers moved to the child
  `map_ui/draw_city/streets.rs` (hub would pass ~300 lines): draw_towns_and_trailheads,
  draw_camp_road, draw_city_streets, draw_blocked_crosses, draw_city_label,
  draw_district_labels.
- tasks_ui.rs: draw_active_tasks, draw_active_task, draw_offered_tasks,
  draw_offered_task.
- draw_bag_details.rs: draw_item_picture, draw_item_header, draw_item_weight,
  draw_action_buttons, draw_item_details, draw_empty_slot.

## Left unchanged

- `draw_delete_confirm` in menus_draw_slots.rs is 82 lines but was not one of
  the 6 longest, so it was not split.
- No shader (.wgsl) files touched.
- Nothing under rotland/, audio/, pack/, baker/, game_camp/, game_zombie/,
  game_core/, humanoid/ was touched.
- No tests added or removed; test count stays 3288.
