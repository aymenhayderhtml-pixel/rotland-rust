# R98 notes: motorcycle model + paint jobs

Model and data only. Riding, spawning and camp painting are R99.

## Files
- `tools/blender/vehicles/motorbike_geo.py` - helpers, dimensions, livery colour tables.
- `tools/blender/vehicles/motorbike_panels.py` - tank, seat, tail, side panels, fenders.
- `tools/blender/vehicles/motorbike_mech.py` - frame, engine, fork, bars, exhaust, drivetrain, fuel can, scrap, straps.
- `tools/blender/vehicles/motorbike_wheel.py` - wheel builder (tyre, tread, riveted disc covers, hub, drilled rotor).
- `tools/blender/vehicles/motorbike_parts.py` - assembles the body and lists the markers.
- `tools/blender/vehicles/build_motorbike.py` - exports everything and renders the previews.
- `tools/motorbike_preview_sheet.py` - makes the small JPGs and the paint-job sheet in `docs/screenshots/r98/`.
- `assets/models/vehicles/motorbike_<livery>.glb` (6) + `motorbike_wheel_front.glb`, `motorbike_wheel_rear.glb`, `motorbike_wreck.glb`.
- `data/motorbike.json`, `docs/VEHICLE_CONTRACT.md` (motorbike section), `baker/tests/bake_test.rs` (one new test).

## Parts / points
- Nodes in each body glb: `body` and `collision-convcolonly`.
- Separate wheels: `motorbike_wheel_front.glb`, `motorbike_wheel_rear.glb` (origin at the wheel centre, axle along X).
- Markers on the body: `seat_rider`, `grip_L`, `grip_R`, `wheel_front`, `wheel_rear`, `headlight`, `exhaust`, `fuel_can`, `footpeg_L`, `footpeg_R`.
- Wreck: `motorbike_wreck.glb`, lying on its right side, missing right cheek panel, flat front tyre, rusted palette.

## Triangle count
- Assembled bike: **10056 tris** (body 5592 + front wheel 2232 + rear wheel 2232), above the owner's 10000 detail floor.
- Wreck: 9744 tris.
- Rework after lead review: one continuous shell (nose wraps down to the front wheel and back under the seat), raised tank hump, thick dark padded seat, solid pointed tail wedge with the red fuel can and straps, open engine bay (round side cover, cylinder, chain) over a rusty belly pan, twin visible frame tubes, exhaust sloping up ~16 degrees to the rear axle with clamps, straight fork legs, two clean gold tank stripes, 6-8 riveted square scrap plates, faceted two-tone flat shading. Previews are 800 px and `compare.jpg` puts them next to the owner reference.

## Paint jobs (same mesh, different palette colours)
`black_gold` (default, level 0), `rust_camo` (1), `hazard` (2), `zombie_hunter` (3), `white_race` (4), `blood_red` (5).
Colour roles per livery: `body`, `accent` (stripes/chevrons), `trim` (bolts/caps), `patch` (scrap plates).

## Data keys (`data/motorbike.json`)
`mass`, `topSpeedKmh`, `accelerationMps2`, `brakeMps2`, `leanMaxDeg`, `leanRateDegPerSec`,
`turnRateDegPerSec`, `wheelieTorque`, `crashSpeedKmh`, `health`, `fuelLitres`, `fuelPerKm`,
`riderSeatHeight`; each has a short note in `_notes`. Plus `models` (wheel/wreck names) and
`paintJobs` (id, name, model, bikeModdingLevel).

## Questions / open items for R99
- Should the rear fuel can actually refuel the bike, or stay decoration?
- Should the front wheel steer as one node with the fork, or should the fork be a separate part?
  Today the fork is in `body`, so steering the front wheel alone would leave the fork straight.
- Where should wrecks spawn, and how many parts does a repair need?
