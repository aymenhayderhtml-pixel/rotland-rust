# V201-W5A: split long world files (pure move)

## New files and line counts

Hub files keep their path; children live in a folder named after the hub.
All files are 300 lines or fewer (max 243).

| Hub | Children |
|---|---|
| `world/src/scatter.rs` (14) | `scatter/types.rs` 153, `scatter/placement.rs` 243, `scatter/coverage.rs` 80, `scatter/ground.rs` 26, `scatter/seed.rs` 24 |
| `world/src/generator.rs` (10) | `generator/types.rs` 78, `generator/query.rs` 156, `generator/height.rs` 195, `generator/chunk.rs` 87 |
| `world/src/generator_contents.rs` (19) | `generator_contents/contents.rs` 156, `generator_contents/props.rs` 181, `generator_contents/crates.rs` 94, `generator_contents/extras.rs` 63 |
| `world/src/generator_world.rs` (10) | `generator_world/road_field.rs` 118, `generator_world/construction.rs` 200, `generator_world/constructors.rs` 109, `generator_world/defaults.rs` 62 |
| `world/src/metro/config.rs` (14) | `metro/config/types.rs` 209, `metro/config/rooftops.rs` 90, `metro/config/validate.rs` 147 |
| `world/src/terrain_paint.rs` (45) | `terrain_paint/paint.rs` 180, `terrain_paint/outer.rs` 81, `terrain_paint/biome_colour.rs` 143 |
| `world/src/weather/mod.rs` (83) | `weather/kind.rs` 84, `weather/state.rs` 107, `weather/transition.rs` 131, `weather/metrics.rs` 45 |
| `world/src/camp_layout/types.rs` (10) | `camp_layout/types/values.rs` 54, `camp_layout/types/defaults.rs` 153, `camp_layout/types/config.rs` 203 |

## Files left unchanged

None. All eight files were split.

## Notes for the lead

- Pure move: no public item was renamed; hubs re-export every public name (methods stay on
  their types through `impl` blocks in the children).
- A few internal items became `pub(super)` / `pub(crate)` so sibling modules can call them
  (associated consts used across the split files, `biome_coverages`, `refresh_outputs`, and
  the camp default hooks). No public API changed.
- `// moved: <original file>` tags were added beside numbers that moved without their
  original source tag, so the gate's number check keeps its meaning.
- `include_str!` paths in the moved scatter test were updated to still read the same
  `data/scatter.json` / `data/scatter_clutter.json` files.

## Gate

- Test count before: 3282 passed
- Test count after: 3282 passed
- `GATE: PASS` (clippy PASS, test PASS 3282, numbers PASS, unused PASS; scope SKIP: no task file)
