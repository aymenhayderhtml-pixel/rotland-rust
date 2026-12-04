# R58-04: camp night HUD panel and map warning (drawing only)

Wave 1. Read first: `tasks/R58-common.md` (design 4 and 5), `rotland/src/siege_view.rs` (whole: the panel style, `scaled_margin`, `draw_thin_health_bar`, the `siege_view_draws_cleanly` test), `rotland_ui/src/menus/theme.rs` (`PANEL_BG`, `DANGER`, `ACCENT`, `BORDER`, `TEXT_PRIMARY`, `FONT_BODY`, `ui_scale`, `paint_top_accent`), `rotland_ui/src/map_ui/view.rs`, `rotland_ui/src/map_ui/draw.rs:1-30` and `:160-228`, `rotland_ui/src/map_ui/draw_icons.rs:1-40`, `rotland/src/app/frame_ui/hub.rs:90-105`.

Test: night_hud

Files: rotland/src/camp_night_view.rs, rotland_ui/src/map_ui/view.rs, rotland_ui/src/map_ui/draw.rs, rotland_ui/src/map_ui/draw_icons.rs, rotland/src/app/frame_ui/hub.rs, tasks/R58-04-night-hud-map.md

## Goal
The screens can show a camp-night line (countdown, siege, breach) with a wall bar, and the map can mark the camp in red. Values are plain arguments; R58-07 passes the real ones from `camp.nights`.

## Do
1. `rotland/src/camp_night_view.rs` (NEW, under 170 lines; style of `siege_view.rs`, `use crate::menus::theme;`):
   - Consts tagged `// new: DECISIONS 2026-12-04`: `PANEL_OFFSET_Y: f32 = 118.0` (below the base-siege alert at 74), `PANEL_PAD_X = 16.0`, `PANEL_PAD_Y = 8.0`, `BAR_WIDTH = 180.0`, `BAR_HEIGHT = 6.0`, `BAR_GAP = 4.0`.
   - `pub fn panel_edge(danger: bool) -> Color32`: `theme::DANGER` when danger, else `theme::ACCENT`.
   - `pub fn bar_fraction(f: Option<f32>) -> Option<f32>`: None stays None; NaN -> Some(0.0); else clamp 0..=1.
   - `pub fn draw_camp_night_panel(ctx: &egui::Context, text: &str, wall_fraction: Option<f32>, danger: bool)`: nothing when `text` is empty. Area id `"rotland_camp_night_panel"`, `Order::Foreground`, `anchor(Align2::CENTER_TOP, vec2(0.0, PANEL_OFFSET_Y * scale))`, not interactable; frame fill `theme::PANEL_BG`, stroke `panel_edge(danger)`; the text (`FONT_BODY`, `TEXT_PRIMARY`); when `bar_fraction` is Some, a thin bar under it labelled `Walls` (fill colour green above 0.5, amber above 0.25, else `theme::DANGER`; copy `health_bar_color` logic from `siege_view.rs` into a private fn, do not import it); `theme::paint_top_accent` with the edge colour.
   - Tests in the same file (`#[cfg(test)] mod tests`, names `night_hud_*`): `bar_fraction` cases (None, NaN, -1, 0.4, 2); `panel_edge` both ways; a draw test like `siege_view_draws_cleanly` calling `draw_camp_night_panel` with ("Siege at nightfall in 8 h", Some(0.7), false), ("Walls broken! Zombies in the camp: traders closed", Some(0.0), true), ("", None, false), ("Zombies at the camp walls", None, true).
2. `rotland_ui/src/map_ui/view.rs`: new field `pub camp_warning: Option<&'a str>,` with a doc comment ("R58: red camp warning text, e.g. 'Siege in 8 h'; None = no warning").
3. `rotland_ui/src/map_ui/draw_icons.rs`: `pub fn draw_camp_warning(painter: &egui::Painter, at: Pos2, text: &str)`: two red rings around the camp icon (radius 15 and 19, `Color32::from_rgb(200, 40, 30)`, stroke 2.0, tagged `// new: DECISIONS 2026-12-04 (camp warning ring)`), the text below the icon (`Align2::CENTER_TOP`, offset +12 y, 13 px, same red, black outline is not needed).
4. `rotland_ui/src/map_ui/draw.rs`: after the marker loop, `if let (Some(text), Some(camp)) = (view.camp_warning, view.camps.first()) { draw_camp_warning(&painter, to_screen_pos(*camp), text); }` (check the real variable names in that block; `camps` holds `Vec2`). Add `| Red rings at camp: siege warning` to `LEGEND_TEXT` (before "Gold diamond") and a test `night_hud_legend_names_the_camp_warning` in `legend_tests`.
5. `rotland/src/app/frame_ui/hub.rs`: in the `MapView { .. }` literal add `camp_warning: None,` (R58-07 fills it). Nothing else.

## Do not
- Shared line (lead adds at merge; add for the gate, revert, list in Worker notes): `rotland/src/main.rs` `mod camp_night_view;` (next to `mod siege_view;`).
- Do not call the panel from `hud.rs` (R58-07 does). Do not touch `game_camp/`, `world/`, `siege_view.rs`.
- No sounds. Files under ~300 lines.

## Worker notes
- Files changed: `rotland/src/camp_night_view.rs` (new, 144 lines), `rotland_ui/src/map_ui/view.rs`, `rotland_ui/src/map_ui/draw_icons.rs`, `rotland_ui/src/map_ui/draw.rs`, `rotland/src/app/frame_ui/hub.rs`, `tasks/R58-04-night-hud-map.md`.
- `pub` names added:
  - `rotland/src/camp_night_view.rs`: `panel_edge(danger: bool) -> Color32`, `bar_fraction(f: Option<f32>) -> Option<f32>`, `draw_camp_night_panel(ctx: &egui::Context, text: &str, wall_fraction: Option<f32>, danger: bool)` (`#![cfg_attr(not(test), allow(dead_code))]` until R58-07 wires it).
  - `rotland_ui/src/map_ui/view.rs`: `MapView::camp_warning: Option<&'a str>`.
  - `rotland_ui/src/map_ui/draw_icons.rs`: `draw_camp_warning(painter: &egui::Painter, at: Pos2, text: &str)`.
- Shared line (reverted before commit; add at merge):
  - `rotland/src/main.rs` (next to `mod siege_view;`): `mod camp_night_view;`
- Tests (`night_hud` filter, 4 passed with `mod camp_night_view;` active):
  - `camp_night_view::tests::night_hud_bar_fraction_handles_none_nan_and_bounds`
  - `camp_night_view::tests::night_hud_panel_edge_matches_danger`
  - `camp_night_view::tests::night_hud_panel_draws_cleanly`
  - `map_ui::draw::legend_tests::night_hud_legend_names_the_camp_warning`
- Wiring notes for R58-07: call `crate::camp_night_view::draw_camp_night_panel(ctx, &hud.text, hud.wall_fraction, hud.danger)` from `rotland/src/app/frame_ui/hud.rs`, and pass `camp_warning` into `MapView` in `rotland/src/app/frame_ui/hub.rs`.
- Open questions: none.

## Gate report
- date: 2026-12-04
- base: main
- files changed (6): rotland/src/app/frame_ui/hub.rs, rotland/src/camp_night_view.rs, rotland_ui/src/map_ui/draw_icons.rs, rotland_ui/src/map_ui/draw.rs, rotland_ui/src/map_ui/view.rs, tasks/R58-04-night-hud-map.md
- tests passed: 2548
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
