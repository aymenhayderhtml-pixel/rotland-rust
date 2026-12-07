# V201: Split `rotland/src/app/render_frame.rs`

Pure move refactor for v2.0.1 with no behaviour, order, or number changes. Parent `rotland/src/app/mod.rs` was not modified.

## Files and line counts

- Hub: `rotland/src/app/render_frame.rs` — 137 lines (was 625)
- New submodules in `rotland/src/app/render_frame/`:
  - `setup.rs` — 60 lines (graphics apply, ragdoll quality, bench/pose, hot-reload, free-fly camera, chunk streaming, beds/parts)
  - `world_props.rs` — 126 lines (skyline update, terrain `DrawItem`s, bone 0 reset, ground detail, gunsmith bench/scenery, `collect_placed`, `build_batches`)
  - `lighting.rs` — 150 lines (camera kick, flashlight, weather/wind/wetness, biome fog, metro haze, height fog lift, subway dark, skyline items, headlights, flashes, small lamps)
  - `debug_views.rs` — 50 lines (F1 zombie views, mega-herd routes, nav debug snapshot)
  - `player_pose.rs` — 290 lines (driven car, boat rower, horse rider, on-foot/first-person pose and weapon/attachment/backpack batches)
  - `actors_pose.rs` — 102 lines (camp NPCs, rescue survivors, shopkeepers, zombies + `GoreDraws`, wildlife, dogs, horses, teammates)
  - `vfx_batches.rs` — 101 lines (campfires, burning flames, car emissives/smoke, floodlight glow, gun/explosion flashes, blood splats, bullet holes, puddles/footprints/fire char, gore, metro life)
  - `passes.rs` — 86 lines (`renderer.draw`, boat lids, sky/water/weather, GPU particles, post tonemap, `drop(items)`, `recycle_batches`)

## How borrows were solved

1. **`render.renderer` (`renderer`) and `world.streamer` (`streamer`)**: After the early `let (Some(renderer), Some(streamer)) = (render.renderer.as_mut(), world.streamer.as_ref()) else { ... };`, `render` cannot be passed as `&RenderState`/`&mut RenderState`, and `world` cannot be passed as `&mut WorldState` while `world.physics` is mutably borrowed. Each phase takes split-borrowed fields (via small context structs `WorldPropsCtx`, `LightingCtx`, `OnFootCtx`, `ActorsPoseCtx`, `VfxCtx`, `DrawPassesCtx`) instead of whole `&mut RenderState` or `&mut WorldState`.
2. **`placed` / `PropLibrary::batches<'a>` lifetime `'a`**: `batches<'a>(&'a self, placed: impl Iterator<Item = &'a Placed>, ...)` ties `main` and `shadow` (`Vec<SkinnedBatch<'a>>`) to `render.library`, `streamer`, `beds`, `play.play`, `session.bench`, `actors.gunsmith_world`, and `render.ground_detail` until `recycle_batches(main, shadow)`. Therefore:
   - `LightingCtx<'items, 'a>` keeps `play_metro: Option<&'items MetroPlay>` on the `items` lifetime and splits `&mut play.subway` and `&mut play.hint_text` from `play.play` (borrowed by `placed`).
   - `player_pose.rs` takes `&'a mut actors.player_visual` only inside the active branch (`pose_car`, `pose_rower`, `pose_rider`, `pose_on_foot`) after `rower_seat` / `rider_seat` / `upper_clip` release their temporary `&ActorsState` / `&PlaySide` borrows.
   - Because `PoseWorld` keeps `actors.player_visual` mutably borrowed for `'a`, `ActorsPoseCtx` and `DrawPassesCtx` take split fields of `ActorsState` (excluding `player_visual`) rather than `&ActorsState`.
   - `VfxCtx<'a, 'b>` separates the `'a` batch-borrowed fields (`play_state: Option<&'a PlayState>`, `campfire_meshes`, `car_emissives`, `gun_feel`, `explosion_view`, `blood_splat`, `hole_fx`, `wet`, `gore_view`, `metro_life`) from short-lived `'b` borrows (`play: &'b PlaySide`), so `&mut play.weather` remains free for `passes::draw_passes`.
   - `passes::draw_passes` takes `renderer: &mut LitRenderer`, `items`, `main`, and `shadow` by value (dropping `items` and calling `recycle_batches(main, shadow)` before returning), releasing `render.renderer`, `streamer`, `beds`, and `session.bench` for the final `bench.step_frame` and `render.scratch_beds = beds`.

## Gate result

Ran `tools/gate.sh` (full run, no `--quick`):
- `clippy: PASS`
- `test: PASS (3261 passed)`
- `scope: SKIP (no task Files: line)`
- `numbers: PASS (0 checked)`
- `unused: PASS`
- `GATE: PASS`
