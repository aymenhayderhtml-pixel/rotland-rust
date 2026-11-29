# R49-06a: boats in the world (placed at the docks, moving, saved, drawn, zombies wade)

Wave 2 (start after wave 1 is merged and the lead has added the wave-1 lines). Read first: `tasks/R49-common.md`. This is the first half of the wiring; `R49-06b` (the rider) starts after this one is merged.

Test: boat_world

Files: world/src/lake/place.rs, world/src/lake/tests.rs, rotland/src/boat_world.rs, rotland/src/boat_save.rs, rotland/src/app/frame_boats.rs, rotland/src/app/frame_sim.rs, rotland/src/app/state.rs, rotland/src/app/save_load.rs, rotland/src/app/start_world.rs, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/boats.rs, rotland/src/zombies/mod.rs, rotland/src/app/frame_sim_zombies.rs, game_zombie/src/zombie/steering.rs, game_zombie/src/zombie/brain.rs, rotland_ui/src/map_ui/draw_lake.rs, rotland/src/app/minimap_draw.rs, tasks/R49-06a-boat-world.md

## Goal
Boats exist. They sit at the lake docks, float, move when given controls (controls are 0 for now: nobody rides yet), are saved where they are, are drawn with their real model, show on the big map and the minimap, and zombies stop at the knee-deep line. The player cannot ride yet (that is 06b). Boats do not make noise.

## Do
1. `world/src/lake/place.rs`: delete the moored `rowboat` block (about lines 76-82, the `let boat_pos = ...` part; keep the buoy, the docks and `rowboat_flipped`). The boat is now a dynamic object, not a chunk prop. `world/src/lake/tests.rs` (`:636-709`): the test that finds `rowboat` must now assert that NO `rowboat` prop is placed at the docks. Keep the buoy test.
2. `rotland/src/boat_world.rs` (new): `pub struct BoatWorld { pub boats: Vec<game_player::boats::Boat>, cfg: BoatConfig }`. `BoatWorld::new(lake, save_value: Option<&Value>, cfg)` uses `game_player::boats::save::restore`. `pub fn step(&mut self, dt, lake, controls: &[(usize, BoatControls)])` calls `boats::motion::step` for each boat (default controls zero). `pub fn instances(&self, lake) -> Vec<BoatDraw>` gives the position (y from `float_y`) and the yaw for each boat, for the renderer. Keep it under 150 lines.
3. `rotland/src/boat_save.rs` (new): `pub fn to_extra(world: &BoatWorld) -> Value` and the load path, using `game_player::boats::save`. Key `"boats"`.
4. `rotland/src/app/state.rs`: add ONE field `pub boats: Option<crate::boat_world::BoatWorld>` to `ActorsState` (you are the only task allowed to add it).
5. `rotland/src/app/start_world.rs`: after the cars load (`:218`), create the `BoatWorld` from `file.systems.extra.get("boats")` (missing = dock spots). On a new game call with `None`. Find the place where the lake is available (`world.world_gen.lake()`).
6. `rotland/src/app/save_load.rs` (`:49-56` pattern): insert `"boats"` when there is a `BoatWorld`.
7. `rotland/src/app/frame_boats.rs` (new) and one call line in `rotland/src/app/frame_sim.rs`: each frame, step the boats with zero controls and `dt`. Skip when there is no lake (`world.world_gen.lake()` is None).
8. Draw: `rotland/src/app/render_frame/boats.rs` (new child file) draws each boat with the `rowing_boat` model (baked by R49-03) at `BoatWorld::instances`. Copy how the car is drawn: `rotland/src/app/render_frame/cars.rs` (the pattern: instances, `main.push`, shadow). Add `mod boats;` to `render_frame.rs` (the only line you add there) and one call.
9. Zombies wade (hook R49-05): 
   - `game_zombie/src/zombie/brain.rs`: add `pub water_depth: Option<&'a dyn Fn(Vec3) -> f32>` to `BrainInput` (the struct is at `:26`), default `None` in `BrainInput::new`. None keeps today's behaviour.
   - `game_zombie/src/zombie/steering.rs`: in `choose_direction` (`:157`), a candidate step is refused when `water_depth` says the cell is deeper than `ZombieWade.max_depth_m` (use `water_rule::water_step_allowed`). Pass the closure into `follow` (`:126`) and `walk_to` (`brain_actions.rs:295`). Keep the change minimal: one extra argument, threaded through.
   - `rotland/src/zombies/mod.rs`: `update_full` (`:140`) takes the closure and passes it into `BrainInput` (`:228`). `rotland/src/app/frame_sim_zombies.rs:48` builds it from `world.world_gen.lake()` with `lake.depth_at(Vec2::new(x, z))`. Shallow water only: zombies outside the lake get `None`.
   - Do NOT change attack or chase rules. Zombies may still hit from the water (`water_rule::can_strike_from_water` is for R49-06b review; the reach is unchanged here).
10. Map: a small boat marker. `rotland_ui/src/map_ui/draw_lake.rs` (next to the dock lines, `:247-253`) draws a short white line for each boat, and `rotland/src/app/minimap_draw.rs` (next to the dock lines, `:284-292`) does the same. Colour: reuse `game::LAKE_DOCK_COLOR` (no new data). Width 2.0 m-equivalent with a `// new: DECISIONS 2026-11-29 (R49-06a: boat marker width)` tag. Do not edit `data/map.json` (not in your Files).

## Tests (names contain `boat_world`)
- `world/src/lake/tests.rs`: no `rowboat` prop at a dock.
- `rotland/src/boat_world.rs` tests (inline `#[cfg(test)]`): `BoatWorld::new(None)` gives 3 boats (one per dock); a save round trip keeps the boat count and positions; a boat with zero controls stays put; `instances` gives `y == float_y`.
- `game/tests/all/boat_world_tests.rs` is NOT needed; use the inline tests above.

## Picture check
After the gate: build the play binary, copy the models pack, then `target/play/rotland --save-dir=/tmp/r49-saves --boat=dock --shot=/tmp/r49-pics/06a-dock-boat.png`. The boat must be visible beside the dock, floating on the water (not sunk into the bed, not above the water), oriented along the dock. Also `--boat=shore --shot=/tmp/r49-pics/06a-shore.png`: the boat is out of the shot or at the dock, not in the beach. LOOK at both. Write what you see.

## Done when
`tools/gate.sh --task tasks/R49-06a-boat-world.md` ends `GATE: PASS`. Worker notes: every file changed, the shared lines (the `state.rs` field, the `render_frame.rs` mod line), the picture lines, the zombie hook signature you chose, and any `boats.json` key you read (the lead checks they match R49-04).

## Worker notes
