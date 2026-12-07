# v2.0.1 wave 8-C notes: long functions in rotland/audio/pack/baker

This wave wins: the 6 longest non-test functions (over 80 lines) in `rotland/src`,
`audio/src`, `pack/src` and `baker/src`. All 6 were in `rotland/src`; nothing in
audio, pack or baker was long enough to make the top 6 (the longest there is
`baker/src/mesh.rs:extract_geometry`, 145 lines, left unchanged because it was
not one of the 6).

Every split is a pure move: same statements, same order, same numbers and
floating-point maths. Helpers are private (`fn` or `pub(super)` in child files).
Where a helper had to re-borrow the same frame state, it repeats the same
`if let (Some(...), ...)` guard, which has no side effects.

## Functions split (file:function, old lines -> new longest)

- `rotland/src/app/frame_camp.rs:update_camp_and_stats`: 277 -> hub 44.
  Children in `rotland/src/app/frame_camp/`: longest is
  `hints.rs:update_hints` 110; also `progress.rs` (136, four helpers),
  `screens.rs` (44), `trees.rs` (26).
- `rotland/src/app/startup.rs:init`: 239 -> init 22.
  Same file: longest is `apply_test_flags` 63; also `apply_launch_args` 51,
  `load_save_or_menu` 62, `apply_ui_args` 41, `apply_start_adjustments` 50.
- `rotland/src/app/frame_ui/hub.rs:hub_panel`: 237 -> hub_panel 140.
  Child `rotland/src/app/frame_ui/hub/actions.rs` (156): `apply_hub_action` 62,
  plus small helpers for trunk move, craft, cancel craft and dog commands.
- `rotland/src/app/frame_sim_zombies/step.rs:step_zombies_and_events`: 221 -> 78.
  Same file: `handle_zombie_events` 54, `handle_director_events` 50,
  `apply_bite_damage` 47, `hit_feedback` 21, `take_heard` 14.
- `rotland/src/app/frame_ui/hud.rs:hud_panel`: 216 -> `draw_hud_and_world` 82.
  Same file: `fill_hud_inputs` 69, `build_hud_state` 61; vehicle/boat dashboard
  moved to `rotland/src/app/frame_ui/hud/vehicle.rs` (48).
- `rotland/src/app/minimap.rs:draw_minimap_overlay`: 211 -> `draw_minimap_hud` 78
  (unchanged, it was never long). Child `rotland/src/app/minimap/overlay.rs`
  (244): `markers` 50, `player_and_frame` 50, `terrain` 44, `streets` 38.

## Left unchanged

- `rotland/src/app/frame_ui/hud.rs:speech_bubbles` and
  `rotland/src/app/minimap.rs:draw_minimap_hud`: short already, untouched.
- `baker/src/mesh.rs:extract_geometry` (145 lines): not among the 6 longest,
  so left as is per the task.
- No audio or pack function was over the cut.

## Notes for Claude

- `rotland/src/app/frame_ui/hud.rs` keeps the original early-return shape for
  `on_main`; the helper still receives `on_main` and uses `!on_main` in the same
  two places.
- Child modules follow the folder-with-hub's-name pattern; no parent `mod.rs`
  was edited (`frame_camp.rs`, `hub.rs`, `hud.rs` and `minimap.rs` declare their
  own `mod`).

## Gate report
- date: 2026-12-07
- base: main
- files changed (14): rotland/src/app/frame_camp/hints.rs, rotland/src/app/frame_camp/progress.rs, rotland/src/app/frame_camp.rs, rotland/src/app/frame_camp/screens.rs, rotland/src/app/frame_camp/trees.rs, rotland/src/app/frame_sim_zombies/step.rs, rotland/src/app/frame_ui/hub/actions.rs, rotland/src/app/frame_ui/hub.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/frame_ui/hud/vehicle.rs, rotland/src/app/minimap/overlay.rs, rotland/src/app/minimap.rs, rotland/src/app/startup.rs, tasks/V201-W8C-notes.md
- tests passed: 3288
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
