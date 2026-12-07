# V201-W7C notes

## What changed
- The menu theme is now declared once, in `rotland_ui/src/menus.rs` (`pub mod theme;`).
  `menus_draw.rs` no longer has the `#[path = "theme.rs"] pub mod theme;` duplicate; it uses
  `super::theme`, and the settings/slots draw files import `crate::menus::theme` directly.
- `rotland_ui/src/menus/theme.rs` is now a 24-line hub (`mod` + `pub use`) over topic child modules.
  Every public path (`menus::theme::ACCENT`, `menus::theme::menu_button`, ...) still resolves.
  No public items renamed, no numbers changed, no drawing logic changed.

## New files (line counts)
| File | Lines |
|---|---|
| rotland_ui/src/menus/theme/palette.rs | 52 |
| rotland_ui/src/menus/theme/paint.rs | 68 |
| rotland_ui/src/menus/theme/scale.rs | 23 |
| rotland_ui/src/menus/theme/style.rs | 119 |
| rotland_ui/src/menus/theme/widgets.rs | 179 |
| rotland_ui/src/menus/theme/tests.rs | 26 |

`rotland_ui/src/menus/theme.rs` shrank from 436 to 24 lines.
The private `BTN_*`/`CONTROL_BG`/`EXTREME_BG`/`BASE_HEIGHT`/`MIN_SCALE`/`MAX_SCALE` constants are
now `pub(super)` inside `palette`, so they stay private to the theme module.

## One unblocking fix outside the listed files
`rotland/src/app/frame_sim_zombies.rs` was already broken on the base commit (main): the earlier
W5B split moved `ZombieStepOut` into `frame_sim_zombies/step.rs` but did not re-export it, so
`rotland/src/app/frame_sim/input.rs` failed to compile and clippy could not pass. I restored the
pre-split visibility with one line, `pub(super) use step::ZombieStepOut;`, matching the existing
`pub(super)` re-exports. No behavior change.

## Test count
- before: 3288 (baseline gate could not run tests because of the pre-existing clippy error above;
  count is unchanged by construction: the same 2 theme tests were moved, none added or removed)
- after: 3288 (`menus::theme` filter: 2 passed)

## Gate
`GATE: PASS` (clippy PASS, 3288 tests passed, numbers PASS, unused PASS)
