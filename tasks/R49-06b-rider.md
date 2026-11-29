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
Helper (Haiku 5.5), branch worktree-agent-a5ec52c4a9100cd94. Done in one pass; the trip is NOT finished in game (see below).

**What changed (rider):** `rotland/src/boat_ride.rs` (rowing controls, get in/out, seat, camera, eject, frame glue, tests), `rotland/src/boat_trip.rs` (NEW, outside Files: trip steering and the far-shore route; headless trip test), `rotland/src/app/frame_actors.rs` (rider step after the car step, locomotion off while seated, no swing with a two-handed weapon, boat eject on death/knockdown), `rotland/src/app/frame_actors_move.rs` (chase camera), `rotland/src/app/frame_world/car_interact.rs` + `rotland/src/app/frame_world.rs` (get-in prompt and entry; `car_block` takes `lake`), `rotland/src/app/frame_world/gun.rs` (no shot or aim with two-handed in a boat), `rotland/src/app/frame_sim_player.rs` (swim exemption: `riding_water::swim_zone_for_seated` + `seated_water_result`), `rotland/src/app/frame_water.rs` (no fishing seated), `rotland/src/app/render_frame.rs` (rower branch + oars), `rotland/src/app/render_frame/boat_pose.rs` (NEW: rower seat, seated clip, oar placement), `rotland/src/app/test_flags/boat.rs` + `apply.rs` + `mod.rs` (`--boat=trip`, `rowing` seats the player), `game_player/src/boats/camera.rs` (NEW: `chase_camera`), `game_player/src/boats/weapon_rule.rs` (NEW: `weapon_allowed_in_boat`, JSON test), `game_player/src/boats/mod.rs` (two `pub mod` + re-export lines), `game_core/src/weapons/mod.rs` (`two_handed` field).

**Outside Files (listed as asked):**
- `humanoid/src/car_anim.rs` + `humanoid/src/animator.rs`: `CarAnimState` gets `sit_clip` (default `CAR_SIT_DRIVE_CLIP`, so cars are unchanged) and `HumanoidAnimator::set_car_sit_clip`. The rower uses the car seat machinery with `BOAT_ROW_CLIP`. Without this the rowing clip never played (the body stood up in the boat).
- `rotland/src/app/frame_boats.rs`: skips the sim step while the player rides (the rider steps that boat; a second step would double the braking).
- `rotland/src/boat_world.rs` (06a's file): `pub trip: bool` field and `cfg()` getter.
- `game/src/lib.rs`: `riding_water` added to the `pub use game_player::{...}` list (the rotland crate has no direct game_player dependency).
- `rotland/src/app/test_flags/mod.rs`: help text only ("trip" in the expected list).

**Shared lines (for the lead to add at merge; added locally for the gate, then reverted before commit):**
- `rotland/src/main.rs`: `mod boat_ride;` and `mod boat_trip;` (after `mod boat_save;`).
- `game/src/lib.rs`: `night_vision, player, riding_water, survival, ...` (the `riding_water` word in the `game_player` re-export list).
- `game_player/src/lib.rs`: no change (`pub mod riding_water;` was already there).

**Trap 2 (gun and melee in a car):** by reading, neither was blocked by the car: `gun.rs` only turned off reload, and melee swing had no car check. Guard, throw and bow were blocked in the car. In the boat only two-handed weapons are blocked (fire, aim, swing, rowing); pistol and one-handed melee work. Not run in game.

**Trip stage:** headless test `boat_rider_trip_route_reaches_far_shore_and_gets_out` passes (dock to far shore, then get-out spot is not a dock). In game the stages are logged (`--boat=trip: stage seated`, `stage out`), NOT in the stats JSON (that file is outside Files). In game, `out` was NOT reached: a 5-minute run downed the player (log: "the player bled out") before the boat reached the far shore. Cause not identified (likely the far-shore zombies; not checked). Found and fixed: after a downing the trip re-seated the player every frame. Now the trip flag clears on death or knockdown.

**Decisions (for DECISIONS.md, 2026-11-29 rows):** `EXIT_MAX_SPEED_MPS` 0.3 (get out only when the boat is nearly still); `GET_OUT_LIFT_M` 0.1 (same lift as the car exit); trip steering: arrival within 25 m, heading gate 0.6 rad, turn gain 2.0/rad; oar sweep 0.35 rad (about 20 degrees); oarlock top 0.5 m above the water; rowing counts above 0.05 m/s; chase camera looks 1.0 m above the water.

**Deviations from the brief:** `chase_camera(boat, cfg, water_y)` takes the water height (a `Boat` has no height). The rower's seat y comes from `seatOffsetM[1]`.

**Open questions for the lead:**
1. `data/boats.json` `seatOffsetM[1]` = 0.5 floats the rower too high: in the side picture the seat sits about 0.4 m above the boat floor. Suggest about 0.1 (R49-04 owns that file; I did not change it).
2. `--boat=getout`: the boat is 6 m off the dock end, so the hull is about 5 m from the deck, past `getInRangeM` 2.5. The "[E] Get in" prompt does NOT show from the dock (the picture has no prompt). Either the picture spot moves or the rule changes (you walk into the shallows, which is fine).
3. Oar pivots are estimates (along -0.45 m, up 0.5 m, lateral = hull half width). Oars show in the side picture, but not checked up close.
4. The seated clip sways even when the boat is still (the clip loops; the oars rest).
5. A two-handed weapon in hand also stops rowing (as the brief says). Owner said "two-handed needs the player out"; confirm that rowing should stop too.

**Pictures** (all in `/tmp/r49-pics/`):
- `06b-rowing.png`: chase camera, seated, "[E] Get out of boat" prompt. The rower is seated and facing the stern; the lower body is hidden behind the boat's stern rim. The lake water tint over the boat is the known bug (not mine).
- `06b-rowing-side.png`: side view (a temporary camera debug, removed again). Rower seated, arms forward (catch), legs bent. Floats about 0.4 m high (open question 1).
- `06b-getout.png`: on the dock beside the boat. No E prompt (open question 2).
- `06b-trip-end.png`: NOT the end. It is at 150 s (9000 frames): the boat is mid-lake, the far shore is visible on the horizon. The trip did not reach out in game (see above).

Contact sheet: see the reply (pic_sheet.py output).

## Gate report
- date: 2026-11-29
- base: main
- files changed (24): game_core/src/weapons/mod.rs, game_player/src/boats/camera.rs, game_player/src/boats/mod.rs, game_player/src/boats/weapon_rule.rs, game/src/lib.rs, humanoid/src/animator.rs, humanoid/src/car_anim.rs, rotland/src/app/frame_actors_move.rs, rotland/src/app/frame_actors.rs, rotland/src/app/frame_boats.rs, rotland/src/app/frame_sim_player.rs, rotland/src/app/frame_water.rs, rotland/src/app/frame_world/car_interact.rs, rotland/src/app/frame_world/gun.rs, rotland/src/app/frame_world.rs, rotland/src/app/render_frame/boat_pose.rs, rotland/src/app/render_frame.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/boat.rs, rotland/src/app/test_flags/mod.rs, rotland/src/boat_ride.rs, rotland/src/boat_trip.rs, rotland/src/boat_world.rs, rotland/src/main.rs
- tests passed: 1825
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
