# R46b-05: Wiring the tunnels into the game (chunks, open mouths, colliders, zombies, loot, dark, stats)

Wave 2, runs AFTER 01-04 are merged and the lead has run one build. Read first: `tasks/R46b-common.md` (whole), the Worker notes of 01-04, and `tasks/R46a-05-wiring.md` (the pattern). Style: `tasks/R46a-05-wiring.md`.

Files: world/src/metro/subway_tests.rs, world/src/metro/tunnel.rs, world/src/metro/tunnel_loot.rs, world/src/metro/tunnel_path.rs, world/src/metro/tunnel_zombies.rs, world/src/metro/tunnel_zombies_tests.rs, rotland/src/light_underground.rs, rotland/src/light_underground_tests.rs, world/src/metro/tunnel_walk.rs, world/src/metro/tunnel_walk_tests.rs, world/src/metro/tunnel_props.rs, data/subway.json, world/src/generator_contents.rs, world/src/metro/subway_props.rs, world/src/metro/subway_walk.rs, world/src/metro/tunnel_chunks.rs, rotland/src/streaming_metro.rs, rotland/src/metro_subway.rs, rotland/src/app/render_frame.rs, rotland/src/app/stats.rs, rotland/src/app/frame_sim_zombies.rs, rotland/src/zombies/spawning.rs, rotland/src/play_metro.rs, rotland/src/app/frame_actors.rs, tasks/R46b-05-wiring.md

Owns:
- `world/src/generator_contents.rs`: ONLY new calls next to the R46a subway lines (`:95-100`, `:163`, `:396-400`): tunnel props per chunk (`tunnel_pieces`, placed in the chunk of their position) and tunnel crates (`tunnel_loot`, kept by the chunk of their position, same filter as the R46a crates).
- `world/src/metro/subway_walk.rs`: ONLY `station_colliders` at the platform ends (`:93-96`): leave the rubble box out at an OPEN end. Add `pub fn station_colliders_open(st, open_ends: [bool; 2])`; `station_colliders(st)` keeps its signature and calls it with `[false, false]`. The open end is the end whose world point is nearest its partner station (`tunnel.rs` mouth rule, 03).
- `world/src/metro/subway_props.rs`: ONLY the shell end walls (`shell_pieces`, `:171`): no wall or ceiling piece in the mouth gap (the open end, 4 m wide, track side), and the rubble plug is NOT placed (it is not placed today). Keep the file under 300 lines (if it passes, move the shell into `subway_shell.rs` and say so).
- `rotland/src/streaming_metro.rs`: tunnel colliders (`tunnel_colliders(t)`), each set kept by its centre chunk (`set_chunk` `:274-281`), added with `add_static_tagged_deferred` and `SUBWAY_TAG` (`:271`), next to the station loop (`:50-56`). Add the tunnel prop prefixes to `is_no_collider_prop` (`:284`): `subway_tunnel_segment`, `subway_tunnel_track_segment`, `subway_tunnel_walkway_segment`, `subway_tunnel_puddle`, `subway_signal_light`, `subway_tunnel_wall_lamp_dead`, `subway_rubble_side_pile`, `subway_crawl_gap`, `subway_service_room`, `subway_service_door`, `subway_wreck_car`.
- `rotland/src/metro_subway.rs` (glue): the tunnel list (`subway_tunnels(&stations)`, built once with the stations), `tunnel_at` for the stat, `underground` now via `underground_in_subway` (04). Keep `hint_due` as it is (a station-to-tunnel walk does not show the hint again: the descent is one).
- `rotland/src/app/render_frame.rs`: no new code (the hook reads `play.subway.underground`, `:276-285`). Check the value includes tunnels.
- `rotland/src/app/stats.rs` (ONLY one new key next to `:219-221`): `subwayTunnel` (string or null) from `tunnel_at`.
- `rotland/src/app/frame_sim_zombies.rs` (ONLY the R46a-07 block at `:270-280`): add the tunnel groups (`tunnel_zombie_groups` for each tunnel) after the station groups, same `PoiZombieSite::new` shape.
- `rotland/src/zombies/spawning.rs` (ONLY `:137` and the `spawn_y` call at `:142`): the underground test uses `underground_in_subway` if the caller has the tunnels (pass a `&[SubwayTunnel]` slice in, or the bool from `metro_subway`). Keep `spawn_y` (`:23-28`) as it is.
- `rotland/src/play_metro.rs` (ONLY `metro_spawn_ground`, `:54-56`): use `underground_in_subway` with the tunnels.
- `rotland/src/app/frame_actors.rs` (ONLY if a companion or follower can be inside a tunnel: check `:74` where `ground_height` is used; if it is the follower path, keep the underground Y as the other callers do; else leave it and say so).

Not owned: the pure logic (03, 04), the models (02), the flags (01), the lead's shared files (`world/src/metro/mod.rs`, `rotland/src/main.rs`, `rotland/src/app/state.rs`), docs (06).

## Part 1: open mouths (the terrain is NOT cut; the walls and rubble are)
- The tunnel bore starts at the open platform end. Nothing above it is cut: the ground above a tunnel stays (the tunnel is 8 m below flat ground). Do NOT add any shaft or terrain cut for tunnels. The R46a cut (`subway_cut.rs`) is unchanged.
- Check: the centre station's two platform ends and each partner's open end have no rubble collider; the far ends keep it.

## Part 2: props and loot per chunk
- `generator_contents.rs`: tunnel pieces from `tunnel_pieces(t)` go into the chunk of their position (same rule as `subway_props_in_chunk`). Tunnel crates from `tunnel_loot(t)` use the same chunk filter as the R46a crates (`:396-400`).
- Test (in `world/src/metro/subway_props.rs` test home, or `tunnel_chunks.rs` if made): the number of tunnel props summed over all chunks along a tunnel equals the number from `tunnel_pieces`; no prop is in two chunks.

## Part 3: colliders
- Walkable and solid colliders are `tunnel_colliders(t)` (03), each set added by its centre chunk, tagged `SUBWAY_TAG`.
- Test: a set is added once (not per frame): the chunk loop adds a set only when `set_chunk(set) == b.coord` (same rule as R46a).

## Part 4: ground_height snaps (the underground trap)
- Every underground actor keeps its floor Y: spawns (`spawning.rs`), the metro spawn ground (`play_metro.rs:54-56`), any follower or companion (`frame_actors.rs:74` if it applies). `ground_height` returns the TOP surface, so inside a tunnel it returns the street. Check `rotland/src/rescue_play.rs:156` and `stadium_horde_play.rs:153,173` too: they are surface-only, leave them and say so.
- Test (`rotland/src/metro_subway_tests.rs`, append): `underground_in_subway` for a tunnel point is true; the R46a station cases stay true.

## Part 5: dark hint, underground flag, stats
- `metro_subway.rs`: `underground` = `underground_in_subway(stations, tunnels, player)`. `station_id` stays the station id (None in a tunnel). New `tunnel_id` = `tunnel_at(...)` id, None on the street.
- Hint: unchanged text (`data/subway_dark.json` `hintText`), once per descent (`hint_due`).
- Stats: `subwayTunnel` (string or null). Test: `--metro=tunnel_dark --hour=23 --frames=120 --stats=/tmp/r46b/dark.json` shows `underground` true and `subwayTunnel` `centre_west` (checked by the lead, not by you).

## Part 6: zombies
- `frame_sim_zombies.rs`: 3 groups per tunnel pushed with the station groups (the same `PoiZombieSite::new(id, id, pos, yaw, offsets)` call). The manager's wake rule (`manager.rs:160-167`) is unchanged.
- Test: `tunnel_zombie_groups` count = 6 for the default city (2 tunnels x 3).

## Part 7: lead findings after 03 merged (do these too)
1. **Wreck must be a squeeze.** 03 measured the walkway-side clear width beside the wreck at about 2.9 m (`tunnel_walk::walkway_clear_m`), so it is not a squeeze. Move the wreck body (collider AND the `subway_wreck_car` prop together) toward the walkway so the clear width is 1.0 m (keep `gapM` 0.9 as the minimum). Put the lateral offset in `data/subway.json` `tunnels` (new key + `_why`), not in Rust. Update 03's test `walkway_side_gap_at_the_wreck_is_wide_enough` to check 0.9 <= width <= 1.2.
2. **Walkway side.** 03 places props with model +Z = walkway side; 02 built the walkway on Blender +Y, which exports as glTF -Z. In your picture of `--metro=tunnel`, the raised walkway model must sit on top of the walkway collider. If it is on the wrong side, turn the walkway/tube props 180 degrees in `tunnel_props.rs` (not in Blender), and say so.
3. **Mouths.** Remove the rubble plug collider AND the rubble prop at each station end that has a tunnel (`subway_walk.rs` `station_colliders`, `RUBBLE_DEPTH_M`; the rubble props in `subway_props.rs`), keep both at the ends without a tunnel. Open the shell end wall there (`subway_props.rs` `shell_pieces`) so no wall blocks the mouth. Check the walk from platform into the tunnel in a picture from the platform looking down the track.
4. **Walk route at the wreck** goes over the raised walkway (floor + 0.3, step limit 0.35). Fine if the 06 walk test passes; if not, add a small ramp collider at each walkway end.

5. **From 04:** tunnel zombie spawn offsets are in the tunnel frame (x along the path, z across), so rotate them into world space the same way the station groups are rotated. Call `underground_in_subway` (light_underground.rs) for the dark rule and remove its `#[allow(dead_code)]`.
6. **From 01:** the four `--metro=tunnel*` flags already exist (`rotland/src/app/metro_flags_r46b.rs`); use them for your pictures (`tunnel`, `tunnel_door`, `tunnel_wreck`, `tunnel_dark`) plus `--metro=subway_platform --yaw=<angle down the track>` for the mouth. Before your work the player falls (no tunnel floor yet): after it, `playerOnFloor` must be true in all four.

## Numbers and tags
- Every Rust number: `// data: subway.json tunnels.<key>` or `// new: DECISIONS 2026-11-28`. The stat key needs no number.

## Shared lines the lead adds (write them in Worker notes)
- `world/src/metro/mod.rs`: `pub mod tunnel_chunks;` if you add that file, plus any `pub mod` for 03/04 files not yet added.
- `rotland/src/app/state.rs`: `PlaySide.subway` already exists (R46a). Add nothing unless you add a field; if you add `tunnels` to `SubwayState`, no state change is needed (it is inside `metro_subway.rs`).
- No `main.rs` line expected.

## Checks you do yourself (once, under the flock)
- `cargo build` and `cargo test` pass; the test count is above the R46a count (1691). Say the count.
- Do NOT take pictures or run the walk test here: task 06 does.

## Done when
`tools/gate.sh --task tasks/R46b-05-wiring.md` ends `GATE: PASS`. Fill `## Worker notes` with: files changed, the lines the lead must add, new runtime fields, what changed in `subway_walk.rs` and `subway_props.rs` (open-end rule), and the `frame_actors.rs` decision.

## Worker notes

## Gate report
