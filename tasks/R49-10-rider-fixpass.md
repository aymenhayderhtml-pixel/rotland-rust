# R49-10: rider fix-pass (lead's numbered list)

Wave 4a. Read first: `tasks/R49-common.md`, the Worker notes of `tasks/R49-06b-rider.md`.

Files: data/boats.json, game_player/src/boats/*, rotland/src/boat_ride.rs, rotland/src/boat_trip.rs, rotland/src/boat_world.rs, rotland/src/app/frame_world/gun.rs, rotland/src/app/frame_actors_combat.rs, rotland/src/app/frame_actors_move.rs, rotland/src/app/frame_sim_player.rs, rotland/src/app/frame_water.rs, rotland/src/app/render_frame/boat_pose.rs, rotland/src/app/camera_rig.rs, game/tests/all/boats_tests.rs, game/tests/all/boat_rider_tests.rs, docs/DECISIONS.md, tasks/R49-10-rider-fixpass.md
(If you need another file, use it and list it in Worker notes.)

Bug rule: first a failing test or a measured number, then the fix, then a NEW picture.

1. **Rower floats ~0.4 m above the seat** (`data/boats.json seatOffsetM[1]` = 0.5). Measure the seat (thwart) top height in the boat model (`tools/blender/boats/rowing_boat.py`, origin = waterline) and set the offset so the hips sit on the middle thwart. Side picture.
2. **Chase camera is almost at water level** (06b pictures: eye level at the water). Measure the camera y minus water level in `--boat=rowing`. Target: camera about 2.2 m above the water, 4.5 m behind, looking slightly down so the whole boat and the oars show. Picture.
3. **`--boat=trip` player gets downed ("bled out") after ~5 min before the far shore.** Find what damages the player while seated: log every health change with its source during the trip (temporary), then fix the real cause (likely candidates to check, not guesses: drowning/swim damage still ticking, a zombie hit, hunger/thirst, a downed timer). Make the trip reach `out`. Add a test for the cause if it is pure logic.
4. **`--boat=getout` shows no E prompt: dock boats sit 6 m from the dock** (`dockSpotSideM` 6.0, `getInRangeM` 2.5). Put the dock spot just outside the dock block zone in `game_player/src/boats/motion.rs` (half dock width + pad + hull half width, + 0.2 m) and check from the dock edge the boat is within get-in reach. Keep the test that the boat starts outside the dock footprint.
5. **Two-handed weapon must NOT stop rowing.** Owner rule: pistol and one-handed melee work from the boat (you stop rowing while you aim or swing); a two-handed weapon simply cannot be used (no shoot/aim/swing), but you can still row. Fix and test.
6. Add DECISIONS rows for the new numbers (seat, camera, dock spot side).

Pictures (copy main's `assets/models.pack`, `--save-dir=/tmp/r49-10-saves`, under `flock /tmp/rotland-heavy.lock`): rowing side view, chase camera, getout with the E prompt, trip end on the far shore. LOOK at them as one sheet (`tools/pic_sheet.py`).
Gate: `--quick` while fixing, then full until `GATE: PASS` (scope fails only on listed files are OK). Commit only your files.

## Worker notes
