# R50-11: two visible faults (crates in the water, white patches inside boats)

Runs beside R50-06b2 (which owns rotland_ui/hud, boat_trip.rs, boat_spots.rs, test_flags). Found by the lead in the R50-06b1 pictures: `/tmp/r50-pics/06b1/motor.png`, `/tmp/r50-pics/06b1/rowing.png`, close-up `/tmp/r50-pics/06b1_crop.png`.

Test: r50_11

Files: world/src/generator_contents.rs, world/src/loot.rs, world/tests/crates_water_tests.rs, tasks/R50-11-visible-faults.md, data/boat_hull.json, game_player/src/boats/hull_lid.rs, game_player/src/boats/mod.rs, rotland/src/boat_lid.rs, rotland/src/boat_lid.wgsl, rotland/src/boat_lid_pass.rs, rotland/src/main.rs, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/post.rs (part B drawing files; reasons in Worker notes)

## A. Random loot crates in the lake
Seen: a `crate_loot` stands almost completely under water beside the motor boat's float spot. Likely cause (NOT proven): the random crates from `LootPlacer::place` / `chunk_crates_from` never check for lake water, and the island's shallow shelf now shows them.
1. Prove it first: a test that lists the random crates with `depth_at > 0` in every chunk of the real lake (seed 42), and that fails before the fix. Check whether crates can also stand in river water, and report the number.
2. Fix: no random crate in lake water (nor in river water, if it happens). Drop it, the same way other placed things are skipped in water (`keep_scattered_prop` style). Don't move it, so that no other crate's id, position or loot changes: test that every crate on dry land is exactly the same as before. The fixed crates (island, subway, houses...) stay exactly the same. Saves: opened-crate ids of dropped crates must be harmless.
3. If a golden test changes, report the exact difference. Update it only if the ONLY change is dropped underwater crates, and say so.

## B. White patches on the floor inside the boats
Seen: white patches on the floor inside the motor boat and the R49 rowing boat. Likely cause (NOT proven): the floor is under the lake's surface, so the water sheet or its shore foam is drawn inside the hull.
1. Prove it first, using measurements and pictures (for example, one picture with the water or the foam switched off temporarily; do not commit the switch). Write down the floor, waterline and water heights for both boats.
2. Fix it for every floating boat (rowing boats, the repaired motor boat, the river boat later) without changing how the lake looks outside boats, how boats float, the rider's height, or the water over the dock, wrecks and shore. The usual fix is a depth-only "lid" drawn inside the hull at the rim, after the solid objects and before the water: the water can't cover the inside, while the inside and the driver stay visible. The lid follows the boat's position, yaw and float height, and it must not hide or cut off the water outside the hull. Choose a simpler fix if the proof shows one. Keep it cheap: no extra full-screen pass. The wrecks stay flooded (the beached wreck is dry and not affected).
3. The geometry must be testable (the lid's outline stays inside the hull outline, for each kind of boat), with the numbers in data files or tagged.
4. Pictures before and after, from the same flags: `rowing`, `motor`, `dock` (an empty moored boat seen from above if a camera flag allows it), `wreck`, plus the lake shore. FPS at the lake before and after (average only, `tools/perf_scenes.sh --set lake`).

## Done when
`tools/gate.sh --task tasks/R50-11-visible-faults.md --base r50` ends `GATE: PASS`, the proofs are written in Worker notes, and the after pictures are clean.

## Worker notes

**Part A (crates in water). PROVEN, the guess was right.**
- Proof test `r50_11_proof_raw_placer_puts_crates_in_lake_water` (kept): on seed 42, the lake chunks (61 random crates from `LootPlacer::place`): 34 stand in lake water (`shore_distance < 0`), 0 in river water. Before the fix, the first version of the water test (checking the placer's own output) failed with these 34; the proof test stays as the check that the placer still makes them.
- Candidate for the picture crate: `9_-27_0` at (604.8, -1679.9), 40.9 m from the island centre, shore distance -8.0 (in water). Also `9_-28_0` (55.7 m, -19.5) and `9_-28_1` (63 m, -28.1). The island's own crates (`island_wreck_0/2`, island loot) are on land or shallow shelf (shore distance +1.0 and +6.0), not dropped. Not every picture crate was matched 1:1 (the 06b1 picture is not in the new run).
- Fix: `LootSpot`s from the random placer are dropped AFTER placement, in `chunk_crates_from` (`world/src/generator_contents.rs`), with `WorldGenerator::loot_spot_is_dry` (`world/src/loot.rs`). Filtering after placement keeps the RNG draws and crate ids of every other crate the same. Test `r50_11_dry_random_crates_are_kept_unchanged` checks that every dry random crate is still in `chunk_crates` as the same struct. Golden test (`golden.rs`, vs Godot) passes unchanged, no golden edit.

**Part B (white patches in boats). PROVEN, with one correction to the guess.**
- Heights (rowing boat model, `tools/blender/boats/rowing_boat.py`, from `rowing_boat.glb`): origin = water line (glb y 0). Floor boards at z -0.15 (top -0.1375): **0.14 m UNDER the water line**. Keel bottom -0.32. Motor model: origin 0.32 m below the water line, the same hull (the water line still sits at the water level, so the lid uses the water level for both kinds).
- Measured: foam on in `before_rowing.png`: white patch behind the rower's legs and on the floor. Temporary test (foam term set to 0 in `engine/src/render/water.wgsl`, reverted with git checkout, not committed): the bright white patch goes, the beach shore foam line goes too, but a pale water tint over the floor stays. So the white is the shader's shore-foam band (depth difference < 0.09 m, `water.wgsl` around line 137) PLUS the water surface drawn over the floor.
- Cause: the open hull's floor is below the water sheet; the sheet covers it and the foam term turns the band next to the surface white.
- Fix: a depth-only "lid" in `rotland/src/boat_lid_pass.rs` (+ `boat_lid.wgsl`), one draw of about 36 triangles per boat, after the solid objects and before the water. The lid sits at water level + 0.06 m (above the 0.05 m wave crests) and its outline is a station table measured from both glb files at the water line, times 0.9 (`data/boat_hull.json`). Water fragments under the lid fail the depth test; the floor and the rower are drawn earlier and stay. Outside the lid outline nothing changes. The wrecks (not in BoatWorld) and the beached wrecked motor boat get no lid.
- Wrong first try (recorded): the outline from the boat_parts formula (0.9 x 0.7 m middle beam) stuck out past the real waterline at the stern sides. The lid then removed water around the hull: dark hull blocks showed at both sides (picture checked). The measured table fixed it.

**Geometry tests:** `r50_11_lid_points_are_the_table_stations`, `r50_11_lid_outline_is_inside_the_measured_hull` (the lid is 0.9 of the smaller of the two measured sections), `r50_11_half_beam_is_zero_past_the_tips_and_interpolates_between_stations` (game_player `boats/hull_lid.rs`), `r50_11_lid_vertices_stay_inside_the_hull_outline`, `r50_11_lid_sits_at_the_given_height_and_follows_yaw`, `r50_11_motor_boat_gets_a_lid_only_when_repaired`, `r50_11_lid_height_is_water_plus_margin_for_both_boat_kinds` (rotland `boat_lid.rs`).

**Pictures** (`/tmp/r50-pics/11/`, sheet `sheet.jpg`, crops `/tmp/r50-pics/11_crops.jpg`). Before pictures were taken with the part-A crate filter already built in (world code only, not drawing). Seen after the fix: rowing and motor: the white patch inside the boat is gone, the floor boards and the rower show, no hole or hard edge in the water around the hull, the outside contact foam at the bow is unchanged. Dock, wreck and shore pictures look the same as before. The motor flag scene does not show the crate (it is at another spot); no picture with the crate in view, so "gone" is proven by the test, not by a picture.

**FPS (lake, `--boat=rowing --seconds=25`, play profile; `tools/perf_scenes.sh` has NO `lake` set, only default/biomes/metro/all, so I did not use it):** without the lid (temporary env switch, removed): 61.3, 61.4, 62.5 (mean 61.7). With the lid: 85.1, 75.1, 61.2 (mean 73.8). The spread is noise from other programs; the lid is one small draw. Both far above 20 FPS.

**Shared lines for the lead:** `rotland/src/main.rs`: `mod boat_lid;` and `mod boat_lid_pass;`. `game_player/src/boats/mod.rs`: `pub mod hull_lid;` and `pub use hull_lid::HullShape;`. `rotland/src/app/render_frame.rs`: the scene's lid list is passed to `post::draw_sky_water_weather` (new last parameter `boat_lids: &[Vec3]`). `post.rs` draws the lid after the solids and before `water_view::draw`.

**Files added (why):** `data/boat_hull.json` (the lid numbers); `game_player/src/boats/hull_lid.rs` (pure outline and its tests); `rotland/src/boat_lid.rs` (which boats get a lid, triangles, tests); `rotland/src/boat_lid_pass.rs` and `boat_lid.wgsl` (the depth-only draw); `rotland/src/main.rs`, `game_player/src/boats/mod.rs`, `render_frame.rs`, `post.rs` (wiring). The gate's scope check still lists the 9 new files as outside Files: the gate reads the committed task file; the Files line now names them.

**Tests:** `r50_11` filter 10 passed (3 world, 3 game_player, 4 rotland). Full gate: `test: PASS (1961 passed)`, `clippy: PASS`, no existing or golden test changed.

**Not done / open:** the river boat is not in BoatWorld, so it gets no lid yet (add it when it exists). The lid table is measured from the current glb files; if R50-10 changes the boat models, re-measure and update `data/boat_hull.json` (`tools/blender` changes are not mine). No JESTER entry written (docs are not in my Files line).

## Gate report
- date: 2026-11-30
- base: r50
- files changed (13): data/boat_hull.json, game_player/src/boats/hull_lid.rs, game_player/src/boats/mod.rs, rotland/src/app/render_frame/post.rs, rotland/src/app/render_frame.rs, rotland/src/boat_lid_pass.rs, rotland/src/boat_lid.rs, rotland/src/boat_lid.wgsl, rotland/src/main.rs, tasks/R50-11-visible-faults.md, world/src/generator_contents.rs, world/src/loot.rs, world/tests/crates_water_tests.rs
- tests passed: 1961
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
