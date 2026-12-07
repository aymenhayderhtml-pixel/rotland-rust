# v2.0.1 wave 3 notes: B024-B028

Branch: `t3/fe8921ad` (started from `t3/43fc31cb`, fast-forwarded and finished here).
No value changed in any entry: every move keeps the same number, every tag documents the
number that was already there.

## B024 Motor-boat engine sound numbers

- Tagged in `audio/src/lib.rs` (no sound added, removed or changed; only names and tags).
- `AMBIENCE_FADE` now carries `// godot: Audio/AmbienceMixer.cs:11`.
- Extracted `car_engine_mix(rpm) -> (load_db, rate)`; the clamp moved inside it (same result).
- New DECISIONS numbers: ambience tween 100 ms, car-engine stop fade 150 ms, volume dB min
  -7.0, volume dB range 6.5, rate min 0.72, rate range 1.18, volume/rate tween 80 ms.
- Test: `car_engine_rate_stays_in_range` (rpm 0 -> min, rpm 1 -> max, out-of-range clamps).

## B025 Day/night boundary and footstep timers

- Night check now calls the existing `game::camp_nights::is_night_hour` (same
  `!(6.0..20.0)` rule, one source of truth) instead of a second literal copy.
- Footstep intervals tagged `// godot: Audio/Footsteps.cs:11-13` (walk 0.5, sprint 0.33,
  min speed 0.5) and extracted into `footstep_interval`.
- Tests: `night_starts_at_the_configured_hours`, `footstep_intervals_match_godot_constants`.

## B026 Car body tuning numbers

- Moved to `data/vehicles.json` under a `body` block, loaded through
  `VehicleBodyConfig` in `game_player/src/vehicles/config.rs` (serde defaults equal to the
  old constants, so partial data still loads).
- Values moved: antiRollStiffness 9500, frontGrip 1.0, rearGrip 1.05, parkedHoldDamping 14,
  lowSpeedLateralDamping 12, slipStiffness 4.5, slipMinSpeed 2.5, lateralNoFlipFrac 0.85,
  brakeCapFrac 0.65, frictionCircleScale 1.15, aeroDrag 0.35, angularDampingGrounded 1.6,
  angularDampingAirborne 2.5, inertiaWidth 1.72, inertiaHeight 1.24, inertiaDepth 3.92.
- Remaining local constants tagged in `body.rs`: HUB_REST, flip lift 0.65, 60 Hz substep,
  4WD uphill boost, gravity 9.8, wheel-ray lift 1.0, bump-stop 0.85/2.5, hill-hold 0.5/0.8/0.05,
  lateral threshold 0.8, 4WD split 0.225/0.275, rolling resistance 55, linear damping 0.02,
  inertia divisor 12, pushout ring geometry/crash response.
- Godot tags verified in the Godot tree: CarDrive.cs:49, 61, 69, 96, 140, 141; Car.cs:89.
- Test: `body_config_matches_defaults` (loaded body block equals the old constants; partial
  JSON still gets defaults).

## B027 Run-over knockback numbers

- Moved to `data/vehicles.json`: runOverKnockbackPerKmh 0.16, runOverKnockUpBase 1.5,
  runOverKnockUpPerKmh 0.025, runOverKnockUpMax 3.5; read from `VehicleConfigData`
  (serde defaults equal to the old literals).
- `COOLDOWN_FRAMES` tagged `// godot: Vehicles/CarRunOver.cs:16`, prune threshold
  `// godot: Vehicles/CarRunOver.cs:91`.
- Test: `run_over_knockback_uses_config` (fake config gives the expected knockback vector).

## B028 Interactable cone of 35 degrees

- Tagged in `game_camp/src/camp/director.rs`: `INTERACT_HALF_CONE_DEG = 35`
  `// godot: Player/PlayerInteractor.cs:18`, and `INTERACT_RANGE_M = 2.5`
  `// godot: Player/PlayerInteractor.cs:16`.
- `check_interactable` now takes `half_cone_deg` as a parameter.
- Test: `interact_cone_uses_config_angle` (30 deg target accepted by 35, rejected by 20).

## New DECISIONS 2026-12-07 numbers (lead adds the rows to docs/DECISIONS.md)

audio/src/lib.rs: ambience volume tween 100 ms; car engine stop fade 150 ms; car engine
volume dB min -7.0; volume dB range 6.5; rate min 0.72; rate range 1.18; volume/rate tween 80 ms.

game_player/src/vehicles/body.rs: wheel hub rest offsets; flip recovery lift 0.65 m;
60 Hz substep; 4WD uphill crawl boost (0.04/40 km/h/1.6/0.35); gravity 9.8 m/s^2;
wheel ray start lift 1.0 m; bump-stop threshold 0.85 and stiffness x2.5; hill-hold
thresholds 0.5 brake / 0.8 speed / 0.05 throttle; lateral slip threshold 0.8;
4WD drive split 0.225/0.275; rolling resistance 55 N; linear velocity damping 0.02;
inertia divisor 12; obstacle pushout ring geometry and crash response.

game_camp/src/camp/director.rs: half-day wrap threshold 12 h; resident sleep hours 20:00-05:00.

## Tests

6 tests added (1 audio, 2 frame_audio, 1 body, 1 run_over, 1 director).
Full suite: 3288 passed.

## Gate

GATE: PASS
