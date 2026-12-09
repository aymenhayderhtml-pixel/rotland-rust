# MINE-8B: mine dressing pass 2 (world crate only)

Files: world/src/mine/dress.rs, world/src/mine/dress_clutter.rs, world/src/mine/dress_detail.rs (new), world/src/mine/dress_tests.rs, world/src/mine/lamps.rs, world/src/mine/mod.rs, world/src/mine/tests.rs, data/mine.json (only the `dress` and `lamps` blocks)

Test: mine

Read docs/PLAN_MINE.md, world/src/mine/ (layout.rs, lamps.rs, dress*.rs), and the pictures /tmp/mine4c/mine_inside.png
(level 1 hall: far too dark, rails run in a messy criss-cross) and /tmp/mine4c/mine_drift.png (drift: looks good).

## What to fix / add
1. Level 1 hall and other big halls/caverns are nearly black. Add more lamps there (lamps along hall walls / hung from the
   ceiling over the main floor, spacing in data/mine.json `lamps`), so the hall floor is lit in pools like the drifts.
   Lamps are baked per vertex (bake.rs reads lamps.rs positions) so more lamps cost build time, not FPS. Keep the total under
   the per-block limit the bake uses (read bake.rs). Tests: every hall has >= N lamps, lamps not inside rock.
2. Hall rails: ONE straight rail line along the hall's long axis joining the drift rails that enter it, no criss-crossing
   pieces, no rail pieces lying across each other. Test: no two rail pieces in a hall cross / overlap.
3. New `dress_detail.rs` places the new detail models (being made now by another helper, names exact; missing ones draw
   nothing until baked): `mine_stalactites` (hung from ceilings in caverns/natural cave tunnels/halls, find ceiling by
   marching up the carved shape), `mine_lagging` (against drift walls between some supports), `mine_vent_pipe` (along the
   ceiling of the main drifts, end to end, 4 m pieces), `mine_chain` (hanging in halls), `mine_bucket`, `mine_lantern_floor`,
   `mine_rocks_small` (floor scatter in natural tunnels and near ore spots), `mine_puddle` (low floor spots), `mine_brace`
   (at some support corners). Densities in data/mine.json `dress`. Keep the 1.6 m clear path rule (test it for the new props).
   Aim: clearly richer close-up detail everywhere; several hundred more props.
4. Wire dress_detail into the existing `dress()` output so rotland/src/mine/props.rs picks them up with no change there.

## Checks
Write code + tests carefully. Run `tools/gate.sh --task tasks/MINE-8B.md --quick` ONCE when done (it builds; do not loop
builds — read errors and fix them all before re-running; at most 3 runs total). No game runs, no pictures (Claude takes them).
Write the new prop counts per kind in Worker notes.

## Rules
Only these files. Numbers in data/mine.json or tagged `// new: DECISIONS 2026-12-09 (why)`. Another helper is editing
rotland/src/mine/zombies.rs and humanoid code, and another makes Blender models: don't touch those. No sounds, never pkill -f,
never run cargo directly, never git add/commit.

## Worker notes
- Rails: the level 1 hall (`railNode`) now has ONE straight line along its long axis (7 pieces end to end, no overlap), and drift rails are clipped where their tunnel enters the hall's ellipsoid (plus `railJoinGapM`), so nothing criss-crosses inside the hall. The shared clip is `rail_range` in dress.rs (tested per drift).
- Lamps: the `lamps` block gained `hallRingUpFrac`, `hallSpacingM`, `hallRowFrac`, `hallDropM`; `perHall` 4 -> 6 and `hallFrac` 0.5 -> 0.75. Each hall/cavern gets a wall ring PLUS a ceiling row along its long axis (l1hall 10 lamps, cavern 11, pool 9, was 4 each). `hall_lamps_for` splits the list per node so dress gives each lamp the right part. The "per-block limit" the task mentions is not in this checkout's bake.rs (it loops all lamps, no cap); total mine lamps went ~88 -> ~111, which only costs bake time.
- New `dress_detail.rs` (the `detail` block of data/mine.json `dress`) places props on the carved shape (floor by marching down, ceiling by marching up). Counts on this layout:
  | model | count |
  |---|---|
  | mine_stalactites | 78 |
  | mine_lagging | 32 |
  | mine_vent_pipe | 65 |
  | mine_chain | 14 |
  | mine_bucket | 55 |
  | mine_lantern_floor | 9 |
  | mine_rocks_small | 37 |
  | mine_puddle | 12 |
  | mine_brace | 51 |
  | **total** | **353** |
  Stalactites cover hall/cavern ceilings and natural cave tunnels (cave tunnels under 3 m high skipped so they don't block the way); vent pipes run end to end on every drift ceiling; puddles take the lowest floor spots; rocks also go under ore spots. Wired at the END of `dress()` so rotland/src/mine/props.rs needs no change (models missing from the pack are skipped until baked; the .glb files were already in assets/models/mine).
- Tests: new ones check every hall has >= 8 lamps, hall lamps are in air, hall rails are one straight line and never cross/overlap, all 9 detail kinds are placed, >= 300 detail props, the 1.6 m clear path for the new floor props, and stalactites/vent pipes sit in air. Existing tests now share one cached kit (the detail pass makes `dress()` slower to rebuild).
- Gate: `tools/gate.sh --task tasks/MINE-8B.md --quick` -> clippy PASS, test PASS (87 passed, filter mine), numbers PASS, unused PASS. Scope FAILs only on 20 files outside this task's Files line in the shared checkout (other helpers' mine .glb models and task files, .commandcode): nothing from this task.
