# R46b-03: Tunnel layout (pure world data, pieces, colliders, wreck gap, service room, tests)

Wave 1, runs at the same time as 02 and 04. Read first: `tasks/R46b-common.md` (whole, esp. "What is true today" and Decisions 1-10). Style: `tasks/R46a-03-station-layout.md`.

Files: world/src/metro/tunnel.rs, world/src/metro/tunnel_path.rs, world/src/metro/tunnel_walk.rs, world/src/metro/tunnel_props.rs, world/src/metro/tunnel_tests.rs, world/src/metro/tunnel_walk_tests.rs, data/subway.json, tasks/R46b-03-tunnel-layout.md

Owns:
- `world/src/metro/tunnel.rs` (NEW, pure): the structs and functions in "Shared names" (common). Split into `tunnel_path.rs` if it passes ~250 lines.
- `world/src/metro/tunnel_walk.rs` (NEW, pure): `tunnel_colliders`, `tunnel_walk_path`.
- `world/src/metro/tunnel_props.rs` (NEW, pure): `tunnel_pieces` (the prop list, model names from `tasks/R46b-02-models.md`).
- `world/src/metro/tunnel_tests.rs`, `world/src/metro/tunnel_walk_tests.rs` (NEW, `#[cfg(test)]`; wired by the lead).
- `data/subway.json` (ONLY the new top-level `tunnels` object and the three `flagPoses` keys from R46b-01).

Not owned: `world/src/metro/mod.rs` (lead), the models (02), loot and zombies (04), the generator and streaming wiring (05), the dark rule (04). Do NOT change the R46a station numbers or the R46a functions (`subway.rs`, `subway_walk.rs`, `subway_props.rs`, `subway_cut.rs`).

## Geometry (Claude default 2026-11-28; numbers in `data/subway.json` `tunnels`, each with `_why`)
Keys: `boreWidthM` 6.0, `boreHeightM` 3.2, `pieceLengthM` 16, `mouthLeadM` 6.0 (straight run out of the platform end before any bend), `walkwayWidthM` 0.8, `walkwayRaiseM` 0.3, `railGaugeM` 1.435, `wreckLengthM` 10, `wreckWidthM` 2.8, `wreckTiltDeg` 12, `gapM` 0.9, `wreckFraction` 0.5, `doorFraction` 0.25, `doorWidthM` 1.0, `doorHeightM` 2.2, `roomLengthM` 6, `roomDepthM` 4, `roomHeightM` 2.8, `zombieFractions` [0.35, 0.65, 0.85], `signalEveryM` 48, `puddleCount` 3, `crateCounts` {service: 2, wreck: 2}, `tunnelWalkLimitS` 120, `pairs` [{id "centre_west", from "centre", to "west"}, {id "centre_east", from "centre", to "east"}]. Add `_why` to each block.

Also add to `flagPoses` (R46b-01 reads them): `tunnelDoorViewM` 4.0, `tunnelWreckViewM` 8.0, `tunnelPoseFraction` 0.35 (each with a `_why` line).

## Path (`tunnel.rs`)
- Mouth = the platform end of each station on the tunnel side, at the TRACK centre: station frame (x = +/-30, z = track centre = `platform_track_z + carWidthM/2`). `to_world` (`subway.rs:212`) gives world XZ. The open end is the one whose world point is nearer the partner's centre.
- Floor Y = the station's `platform_floor_y` (flat). Bore centre lateral position = the track centre.
- Centreline polyline (common Decision 3): mouth A, A + `mouthLeadM` along the platform axis, a single straight diagonal to B + `mouthLeadM`, then mouth B. That is two gentle bends (at A-lead and B-lead), each <= 20 deg. Write the bend angles in Worker notes.
- Expected shape (derived, verify in tests): centre-west has a 10.8 m sideways jog over ~196 m (bends of ~3 deg); centre-east has a 64 m sideways jog (bends of ~18 deg).
- `point_at_fraction(t, f)`: arc-length point on the centreline, floor Y.
- Lateral axis: perpendicular to the path direction in XZ. The WALKWAY side is the lateral side with the positive world z component (for an X-aligned tunnel: +Z).
- Walkway: lateral +2.2 .. +3.0 (from the centre line, 0.8 m wide, top at floor + 0.3). Rails at lateral -0.72 and +0.72. Track bed from -3.0 to +2.2 at floor level.

## Pieces (`tunnel_walk.rs`, `tunnel_props.rs`)
- The centreline is cut into pieces of `pieceLengthM` (last piece shorter). Each piece has its own colliders, so every collider set is inside one piece and the chunk of its centre is near it (`rotland/src/streaming_metro.rs:274-281` keeps each set by its centre chunk).
- Colliders per piece (convex sets, each at most 64 points): track bed floor, walkway (box, top at floor + 0.3), two side walls (height 3.2, thickness 0.3, outside the bore), ceiling (3.2 above floor, thickness 0.3). Walls and ceiling are split at each door and room opening. Each piece's colliders are convex boxes or wedges, no long boxes.
- Wreck: its collision is 3 tilted convex boxes (cab end, body, crushed end), tilt `wreckTiltDeg` about the long axis, leaning toward the far (non-walkway) wall. Occupies lateral -3.0 .. -0.2 (width 2.8 m); the walkway-side clear gap runs from lateral +2.1 to +3.0 (0.9 m). The gap must be clear over the full wreck length and over head height 1.8 m. Rubble side piles are visual only.
- Door: one opening in the far wall at fraction `doorFraction`, width `doorWidthM`, height `doorHeightM`. The room behind it (on the far side, outside the bore): floor (at floor Y), ceiling, 4 walls with the door gap. Room colliders are part of `tunnel_colliders`.
- Props (`tunnel_props.rs`, names from 02): `subway_tunnel_segment` and `subway_tunnel_track_segment` and `subway_tunnel_walkway_segment` per piece (origin rule from 02 Frames), `subway_tunnel_puddle` x `puddleCount` on the track bed, `subway_signal_light` every `signalEveryM`, `subway_tunnel_wall_lamp_dead` between the tube lamps where needed, `subway_wreck_car` at the wreck, `subway_rubble_side_pile` x2 at the wreck (both sides), `subway_crawl_gap` in the rubble on the far side of the wreck, `subway_service_room` and `subway_service_door` at the door.
- The walk path (`tunnel_walk_path`): from mouth A to mouth B, through the gap: a waypoint pair at the wreck (walkway side, lateral +2.6, 1.5 m before and after the wreck), so the walk never crosses the wreck. Points at floor Y.

## Walk check in pure code (needed for 06)
- `tunnel_walk_path(t)` consecutive points: slope <= 1.0 (flat floor, so ~0), and every point is inside the bore (|lateral| <= 3.0 and y = floor).
- No waypoint lies inside the wreck footprint (2D rotated test with the tilt ignored: use the tilt-free footprint, which is larger, so a pass is safe).

## Rules for the underground checks (for 04 and 05)
- `tunnel_contains_underground(t, p)`: p inside any piece's bore rect (lateral -3..+3, along the path) OR inside the room, AND `p.y < street_y - undergroundBelowM` where street_y = the station's `ground_y` (use the tunnel's `from` station's `ground_y`; store it in `SubwayTunnel` as `street_y`, add that field to the struct).
- `tunnel_at(tunnels, p)`: the tunnel whose bore contains p (None otherwise).

## Tests
`tunnel_tests.rs`:
- `subway_tunnels(&stations)` returns 2 tunnels with ids `centre_west` and `centre_east`; `from`/`to` match the data `pairs`.
- Each mouth is a real platform end (within 0.1 m of the station-frame platform end at track centre) and the open end is the one nearer the partner.
- Path length between 150 and 260 m; every bend <= 20 deg; every point's y = that station's `platform_floor_y`.
- Pieces: every piece <= `pieceLengthM` long; piece count = ceil(length / 16).
- `point_at_fraction(t, 0.5)` is within 0.5 m of the wreck centre.
- `tunnel_contains_underground`: true at a bore point below street; false at the same XZ on the street (y = ground_y); false 1 m beyond a mouth.
- The walkway lies on the +z side (lateral sign) of every piece of the centre-west tunnel.
- Door: on the far wall (lateral -3.0) at fraction 0.25; room door gap == `doorWidthM`.
- `subway.json` `tunnels` numbers match the constants above; each block has `_why`.

`tunnel_walk_tests.rs`:
- Every collider set has at most 64 points, is non-empty, and its centre lies within its piece (+ 2 m).
- The walkway-side clear width at the wreck is >= `gapM` (sample lateral from +2.1 to +3.0 at the wreck centre: the wreck box lateral edge is at +2.1 or less).
- `tunnel_walk_path` never enters a wreck footprint and every point is inside the bore; consecutive points slope <= 1.0 deg.
- The floor is continuous: each piece's floor set starts where the previous piece's floor ends (within 0.05 m).
- Counts: per tunnel exactly 1 wreck (3 convex boxes), 1 door, 1 room.

## Number tags
Rust: `// data: subway.json tunnels.<key>` (or `flagPoses.<key>`). Any constant not in JSON: `// new: DECISIONS 2026-11-28`. JSON: a `_why` line in every block.

## Done when
Pure tests pass; `tools/gate.sh --task tasks/R46b-03-tunnel-layout.md` ends `GATE: PASS`. Fill `## Worker notes` with:
- Files changed; the `mod` / `pub mod` lines for the lead (`world/src/metro/mod.rs`: `pub mod tunnel; pub mod tunnel_walk; pub mod tunnel_props;` and the three `#[cfg(test)]` test mods).
- The exact `SubwayTunnel`, `TunnelDoor`, `TunnelWreck` field names as merged (04 and 05 use them).
- The bend count and angles per tunnel, the open end chosen per station, and the walkway side per tunnel.
- Open questions (write, do not guess).

## Worker notes

**Result:** clippy PASS, all 1710 workspace tests PASS (including the 14 new tunnel tests), numbers PASS, unused PASS. The gate's last line is `GATE: FAIL (checks)` for ONE reason only: scope. See "Scope" below; it is expected and needs the lead.

**Files (new or changed):** `data/subway.json` (new `tunnels` block; three `flagPoses` keys `tunnelDoorViewM` 4.0, `tunnelWreckViewM` 8.0, `tunnelPoseFraction` 0.35 + `tunnelPoseWhy`), `world/src/metro/tunnel.rs` (structs, data loader, `subway_tunnels`, queries), `world/src/metro/tunnel_path.rs` (NEW split file: runs, frames, mouths, centreline), `world/src/metro/tunnel_walk.rs` (colliders, walk path, wreck, room), `world/src/metro/tunnel_props.rs` (prop list), `world/src/metro/tunnel_tests.rs`, `world/src/metro/tunnel_walk_tests.rs`.

**Shared lines for the lead (`world/src/metro/mod.rs`).** Add these (I added them for the gate and reverted them; `git status` shows mod.rs clean):
```
pub mod tunnel;
pub mod tunnel_path;
pub mod tunnel_walk;
pub mod tunnel_props;
#[cfg(test)]
mod tunnel_tests;
#[cfg(test)]
mod tunnel_walk_tests;
```
Put the four `pub mod` lines after `pub mod subway_props;`. `tunnel_tests` exposes `pub(crate) fn built()`, which the walk tests use.

**Scope.** The gate reads the `Files:` line as committed on `main`, so it cannot see the new `tunnel_path.rs` (the split was allowed by the task). The lead must add `world/src/metro/tunnel_path.rs` to the `Files:` line of `tasks/R46b-03-tunnel-layout.md` on main, and add the mod lines above. Folding it back in would make `tunnel.rs` or `tunnel_walk.rs` about 400 lines, so I did not.

**Exact names as merged (04 and 05 use these).**
- `SubwayTunnel { id, from, to, centreline: Vec<Vec3>, bore_width_m, bore_height_m, walkway_side_z (always 1.0), doors: Vec<TunnelDoor>, wreck: TunnelWreck, room_centre: Vec3 (floor point), street_y, data: TunnelLayout, subway: SubwayLayout }`. Extra fields beyond the common: `data` and `subway` (the numbers the tunnel was built with).
- `TunnelDoor { at: Vec3 (floor point at the opening centre), yaw }`.
- `TunnelWreck { centre: Vec3 (on the centreline at fraction 0.5), yaw, length_m, tilt_deg, gap_m }`. `gap_m` is the required minimum (`gapM` 0.9), not the measured width (use `walkway_clear_m`).
- `subway_tunnels(&stations) -> Vec<SubwayTunnel>`, `tunnel_contains_underground(&t, p)`, `tunnel_at(&tunnels, p)`, `point_at_fraction(&t, f)`.
- Extra pub helpers: `default_tunnels()`, `TunnelLayout`, `tunnel_length_m`, `piece_count`, `piece_span(&t, k)`.
- `tunnel_walk::tunnel_colliders(&t)` (all sets), `tunnel_walk::tunnel_walk_path(&t)`. Also `piece_colliders`, `bore_colliders`, `room_colliders`, `wreck_colliders`, `walkway_clear_m`.
- `tunnel_props::tunnel_pieces(&t) -> Vec<(&'static str, Vec3, f32)>`.
- Underground rule: `p.y < street_y - undergroundBelowM` AND (inside the bore OR inside the room). `tunnel_at` checks the bore only.

**Mouths found.** The mouth is the platform end at the track centre, on the side nearest the partner. Each mouth is proven within 0.1 m by `each_mouth_is_the_platform_end_nearest_the_partner`. Centre uses both its ends (`centre_uses_both_ends_for_its_two_tunnels`). West and east each use the end facing centre. I did not print exact coordinates.

**Path shape (deviation from the common's "one straight diagonal").** The station grid is turned by the site yaw (`layout.site.yaw`, which varies per seed), but the platform axes snap to quarter turns. At site yaw 0.3 rad (the test fixture) the straight diagonal bends 26.2 degrees at the centre-west mouth. At 0.6 rad it bends 21 degrees. So: if the straight diagonal bends at most `maxBendDeg` (20), the path is `[mouth A, A+lead, B+lead, mouth B]`. Otherwise the run between the lead-outs is a cubic S-curve cut into `curveSamples` (24) straight pieces. Both cases are proven: `path_is_long_gentle_and_flat`, `bends_hold_for_other_site_yaws` (yaw 0.0 and 0.6, plus the fixture). Walk path, pieces, wreck and room all work on the polyline, so they are unchanged. Props use one chord yaw per 16 m piece, so a piece that spans a bend is slightly off (visual only).

**Wreck and gap.** As the common says, the wreck body spans lateral -3.0..-0.2. The walkway-side clear width is therefore about 2.9 m, not 0.9 m (`walkway_clear_m`, test `walkway_side_gap_at_the_wreck_is_wide_enough`). The 0.9 m minimum is met, but the spot is not a squeeze. Owner or lead to decide whether to widen the wreck body to +2.1 for a real squeeze.

**Walk route.** Points beside the wreck are on the walkway centre (lateral 2.6), 1.5 m past each wreck end, at FLOOR height as the spec says. The walkway top is floor + 0.3, so the walker is inside the raised walkway box at those two points. The mover's 0.35 m step should lift it; the walk test (06) must confirm this.

**Models and yaw (for 02 and 05).** Props use the Godot yaw convention (`yaw_for_dir`, `atan2(-tz, tx)`), so model +X runs along the tunnel and model +Z should be the walkway side. The 02 frame says Blender +Y is the walkway side. Blender Y becomes glTF -Z on export, so the walkway would land on the wrong side. Check this in the 05 preview.

**Open questions and risks for 05 (not done here).**
- `subway_walk.rs` `station_colliders` puts a rubble plug at BOTH platform ends (`RUBBLE_DEPTH_M`). The open end of each station must lose its plug, or the tunnels are blocked. This is outside 03.
- Shell end walls in `subway_props.rs` (`shell_pieces`) were not checked for gaps at the open ends.
- No `subway_tunnel_wall_lamp_dead` is placed: the tube model has its own lamps. Confirm.
- `subway_crawl_gap` is visual only (no collider), placed at 9 m past the wreck centre, lateral -1.8.
- `subway_rubble_side_pile` spots are fixed offsets from the wreck (`RUBBLE_AT`).
- Colliders are split at bends with a 1 m overlap. Each piece's sets stay inside its span (test `every_set_is_small_and_inside_its_piece`).
- A room that crosses a bend is built per run (test passes).
- DECISIONS rows needed (lead owns the file): the S-curve fallback (bend limit 20, 24 samples), the wreck clear-width result, and `tunnels` `maxBendDeg` / `curveSamples`.

**Numbers.** Every new number in Rust carries a `// data:` or `// new: DECISIONS 2026-11-28` tag (the gate's numbers check PASSES with 15 checked). JSON `tunnels` has one `_why` plus `curveWhy`.

## Gate report
- date: 2026-11-28
- base: main
- files changed (9): data/subway.json, tasks/R46b-03-tunnel-layout.md, world/src/metro/mod.rs, world/src/metro/tunnel_path.rs, world/src/metro/tunnel_props.rs, world/src/metro/tunnel.rs, world/src/metro/tunnel_tests.rs, world/src/metro/tunnel_walk.rs, world/src/metro/tunnel_walk_tests.rs
- tests passed: 1710
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
