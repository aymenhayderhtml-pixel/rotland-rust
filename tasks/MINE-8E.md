# MINE-8E: place the hall set pieces

Files: world/src/mine/dress_hall.rs (new), world/src/mine/dress.rs (one call line), world/src/mine/mod.rs (mod line), world/src/mine/dress_tests.rs, data/mine.json (only `dress` block: new `hall` sub-block and `solidBox` entries)

Test: mine

Read tasks/MINE-8D.md Worker notes (models, sizes, front = +Y Blender, and the suggested placement rules) and the existing
dress code (world/src/mine/dress.rs, dress_clutter.rs, dress_detail.rs: floor marching, clear-path rule, how `front`/yaw and
`solidBox` colliders work). Place the 8 new models by the suggested rules, numbers in data/mine.json `dress.hall`:
- level-1 hall: 1 mine_office (back to wall, door facing the open floor), 1 mine_hoist + 1 mine_cage beside it, 1 mine_generator
  near the office, 1-2 mine_ore_chute at the hall edge beside the rail line, 1 mine_sorting_table, 1 mine_stairs + 2 mine_walkway
  sections along one wall (stairs leading up to the walkway end).
- other halls / big caverns: 1 office or generator, 1 sorting table, 1 chute where rails are; hoist+cage only in one more big hall.
- Never block the 1.6 m clear path or the rail line; nothing floating or sunk (floor march); no overlap with existing props
  (keep a gap; test it). Colliders: solidBox for all 8 (walkway/stairs too, simple box for now).

## Checks
Write code + tests, then `tools/gate.sh --task tasks/MINE-8E.md --quick` at most 3 times total (read and fix all errors
before re-running). No game runs, no pictures. Worker notes: count per model and where.

## Rules
Only these files. Another helper edits rotland/src/mine/zombies.rs and rotland zombie code: don't touch. No sounds, never
pkill -f, never run cargo directly, never git add/commit.

## Worker notes

Code: `world/src/mine/dress_hall.rs` (new), one call in `dress()` after the detail pass, `mod dress_hall;`,
`dress.hall` + the 8 models in `solidBox` in data/mine.json, and the MINE-8E tests at the end of dress_tests.rs.
The shared checkout still holds other helpers' edits, so the gate's scope step lists 45 files outside this task;
my changed files are exactly the task's list. Clippy, the mine tests (96 passed) and numbers/unused all pass.

**Counts (18 pieces, 3 nodes):**

| Model | Total | Where |
|---|---|---|
| mine_office | 2 | l1hall (wall), pool (wall) |
| mine_hoist | 2 | l1hall (wall), cavern (near sorting table) |
| mine_cage | 2 | l1hall (by hoist), cavern (by hoist) |
| mine_generator | 2 | l1hall (by office), cavern (wall) |
| mine_ore_chute | 4 | l1hall x2 (rail line), cavern x1, pool x1 |
| mine_sorting_table | 3 | l1hall, cavern, pool (wall) |
| mine_stairs | 1 | l1hall (end of the walkway run) |
| mine_walkway | 2 | l1hall (one run along a wall) |

**Rules used:** pieces stand on the carved floor (floor marched at the spot), inside the outer wall band
(`wallFrac` 0.7 of the node half-size) with their front to the open floor; the ore chute faces the rail line and
stays within 4 m of it; paired pieces stay within 7 m of their anchor; walkway sections run end to end along one
wall with the stairs' top landing 0.5 m past the last one. The slope under a piece may rise 1.6 m / fall 1.0 m,
the 1.6 m walking path and rail line stay clear, and a 0.4 m gap is kept from the rest of the kit and between pieces.
All 8 models are in `dress.solidBox`.

**Known issues:** walkway and stairs get one simple solid box (as the task says) - they need walkable colliders
later. Models are not in `assets/models.pack` yet (no bake in this job), so the game warns until the next bake.
No game run and no pictures, per the task.

STATUS: DONE
FILES: world/src/mine/dress_hall.rs, world/src/mine/dress.rs, world/src/mine/mod.rs, world/src/mine/dress_tests.rs, data/mine.json, tasks/MINE-8E.md
TRY: tests only (`cargo test mine`); in game after the next model bake, walk the l1hall (office, hoist+cage, generator, 2 chutes by the rails, sorting table, stairs+walkway) and the cavern/pool set pieces
NOTES: walkway/stairs colliders are simple boxes for now; scope check only fails on other helpers' files in the shared checkout
