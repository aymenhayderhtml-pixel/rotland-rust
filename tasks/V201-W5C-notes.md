# V201-W5C notes

Branch: `t3/bee3cbef`
Task: split 11 long Rust files (pure move) in own git worktree.

## Test count
- before: 3282 passed
- after: 3282 passed (unchanged)

## Gate
`GATE: PASS` (clippy PASS, test PASS 3282, numbers PASS, unused PASS; scope SKIP: no task file)

## New files (line counts)
### game_camp/src/building/siege/ (hub siege.rs, 8)
- config.rs 111
- system.rs 271
- targeting.rs 94

### game_zombie/src/horde_tactics/pile/ (hub pile.rs, 13)
- types.rs 65
- tracker.rs 320
- helpers.rs 74

### game_zombie/src/horde_tactics/tactics/ (hub tactics.rs, 17)
- camp_side.rs 162
- defence.rs 120
- routing.rs 168

### game_core/src/fire/grid/ (hub grid.rs, 37)
- types.rs 31
- access.rs 96
- ignite.rs 51
- step.rs 94
- tests.rs 168

### game_zombie/src/zombie/brain/ (hub brain.rs, 114)
- input.rs 106
- construct.rs 125
- update.rs 125

### game_camp/src/guild/companion/squad/ (hub squad.rs, 81)
- sync.rs 163
- health.rs 122
- query.rs 94

### game_camp/src/camp_nights/runtime/ (hub runtime.rs, 47)
- construct.rs 101
- tick.rs 288

### rotland_ui/src/metro_ui/draw_map/ (hub draw_map.rs, 29)
- config.rs 109
- draw.rs 166
- labels.rs 136

### humanoid/src/aim/ (hub aim.rs, 34)
- config.rs 133
- controller.rs 203
- joints.rs 25
- spring.rs 57

### humanoid/src/grip/ (hub grip.rs, 24)
- apply.rs 30
- class.rs 48
- controller.rs 95
- joints.rs 31
- table.rs 115
- tests.rs 95

## Files left unchanged
- `rotland_ui/src/menus/theme.rs` (436 lines) was left unchanged. It is compiled twice:
  `menus/mod.rs` loads it as `menus::theme`, and `menus_draw.rs` loads the same file again
  with `#[path = "theme.rs"] pub mod theme;`. Any child `mod` declared in it would be loaded
  twice, which Rust rejects ("file is loaded as a module multiple times"). Splitting it would
  require editing `menus_draw.rs`, which is outside this task's allowed files.

## Move notes
- Pure move: same code, same order, same public names re-exported from each hub.
- Where a private helper or method is now called from a sibling child module, its visibility
  was widened to `pub(super)` (e.g. pile geometry helpers, aim spring helpers, camp-nights
  `clear_attack`) or the definition stayed in the hub (e.g. `FireGrid` struct, `Numbers`/`Step`/
  `ZombieBrain` in brain.rs, `CampNights` in runtime.rs) so existing `pub(super)` fields keep
  the same reach. No logic changed.
- `humanoid/src/aim/spring.rs` carries a `// moved: humanoid/src/aim.rs` tag on the tuple-field
  line so the number checker sees the `0.1` as moved, not new.
- `pile/tracker.rs` (320) is slightly over 300: the `PileTracker` struct and all methods that
  touch its private fields must stay in one module; it is still under the 400 maximum.
