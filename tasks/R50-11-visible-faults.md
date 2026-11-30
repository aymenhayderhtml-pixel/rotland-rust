# R50-11: two visible faults (crates in the water, white patches inside boats)

Runs beside R50-06b2 (which owns rotland_ui/hud, boat_trip.rs, boat_spots.rs, test_flags). Found by the lead in the R50-06b1 pictures: `/tmp/r50-pics/06b1/motor.png`, `/tmp/r50-pics/06b1/rowing.png`, close-up `/tmp/r50-pics/06b1_crop.png`.

Test: r50_11

Files: world/src/generator_contents.rs, world/src/loot.rs, world/tests/crates_water_tests.rs, tasks/R50-11-visible-faults.md (add the drawing files you need for part B, with the reason)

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
