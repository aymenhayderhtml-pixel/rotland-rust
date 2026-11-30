# River boats: measurement (R50 Part 1)

Measured 2026-11-30 on the real world the game starts with: seed 42 (`rotland/src/app/startup.rs:26`), `data/` config, `WorldGenerator::from_data_dir`. The temporary probe is deleted; the numbers below are its output. Sampling every 2 m along each river (3 rivers, 5.4 to 7.0 km each).

## Measured
- Centre depth (water surface minus ground) is a flat **0.80 m** on almost every sample (bed factor 0.5 x depth 1.6, `data/rivers.json`). Width 6 to 16 m, median 11 m.
- Water surface: river 0 from -2.0 m to -9.3 m; river 1 from 15.0 m to -2.1 m; river 2 from 6.9 m to -7.8 m. Surface slope is at most about 0.019 (about 2 cm per metre over 20 m).
- Banks: at 2 m past each river edge the ground is often 0.5 m or less above the water on one side. Landing points (a low bank on one side): 2193 of 2821 in-water samples on river 0, 1890 of 3081 on river 1, 3067 of 3640 on river 2. So a boat can reach the bank almost everywhere.
- Bridges: 7 road crossings. Bridge decks estimated 10 to 58 m above the water; two crossings near the river ends have both deck ends in water, so their clearance (0.2 m) is an estimate error, not a real low bridge.
- Lake connection: **none**. Closest river sample to the lake shore: 1190 m (river 0), 1935 m (river 2), 3830 m (river 1). The lake level is 5.55 m; the rivers are at -10 to +15 m. No river runs into the lake.

## Stretches that pass every rule
Rule list (the river order in `data/rivers.json` is frost_run, ridge_river, mire_creek, which is river 0, 1, 2 here): centre depth and both hull sides (0.7 m out) at least 0.3 m; width at least 4 m; bridge clearance at least 1.8 m; surface slope at most 0.02 (my assumption for "gentle enough", not a game rule).

| River | Stretch start (x, z) | Length | Min depth | Min width | Max slope | Note |
|---|---|---|---|---|---|---|
| river 2 `mire_creek` | (2683, -1006) | **4074 m** | 0.76 | 10.0 | 0.00 | longest; bridge clearance 8.3 m |
| river 0 `frost_run` | (1735, -2581) | **3456 m** | 0.76 | 9.9 | 0.018 | no bridge inside |
| river 2 `mire_creek` | (3439, -3004) | 2290 m | 0.71 | 6.8 | 0.018 | clearance 24 m |
| river 1 `ridge_river` | (-4339, -794) | 2076 m | 0.69 | 6.0 | 0.015 | clearance 44 m |
| river 1 `ridge_river` | (-1887, 1910) | 1770 m | 0.77 | 12.5 | 0.019 | |
| river 0 `frost_run` | (711, -3796) | 1002 m | 0.71 | 6.8 | 0.016 | clearance 15 m |

Shorter passing stretches (under 1000 m) are not listed.

## Conclusion
- **A river boat fits**: six stretches are 1000 m or longer (all pass 150 m). The proposal rule passes, so R50 plans ONE free rowing boat on the longest stretch (`mire_creek`, start (2683, -1006), 4074 m long).
- The rivers never reach the lake. A river boat therefore stays on its own river; it cannot be rowed to the lake or to the island (see R50-round "Known risks").
- The boat rules for the lake (`minWaterDepthM`, `zombieWade`) do not transfer: rivers have a flat 0.8 m depth, so a boat can stop wherever the stretch ends or the bank is low.

## Not verified
- Deck height is estimated from the terrain at both deck ends (the real road height field is `pub(crate)`). Clearance numbers are approximate.
- Bank heights and landing points are measured at 2 m steps, not on the real collision mesh.
- The 0.02 slope limit is my choice.
- Zombies and the river's own collision were not tested in the game.

## R50-08 correction: real bridges and the final stretch (2026-11-30)
The table above is WRONG for `mire_creek`: its stretch from (2683, -1006) (arc 2773 m) runs over two bridges. Measured again with the real road and river code (`world` crossings, `WorldGenerator::height`, seed 42). Arc = metres along the river from its first point (3545, -3512), which is 7000 m long.

| Crossing (x, z) | River, arc | Road | Span | Water | Road ends | Est. clearance | Verdict |
|---|---|---|---|---|---|---|---|
| (3065.6, -2098.1) | mire, 1557 | trail | 16 (wood model x1.33) | -7.78 | 0.02 / -0.36 | about 7.3 m | outside the stretch |
| (2861.7, 670.9) | mire, 4484 | highway | 16 (concrete) | -7.78 | -4.07 / -3.94 | about 3.6 m | outside the stretch |
| (2335.4, 2743.3) | mire, 6691 | highway | 16 (concrete) | -7.78 | -7.72 / -7.74 | about 0 m (deck at the water) | outside the stretch: too low |

- Clearance = road height at the bank ends minus the water, minus the model's lowest point (wood stringers 0.18 m x 1.33, concrete slab 0.20 m). Road height at the crossing itself is not public, so it is the bank-end average: an estimate, not measured on the mesh.
- Solid parts in the water: the wood bridge posts go into the bed at 2.38 m from the centre line and at 1.8 m and 5.4 m along the road; the concrete piers sit 4.2 m either side of the road line. Both are inside the bridge footprint (about 11 m along the river from the crossing, with the 3 m approach pad).
- Scatter props and crates are kept out of river water (`generator_contents.rs`, `loot.rs`), so the only solid things in the water are bridge parts. No rocks, logs or pillars are in the river between the bridges (checked by the test `river_boat_stretch_has_no_bridge_or_crossing_on_it`).
- Trails and roads near the stretch: the trail runs 26 m from the river at arc 1600 (bridge at 1557). No town is within 400 m of the stretch.

**Final stretch (`data/river_boat.json`):** mire_creek, start arc **1600 m**, length **2840 m**, end arc 4440 m. Between the two bridges (43 m clear of the first bridge's pad-plus-margin and 43 m before the second's). Depth under the hull at least 0.59 m (0.80 m at the centre), width at least 8.3 m, and the surface never jumps more than 5 cm per 25 m (test `river_boat_floats_at_the_local_surface_everywhere_on_the_stretch`). The old 4074 m stretch is withdrawn: it contains the 4484 m bridge and the 6691 m bridge at water level.

**Mooring spot:** the first spot from arc 1620 on (search up to 200 m) where the hull has 6 m of clear water ahead and astern and a dry bank within 3 m. It is found at arc **1632 m**, world (3060.2, -2023.6), the boat's bow downstream. The trail runs about 26 m from the river there, the trail bridge (arc 1557) lies 75 m upstream of the boat. A player finds it by walking to the trail bridge at (3065, -2098) and following the river about 75 m further (towards +z). The boat is not on the lake map; it is on the river.

Tests on the real river: `rotland/src/boat_river_tests.rs` (17 tests, names `river_boat_`), pure rules in `game/tests/all/river_boat_tests.rs` (6 tests).
