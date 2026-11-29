# R47-02: Subway pillars get colliders (the player walks through them)

Owner play test (2026-11-29): in the New Halden subway the pillars are visible but the player walks straight through them. Give every subway pillar a solid box collider, the same way the station walls, floors and kiosks already get theirs.

Read first: `tasks/R47-common.md`. Style: `tasks/R46b-common.md`.

Test: pillar

Files: world/src/metro/subway_pillars.rs, world/src/metro/subway_props.rs, world/src/metro/subway.rs, data/subway.json, rotland/src/streaming_metro.rs, world/src/metro/subway_walk.rs, tasks/R47-02-pillar-colliders.md

## What is true today (scout 2026-11-29, checked in the code)
- Pillar model name `subway_pillar`: const `PILLAR` at `world/src/metro/subway_props.rs:26`.
- Pillar positions are made in `station_pieces` (`world/src/metro/subway_props.rs`, `pub(crate) fn station_pieces`, about line 96):
  - Hall: `for x in [-7.0, 7.0]` (about line 238), position `(hall.x + x, hz0 + PILLAR_OFFSET_M)` at the HALL floor height `h`.
  - Platform: `for x in [-20.0, -8.0, 8.0, 20.0]` (about line 253), position `(plat.x + x, plat_z1 - PILLAR_OFFSET_M)` at the PLATFORM floor height `p`.
  - `PILLAR_OFFSET_M` = 0.45 (line 40). So 6 pillars per station, 18 in the city (3 stations).
- The pillar model has NO collider of its own: `subway_pillar` is in the `is_no_collider_prop` list (`rotland/src/streaming_metro.rs`, about line 317). That is why the player walks through it. Do not remove it from the list (the model's own colliders would be wrong); add the box from the world side.
- Model size (Blender, `tools/blender/subway/subway_props.py` `build_pillar`, line 32): plinth and cap are 1.0 m square; the shaft is 0.9 m; the cap top is at z = 3.32 m above the model origin (origin = floor).
- Walls, floors, ramps, kiosks and the train already get colliders in `world/src/metro/subway_walk.rs` `station_colliders_open` (line 49). Boxes come from the private `struct Walls` with `boxed(x0, x1, z0, z1, y0, y1)` (8 world corners, station frame -> world). Reuse that idea; you may make `Walls` `pub(crate)` if that is simplest.
- Streaming: `rotland/src/streaming_metro.rs` `upload` (about lines 54-62) chains `station_colliders_open` and `tunnel_colliders` into `sets`, then adds only the sets whose `set_chunk(&set) == b.coord` (one chunk owns each set). Add the pillar boxes to that same chain (`.chain(...)`).
- The walk path (`walk_path` in `subway_walk.rs`) runs down the middle: x = 0 in the hall (`hall_centre_m[0]`) and along the platform centre. The nearest pillar is 7 m away from that line, so a pillar box does not block the walk test.
- Data: `data/subway.json` has `sizes`, `depths`, `plan`, `tunnelRubbleHeightM` (top level), but no pillar entry. `SubwayLayout` is `world/src/metro/subway.rs:73` (serde; add a field the same way as `tunnel_rubble_height_m`).
- `world/src/metro/subway_tests.rs` has a `test_layout()` helper and calls `station_pieces(&st, [false, false])` (about line 163). Copy that pattern for the new tests.

## Do
1. `data/subway.json`: add a top-level object `"pillar"` with `widthM` 1.0, `heightM` 3.32 and a `_why` line ("Claude default 2026-11-29 (R47-02): collider of subway_pillar, the widest part of build_pillar: plinth and cap 1.0 m square, top at 3.32 m"). Add the matching fields to `SubwayLayout` (`subway.rs`), with a doc comment.
2. Move the pillar spots into one function so the model list and the colliders cannot disagree. In `subway_props.rs` add `pub fn pillar_centres(st: &SubwayStation) -> Vec<Vec3>` returning the 6 world positions (floor height inside), and make `station_pieces` push `PILLAR` at each of them. Keep the numbers exactly as now (`-7/7`, `-20/-8/8/20`, `PILLAR_OFFSET_M`). Check `subway_props.rs` stays under about 300 lines (it is 291 now): if it does not, put `pillar_centres` in the new file and make it `pub` there.
3. NEW `world/src/metro/subway_pillars.rs`: `pub fn pillar_colliders(st: &SubwayStation) -> Vec<Vec<[f32; 3]>>`: one 8-corner box per pillar centre, half-width = `pillar.widthM / 2`, from the centre's y up to `y + pillar.heightM`. Pure, no physics. Add `#[cfg(test)] mod tests` in the same file (or a `subway_pillars_tests.rs` if you need it; list it in Files then).
4. `streaming_metro.rs`: chain `pillar_colliders` for every station into the `sets` iterator next to `station_colliders_open`. Nothing else in that file changes.
5. Do NOT change `is_no_collider_prop`, the blender model or the model pack.

## Tests (must pass)
- `pillar_colliders` count == `pillar_centres` count == 6 per station, and == the number of `PILLAR` entries that `station_pieces` returns for the same station (3 stations: 18 total).
- Each box is `widthM` wide and `heightM` tall (min and max over its 8 points), centred on its pillar centre, starting at the pillar's floor y.
- No pillar box overlaps the walk path line: for each `walk_path(st)` segment, the distance from the segment to each pillar centre is at least `widthM / 2 + 0.35` (`physics/src/mover.rs:33` capsule radius). Use the segment-to-point distance on XZ.
- The hall pillars sit at the hall floor y (`st.hall_floor_y`), the platform pillars at `st.platform_floor_y`.


## Picture check
- `flock /tmp/rotland-heavy.lock target/play/rotland --save-dir=/tmp/r47-saves --metro=subway_platform --shot=/tmp/r47-pics/02-platform.png` (after the models.pack copy and `cargo build --profile play`, see `tasks/R47-common.md`).
- Look at it: the 4 platform pillars are still visible in place, no pillar moved, nothing new floats or sinks.
- Stats (the run prints the stats JSON next to the shot): `playerOnFloor` true.

## Done when
Gate prints `GATE: PASS`. `## Worker notes` lists: the files changed, the `pillar` keys, the picture path, any `mod` line the lead must add (`world/src/metro/mod.rs`: `pub mod subway_pillars;`), and whether `subway_props.rs` is under 300 lines.

## Worker notes
- Changed: `data/subway.json` (new `pillar` object: `widthM` 1.0, `heightM` 3.32, with `_why`); `world/src/metro/subway.rs` (new `SubwayPillar` struct, field `pillar` on `SubwayLayout`, both sizes added to the positive-number check); `world/src/metro/subway_walk.rs` (new `pillar_centres` and `pillar_colliders`, plus an inline `pillar_tests` module); `world/src/metro/subway_props.rs` (the two pillar loops became one loop over `pillar_centres`; the old `PILLAR_OFFSET_M` const moved to `subway_walk.rs`); `rotland/src/streaming_metro.rs` (`pillar_colliders` chained into the sets).
- Deviation: no new `subway_pillars.rs` module. A new module needs a line in the shared `world/src/metro/mod.rs`, and the scope check reads the `Files:` line from the merge-base, so the code lives in `subway_walk.rs` (already a module, already in Files). No `mod` line is needed.
- Line counts: `subway_props.rs` 288 (under 300). `subway_walk.rs` 368 (over the soft 300; about 100 of those lines are the tests). The lead may move `pillar_tests` into its own file with a `mod` line if wanted.
- Shared lines: none. (I briefly added `pub mod subway_pillars;` to `world/src/metro/mod.rs` and reverted it with git checkout.)
- Quick gate: `QUICK: PASS` (clippy clean, 5 pillar tests pass, scope PASS, numbers PASS, unused PASS).
- DECISIONS: the 2026-11-28 tags on `PILLAR_OFFSET_M`, `HALL_PILLAR_X_M`, `PLATFORM_PILLAR_X_M` were moved as-is. The `pillar` values carry a Claude default 2026-11-29 (R47-02) `_why` in `data/subway.json`; the lead adds that row to `docs/DECISIONS.md`.
- Picture check: not run yet (needs the models.pack copy and `cargo build --profile play`).

## Gate report
- date: 2026-11-29
- base: main
- files changed (6): data/subway.json, rotland/src/streaming_metro.rs, tasks/R47-02-pillar-colliders.md, world/src/metro/subway_props.rs, world/src/metro/subway.rs, world/src/metro/subway_walk.rs
- tests passed: 1752
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
