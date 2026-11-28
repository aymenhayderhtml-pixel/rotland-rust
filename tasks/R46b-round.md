# R46b round: New Halden subway tunnels (2 tunnels, service rooms, wrecks, tunnel zombies, dark). Lead file for the gate

Files: world/*, game/tests/*, rotland/*, rotland_ui/*, data/*, tools/blender/*, tools/README_TOOLS.md, assets/models/*, assets/models.pack, docs/WORLD.md, tasks/R46b-*
Rules: `tasks/LEAD.md` + `tasks/R46b-common.md` (what is true today, decisions, "Shared names": follow them EXACTLY). Style: `tasks/R46a-round.md`.

## Phase 0 (lead)
- Read `docs/STATUS.md` (R46a leftovers) and check: `--metro=subway_platform --cam-yaw=0` and `--cam-yaw=90` (is the white patch from R46a still there after 921137c?). If still there, fix it first in its own commit (the STATUS said Opus; a Sonnet lead may take it if the cause is a one-liner).
- Bake the current models once in the worktree: `cargo run --release -p baker` (under the flock). `assets/models.pack` is not in git.
- FPS before (metro ONLY): `tools/perf_scenes.sh --set metro --seconds 20 --bin target/play/rotland --out /tmp/r46b/perf_before.txt` on main.

## Tasks (6)
| Task | What | Run |
|---|---|---|
| `R46b-02-models.md` | Blender: tube, track, walkway, puddle, service door + room, wreck car, signal, rubble side pile, crawl gap, dead wall lamp; the train car inside colour fix; `R46B BUILD OK` | 1st wave, at once |
| `R46b-03-tunnel-layout.md` | `world/src/metro/tunnel*.rs`, `data/subway.json` `tunnels`, the path, pieces, colliders, wreck gap, room, tests | 1st wave, at once |
| `R46b-04-zombies-loot.md` | `tunnel_loot.rs`, `tunnel_zombies.rs`, `underground_in_subway`, loot tables, 6 POI entries | 1st wave; its gate waits for 03 merged |
| `R46b-01-flags-labels.md` | flags `tunnel`, `tunnel_door`, `tunnel_wreck`, `tunnel_dark`; dashed tunnel lines on the map | 2nd wave, after 03 merged (may run with 04) |
| `R46b-05-wiring.md` | open mouths (no rubble, shell gap), tunnel colliders + props + crates per chunk, dark and hint, stat `subwayTunnel`, tunnel zombie sites, ground_height fixes | 3rd wave, after 01-04 merged and one build |
| `R46b-06-docs-walk-checks.md` | tunnel walk test (`subway_tunnel_walk.rs`), docs, tool lines; then the checks (run by the lead) | 4th wave, after 05 merged |

Start 02 + 03 first. When 03 is merged and pushed, start 04 and 01 (02 keeps running). The lead merges 03 first (pure data plus tests), then runs 01's and 04's gates. Each helper writes its `mod` / `pub mod` lines into Worker notes; the lead adds them to shared files (`R46b-common.md` "File ownership": `world/src/metro/mod.rs`, `rotland/src/main.rs`, `rotland/src/app/mod.rs`, `rotland/src/app/state.rs`, `game/tests/all/main.rs`).

## After each merge (lead)
- Read each task's Worker notes. Check the premises in `R46b-common.md` still hold (tunnel floor = platform floor, bore 6 m, open ends from the yaw, ground_height callers).
- Run ONE `cargo build`, `cargo test`, `cargo clippy --all-targets` under the flock after the last wave, not after each task.
- Stale build after merging helper worktrees: `touch` the changed file and rebuild (R43.5 lesson).

## Checks after the gate (lead; full list in `R46b-06-docs-walk-checks.md` "Part 3")
- Pictures, one per flag (`tunnel`, `tunnel_door`, `tunnel_wreck`, `tunnel_dark`), the map lines, and the train interior (`subway_train`). Look at every picture.
- Walk centre -> west and centre -> east through the tunnels: `cargo test subway_tunnel_walk` (headless, the test is the walk).
- Dark: stats `underground` true and `subwayTunnel` set in `tunnel_dark`; both false/null on the street.
- Old save: `cargo test pre_r46a_save`.
- FPS (metro only, average): `tools/perf_scenes.sh --set metro --seconds 20 --bin target/play/rotland --out /tmp/r46b/perf_after.txt`. Pass = **average at least 20**. The 1% low is information only.
- Tests: `cargo test` passes; count above R46a's 1691.
- Golden: `world/tests/golden.rs` unchanged and green.
- Nothing floats or sinks; ground stays green.

## RISKS the lead must check (scout, 2026-11-28; facts in `R46b-common.md`)
1. **Tunnel jog from the yaw.** West (yaw 180) puts its track on the other side of the centre track: a 10.8 m sideways jog (`world/src/metro/subway.rs:212` `to_world`, `:319-321` `platform_track_z`). East is one block (64 m) off, so its diagonal is about 18 deg per bend. Derived, not measured: 03's tests must prove the mouth positions.
2. **Long colliders and streaming.** Station colliders are kept by the chunk of their centre (`rotland/src/streaming_metro.rs:50-55`, `set_chunk` `:274-281`). Chunks are 64 m, LOAD_RADIUS 3 / UNLOAD_RADIUS 4 (`rotland/src/streaming.rs:21-22`). Pieces are 16 m: if a piece is lost under the player, the walk fails in the game but not in the test.
3. **`ground_height` snaps to the street inside tunnels** (`physics/src/world.rs:322`, the top surface). R46a fixed `spawning.rs:27`, `play_metro.rs:54-56`. Still open after R46a: `app/frame_actors.rs:74`, `app/stats.rs:57`, `rescue_play.rs:156`, `stadium_horde_play.rs:153,173`, `safe_house_travel.rs:40`. Tunnel actors must keep their floor Y.
4. **Flow fields are 2D, lowest floor per cell** (`game_zombie/src/flowfield_scan.rs:18` `BELOW_TERRAIN`, `:105` raycast UP). Tunnel floors are found before the street, so the street above a tunnel gets the tunnel floor in the field. Chase inside a tunnel is NOT proven (R46a risk 3 stands). A chasing zombie that stops at a shaft or tunnel mouth is a finding for R46c, not a blocker.
5. **Wreck gap versus the capsule.** Capsule radius 0.35 m (`physics/src/mover.rs:33`), step 0.35 m (`mover.rs:24-25`). The gap is 0.9 m at the walkway side and must stay clear at head height (1.8 m). A 12 deg tilt moves the car's top edge toward the walkway: check the gap at the top, not only at the floor.
6. **Golden test** (`world/tests/golden.rs`): tunnel props and colliders change chunks along the path. If it fails, do NOT edit the golden file; report the chunk and whether the tunnel can move (lead decides).
7. **Performance.** Tunnel props are underground but still draw within LOAD_RADIUS (3 chunks). The flow field has `CACHE_LIMIT` 650 000 cells (`flowfield_scan.rs`); a tunnel adds raycast cells under the streets. The metro average (>= 20) is the gate.
8. **Ceilings are the only thing between the bore and the ground.** The ground is a top surface only (`physics/src/world.rs:75-90`). If a tunnel ceiling collider is missing, the mover can stand under the street's ground trimesh or fall into the void. Check that each piece has a ceiling set (03 test).
9. **Ghost wall at the open mouth.** The R46a shell (`world/src/metro/subway_props.rs:171` `shell_pieces`) and the platform end colliders (`subway_walk.rs:93-96`) close the mouths today. 05 must open the mouth at the open end (walls, rubble collider) or the walk test fails at the mouth.
10. **Train car interior** (`tools/blender/subway/subway_train.py:39-45`): the walls are one colour. The fix (02) must be seen in `subway_train` and `tunnel_door`.
11. **POI cap.** Tunnel groups use `ignorePoiCap` (as R46a-07). Six more sleeping groups can add zombies when woken; `hard_cap` 60 (`data/spawning.json`) still applies. Watch the zombie count in `tunnel`.
12. **White patch (R46a leftover).** STATUS lists it open. 921137c (R46a-07 pass 2) added track-side slabs, which may have been the cause. Check it in Phase 0 before the round, not after.

## Owner questions (Claude defaults, owner may change: write them in the summary, do not ask mid-round)
- Tunnel lines on the map from the start (default yes). Or hidden until the player has walked the tunnel?
- Flashlight on by itself in tunnels (default no, same as stations: the F key is the only light).
- Crawlers in the tunnel groups (default no: the POI crawler look is not checked).
- Tunnels: 2 (centre-west, centre-east). The far ends of west and east stay closed with rubble (default).
- The wreck blocks the track; the squeeze gap is 0.9 m on the walkway side (default).

## Lead notes
(filled by the lead during the round)

## Gate report
(filled by the gate)
