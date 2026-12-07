# V2.0.1 wave 12-C notes

Pure-move splits in `rotland_ui/src/` only. No logic, drawing order or numbers changed.

## Job 1: functions over 80 lines

- `gunsmith_ui/mod.rs:draw` 88 → split into `draw` (28), `draw_backdrop` (10), `draw_content` (65).
- `hud/downed.rs:draw_downed_bar` 87 → split into `draw_downed_bar` (10), `downed_layout` (33), `draw_downed_panel` (10), `draw_downed_title` (15), `draw_downed_bars` (25), `draw_downed_hint` (29).
- `camp_ui/upgrades/detail.rs:draw_line_icon` 87 → split into `draw_line_icon` (12) and `draw_line_symbol` (79).
- `menus/theme/widgets.rs:menu_button` 86 → split into `menu_button` (23) and `paint_menu_button` (75).
- `map_ui/state.rs:ensure_texture` 84 → split into `ensure_texture` (42), `explored_bounds` (15), `build_map_image` (28), `texture_world_bounds` (12).
- `menus/theme/style.rs:build_menu_style` 83 → split into `build_menu_style` (7), `menu_visuals` (55), `menu_spacing` (10), `menu_text_styles` (18).
- `menus/menus_draw/menus_draw_slots.rs:draw_delete_confirm` 82 → split into `draw_delete_confirm` (3), `draw_delete_backdrop` (10), `draw_delete_dialog` (71).

All helpers are private and live in the same file.

## Job 2: files over 400 lines

None. The largest non-test file in `rotland_ui/src/` is `gunsmith_ui/mod.rs` at 352 lines, so no file split was needed.

## Notes

- No tests added, removed or changed.
- `#[allow(clippy::too_many_arguments)]` on `paint_menu_button` keeps the moved painting code in one helper.
