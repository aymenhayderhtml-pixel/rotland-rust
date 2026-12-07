# V2.0.1 wave 9-B notes: split long functions in rotland_ui

Pure move only: same drawing calls, same order, same numbers.

## Functions split (old lines -> new longest function in that file)

- `rotland_ui/src/hub_ui/draw.rs:draw` 163 -> 34 (`draw`, with `draw_background`, `draw_panel`, `draw_tab_bar`, `draw_body`, `draw_status_line`, `draw_footer`)
- `rotland_ui/src/gunsmith_ui/draw_buy.rs:draw_buy_card` 160 -> 42 (`draw_buy_card`, with `card_colors`, `draw_card_header`, `draw_card_summary`, `draw_card_actions`). `draw_buy.rs` was already 312 lines, so the card moved to the child file `rotland_ui/src/gunsmith_ui/draw_buy/card.rs`.
- `rotland_ui/src/hub_ui/draw_bag.rs:draw_slot_grid` 157 -> 47 (`draw_slot_grid`, with `draw_slot_background`, `draw_hotbar_key`, `draw_slot_contents`, `handle_slot_interaction`)
- `rotland_ui/src/map_ui/draw_lake.rs:draw_lake` 155 -> 52 (`draw_lake`, with `draw_water_and_shore`, `draw_docks`, `draw_boats`, `draw_motor_marker`, `draw_village_lots`, `draw_fishing_spots`, `draw_lake_label`). `draw_lake.rs` was already 382 lines, so the rendering moved to the child file `rotland_ui/src/map_ui/draw_lake/render.rs`; the hub keeps the config and helpers.
- `rotland_ui/src/gunsmith_ui/draw_upgrade/cards.rs:draw_slots_panel` 153 -> 70 (`draw_slots_panel`, with `draw_slot_buttons`, `draw_fitted_mod_card`, `draw_mod_options`)
- `rotland_ui/src/camp_ui/draw.rs:draw` 153 -> 31 (`draw`, with `draw_background`, `draw_panel`, `draw_header`, `draw_body`, `draw_status_line`, `draw_footer`)

## Left unchanged and why

- Nothing outside `rotland_ui/` was touched.
- No tests were added or removed; the gate still reports 3288 passing.
- The parent `mod.rs` files were not edited; the two child modules are declared inside their hub files (`draw_buy.rs`, `draw_lake.rs`).
