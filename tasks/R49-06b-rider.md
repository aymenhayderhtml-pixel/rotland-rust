# R49-06b: the rider (get in and out, sit and row, camera, weapons, no swimming while seated, trip test)

Wave 3 (start after R49-06a is merged). Read first: `tasks/R49-common.md`. Uses the boat list from `R49-06a` (`actors.boats`, `rotland/src/boat_world.rs`) and the pure rules from `R49-04` and `R49-05`.

Test: boat_rider

Files: rotland/src/boat_ride.rs, rotland/src/app/frame_actors_move.rs, rotland/src/app/frame_world/car_interact.rs, rotland/src/app/frame_sim_player.rs, rotland/src/app/frame_water.rs, rotland/src/app/frame_actors.rs, rotland/src/app/frame_actors_combat.rs, rotland/src/app/frame_world/gun.rs, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/boat_pose.rs, rotland/src/app/test_flags/boat.rs, game_player/src/boats/weapon_rule.rs, game_player/src/boats/camera.rs, game_player/src/boats/mod.rs, game_player/src/riding_water.rs (only if R49-05 needs a fix), game_core/src/weapons/mod.rs, game/tests/all/boat_rider_tests.rs, tasks/R49-06b-rider.md

## Goal
The player can ride. E near a boat gets in; E at the boat (slow enough) gets out to the nearest dry or dock spot. While riding: the boat moves with W/S (row) and A/D (turn). Rowing stops while the player aims or swings. The sit and row pose shows, oars move, a lower chase camera follows. Nobody swims or drowns while seated. Two-handed weapons cannot be used in the boat. The trip test runs the whole route headless.

## Do
1. `game_player/src/boats/weapon_rule.rs` (new, pure): `pub fn weapon_allowed_in_boat(two_handed: bool) -> bool { !two_handed }`. The only reader of the two-handed flag for the boat check. Add `pub two_handed: bool` to `WeaponDef` in `game_core/src/weapons/mod.rs` with `#[serde(rename = "twoHanded", default)]` (check the struct's own serde rename rule; the JSON key is `twoHanded`). Do NOT change how weapons are held (`humanoid/src/weapon.rs` is not in your Files: trap 5). Test: the JSON flag is read (`bat` true, `pistol` false, `knife` false, `spear` true, `army_rifle` true).
2. `game_player/src/boats/camera.rs` (new, pure): `pub fn chase_camera(boat: &Boat, cfg: &BoatConfig) -> (Vec3 eye, Vec3 target)`: eye behind the boat by `chaseCamDistanceM` and up `chaseCamHeightM` (the forward vector from `motion`), target a point 1.0 m above the hull. Test: eye is behind (dot with forward < 0) and below the car's height, which is `chaseCamHeightM` (no number from the car).
3. `rotland/src/boat_ride.rs` (new): the rider state (`Riding::Boat(id)` in `actors.riding`, set through `R49-02`'s answer, never a second flag). Enter: `seat.rs can_get_in` with the player's zone and `on_dock`; set `actors.riding = Riding::Boat(id)`, move the player to the seat (`seatOffsetM` in the boat's frame). Exit: `seat.rs get_out_spot`; set the player position to the spot (on `Dock`/`Dry`, the spot's ground y; on `Water`, `float_y`), `actors.riding = Riding::None`. Controls: W/S -> row, A/D -> turn. Row is set to 0 while the player aims or a swing is busy (`actors.combat` swing state). A two-handed weapon in hand blocks rowing AND the swing (`weapon_allowed_in_boat`); tell the player with a HUD hint (reuse the existing prompt text path in `car_interact.rs`).
4. `rotland/src/app/frame_actors_move.rs`: E (`ui.keys.interact`) when not in a car: try `boat_ride::try_enter`/`try_exit`. Enter only when no car is near (the car check stays first). Keep the car path untouched.
5. `rotland/src/app/frame_world/car_interact.rs`: the prompt when a boat is in reach (`getInRangeM`): `[E] Get in boat`; when riding: `[E] Get out`.
6. Swimming exemption (trap 1): `rotland/src/app/frame_sim_player.rs` `step_water` (`:104-146`): when `actors.riding` is a boat, pass the zone through `game_player::riding_water::swim_zone_for_seated`, and use `seated_water_result` on the `evaluate_water` result. `play.water.in_deep` must be false while seated (`:145`). `rotland/src/app/frame_water.rs`: fishing off while seated (`:116-119`), hands not stowed (`:72-74` uses `in_deep`, which is now false). Check `swim_hands.rs` is not called while seated.
7. Weapons: `rotland/src/app/frame_world/gun.rs` (`:23`): any weapon with `two_handed` true (the `twoHanded` flag of `weapons.json`: guns, bow, crossbow, two-handed melee) does not fire or swing while riding a boat. The check is `weapon_allowed_in_boat` only. `rotland/src/app/frame_actors_combat.rs` (`step_melee_and_respawn` `:14`): a two-handed melee weapon does not swing while riding a boat (pass the flag in; the call is at `frame_actors.rs:167`). Pistol and one-handed melee work. Rowing stops (step 3).
8. Death or knockdown while in a boat (`frame_actors.rs:121-133`): get out to the spot, like the car, and set `actors.riding = Riding::None`.
9. Pose: `rotland/src/app/render_frame.rs` (the car branch `:190-215`): add a boat branch. Seat placement like the car (`humanoid::car_anim::seat_world` with the boat's world matrix, `humanoid/src/car_anim.rs:109`), player faces the stern, but play `humanoid::boat_anim::BOAT_ROW_CLIP` (made by R49-08), its speed scaled by the stroke rate (paused when not rowing), oars in step with the clip. Put the code in `rotland/src/app/render_frame/boat_pose.rs` (new). The two oar instances (`rowing_oar`) rotate about their pivot by the stroke phase (speed-driven; 0 when rowing stops). 
10. Camera: while riding a boat, use `game_player::boats::camera::chase_camera` for the render camera (where the car camera is picked: `frame_actors_move.rs` camera section near `:266-286`, and the `CarCamera` at `state.rs:166` stays for the car). No car camera change.
11. Trip test flag: `rotland/src/app/test_flags/boat.rs`: add `BoatFlag::Trip` (`--boat=trip`). It places the player at the dock (as `dock`), gets in, rows along the lake centre line for the route to the far shore, stops at the shore, gets out. Drive it with a small script state in `boat_ride.rs` (no real input). Stats JSON: add the `boatTrip` stage reached (`dock`, `seated`, `rowing`, `shore`, `out`) in `rotland/src/app/stats.rs`? That file is NOT in your Files: put the stage in the `stats` output path that already exists for the other test flags instead; if none is simple, write the stage in Worker notes only and say so.
12. `rowing` and `getout` flags (R49-01): `rowing` now seats the player in the boat; `getout` stands the player at the dock next to the boat (still able to press E).

## Tests (names contain `boat_rider`)
- `weapon_allowed_in_boat`: two-handed false, one-handed true; the JSON read (step 1).
- `chase_camera` (step 2).
- Riding enum: the rider code uses `Riding::Boat` only (a unit test on `boat_ride` helper that decides the next riding state: enter from `None` gives `Boat(id)`; exit gives `None`; enter while a car is driven is refused).
- Swim exemption: an evaluate-water result for Deep, seated, is dry (reuse R49-05's test values).
- The trip: a headless unit test of the trip script that drives `boats::motion::step` from the dock to the far shore with the repo lake and checks the stage reaches `out` (no window).

## Pictures (look at every one)
Build the play binary, copy the models pack, then under `flock /tmp/rotland-heavy.lock`, `--save-dir=/tmp/r49-saves`, `ROTLAND_REPO=$PWD`:
- `--boat=rowing --shot=/tmp/r49-pics/06b-rowing.png`: player seated, body in the boat, oars drawn, boat on the water.
- `--boat=getout --shot=/tmp/r49-pics/06b-getout.png`: player on the dock beside the boat, E prompt shown.
- `--boat=trip --shot=/tmp/r49-pics/06b-trip-end.png`: the end of the trip (on the far shore).
Write what each shows, one line each. A seated body whose legs clip through the seat is a bug to report, not to hide.

## Done when
`tools/gate.sh --task tasks/R49-06b-rider.md` ends `GATE: PASS`. Worker notes: the lib lines (`pub mod camera;`, `pub mod weapon_rule;` in `game_player/src/boats/mod.rs` is yours; the `game_player/src/lib.rs` line is the lead's only if `riding_water` moved), the `WeaponDef` field line, the answer to trap 2 (is the gun or melee in the car blocked? it was not, by reading), the trip stage reached, and the three pictures.

## Worker notes
