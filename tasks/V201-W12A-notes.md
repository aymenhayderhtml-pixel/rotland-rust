# V2.0.1 wave 12-A notes

Batch 4: split the remaining non-test functions over 80 lines in `rotland_ui/src/`, longest first
(10 functions). Pure move: same drawing calls, order and numbers, so screens look identical.

| file:function | old lines | new lines |
|---|---|---|
| hub_ui/draw_bounties.rs:draw_quick | 117 | 26 |
| hud/boat_motor.rs:draw_motor_hud | 112 | 38 |
| gunsmith_ui/draw_repair.rs:draw_repair_row | 108 | 42 |
| gunsmith_ui/draw_repair.rs:draw_repair | 101 | 34 |
| camp_ui/upgrades/card.rs:draw_next_level_body | 101 | 29 |
| camp_ui/draw_shop.rs:draw_buy_column | 96 | 28 |
| hud/boosts.rs:draw_boosts | 96 | 35 |
| camp_ui/draw_bank.rs:draw_bank_column | 95 | 36 |
| camp_ui/guild/mod.rs:draw_guild | 94 | 44 |
| camp_ui/draw_shop.rs:draw_sell_column | 89 | 31 |

New private helpers (all in the same file):

- draw_bounties.rs: `draw_taken_bounties`, `draw_offered_bounties`.
- boat_motor.rs: `draw_motor_card`, `draw_motor_bars`, `draw_motor_alert`, plus a small
  `MotorLayout` struct to keep the bar helper's argument count low.
- draw_repair.rs: `draw_repair_all_bar`, `draw_repair_item_info`, `draw_repair_row_action`.
- upgrades/card.rs: `draw_next_upgrade_header`, `draw_next_costs`, `draw_build_button`.
- draw_shop.rs: `draw_buy_row`, `draw_buy_buttons`, `draw_sell_row`.
- boosts.rs: `draw_heal_pill`, `draw_adrenaline_pill`, `draw_nvg_pill`, plus a small `PillStyle`
  struct to keep the pill helpers' argument counts low.
- draw_bank.rs: `draw_bank_row`.
- guild/mod.rs: `draw_guild_rank_banner`.

Left unchanged: functions still just over 80 lines that are outside the top 10
(`gunsmith_ui/mod.rs:draw` 88, `camp_ui/upgrades/detail.rs:draw_line_icon` 87,
`hud/downed.rs:draw_downed_bar` 87, `menus/theme/widgets.rs:menu_button` 86,
`map_ui/state.rs:ensure_texture` 84, `menus/theme/style.rs:build_menu_style` 83,
`menus/menus_draw/menus_draw_slots.rs:draw_delete_confirm` 82) and the test helper
`gunsmith_ui/tests.rs:sample_view` (test code, out of scope).

No tests added or removed; no file outside `rotland_ui/` touched.
