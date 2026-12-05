# R61-10: noise rings wiring (guns, car, scream) and the minimap draw (wave 3)

Wave 3. Read first: `tasks/R61-common.md` (Noise; Shared names 04; Other facts), `tasks/R61-04-noise-rings.md` (the pool API), `rotland/src/app/frame_world/gun.rs:120-145` (the gun noise push), `rotland/src/app/frame_cars.rs:50-70` (car noise, `push_noise`), `rotland/src/zombies/mod.rs:340-375` (scream), `rotland/src/app/minimap.rs` (the whole file, 310 lines: where the HUD minimap is drawn and the scale numbers), `rotland/src/app/minimap_draw.rs:24-60` (`draw_minimap_hud` signature and its use of the scale), `rotland/src/app/test_flags/apply.rs` (the apply list only), `rotland/src/app/state.rs:150-200` (where `ActorsState` fields are declared; read only).

Test: noise_wiring_

Files: rotland/src/app/frame_world/gun.rs, rotland/src/app/frame_cars.rs, rotland/src/zombies/mod.rs, rotland/src/app/minimap.rs, rotland/src/app/minimap_noise.rs (NEW), rotland/src/app/test_flags/apply.rs, rotland/src/noise_wiring_tests.rs (NEW, `#[cfg(test)]`), tasks/R61-10-noise-wiring.md

(Any caller file that must pass `&mut NoiseRings` into `frame_cars.rs` or `zombies/mod.rs` is NOT in the list: if you need one, name the function and the caller in Worker notes and stop that part. Prefer feeding the pool from the caller that already has `actors` in scope.)

## Goal
The minimap shows a ring for each gunshot (guns only: bows and grenades are NOT rings in R61), each car engine or horn event, and each zombie scream. Rings fade out after `lifetimeSeconds`. The pool holds at most `cap` rings. The sim does not change: the zombies still hear the same `Noise` values as before.

## Do
1. Pool storage: add the pool to the actors state (`ActorsState`, `rotland/src/app/state.rs` is LEAD-ONLY). Write the exact field line for the lead in Worker notes: `pub noise_rings: game_camp::map::NoiseRings` and its construction (the `NoiseRings::new(NoiseRingConfig::from_json(text)?)` call with the text read from `paths::repo_path("data/noise_rings.json")`; on error use a config with cap 24 and log `log::error!`). Put the loader in `minimap_noise.rs` as `pub fn load_ring_config() -> Result<NoiseRingConfig, String>`.
2. Gun (`frame_world/gun.rs:135-139`): where `ev.noise` is pushed to `c.noises`, ALSO push a ring: `NoiseKind::Gun`, position = the noise position's x and z, radius = the noise radius. The `Noise` push itself stays exactly as it is.
3. Car (`frame_cars.rs:65`): the car's noise events are `(Vec3, f32)` (`cf.noise_events`). Push a `NoiseKind::Car` ring for each. If the function does not have the pool in scope, use the caller (grep `frame_cars::` / the function that calls the car update) and pass the pool there, or read `cf.noise_events` in the caller. Only one place must push car rings (no double count).
4. Scream (`zombies/mod.rs:362-366`): for each scream, push a `NoiseKind::Scream` ring at the zombie's x/z with radius `defs.behaviour.scream_alert_radius`. Same single-place rule: feed from `frame.screams` in the caller that has the pool, or pass the pool in if the caller is in Files (it is not: then write it in Worker notes and do the feed in `minimap.rs` by reading a list the frame already keeps: decide and say which).
5. Tick: in `minimap.rs`, once per frame, call `noise_rings.tick(dt)` with the frame dt the minimap already has (or pass `dt` down; say which).
6. Draw: NEW `rotland/src/app/minimap_noise.rs` (under 200 lines): `pub fn draw_noise_rings(painter: &egui::Painter, centre: Pos2, player_xz: Vec2, rings: &NoiseRings, px_per_metre: f32, disk_r: f32)`: for each ring, `centre + (ring.position - player_xz) * px_per_metre` (use the same axis convention as the other minimap markers; check `minimap_draw.rs` for how a marker's world xz becomes screen x/y, and do the same), radius `ring.radius * px_per_metre`, a stroke of width 2 px in the ring kind's colour with alpha multiplied by `rings.fade(ring)`. Skip rings that fall outside the disk (`disk_r`). Colours: read `data/noise_rings.json` key `colors` (one `[r,g,b,a]` per kind; load in `load_ring_config`'s file with serde, no Rust colour numbers).
7. Call `draw_noise_rings` once from `minimap.rs` after the streets and before the markers. Use the minimap's existing scale value (no new number).
8. `--noise-demo` (flag from task 07, field `session.test_flags.noise_demo`): in `apply.rs` add ONE function `apply_noise_demo` (or call a fn in `minimap_noise.rs`) and ONE call line in the apply list. Effect: push one Gun ring, one Car ring and one Scream ring 15-40 m from the player, then tick by 1.0 s so they are visible. Log `log::info!("--noise-demo: 3 rings")`.

## Tests (`rotland/src/noise_wiring_tests.rs`, NEW, `#[cfg(test)]`, prefix `noise_wiring_`)
- `noise_wiring_gun_shot_makes_a_gun_ring` (feed the same helper the gun path uses: a pure fn `gun_ring_from(noise_pos: Vec3, radius: f32) -> (Vec2, f32)` that you add to `minimap_noise.rs` and call from gun.rs).
- `noise_wiring_car_events_make_car_rings` (two events give two Car rings).
- `noise_wiring_screams_use_scream_radius`.
- `noise_wiring_pool_cap_holds_under_a_burst` (100 gun shots: ring count equals the cap from JSON).
- `noise_wiring_screen_position_is_relative_to_player` (a ring at the player gives the centre; a ring 10 m east gives +x by `10 * px_per_metre`: test the pure `ring_screen_offset(ring_xz, player_xz, px_per_metre) -> Vec2`).
- `noise_wiring_colors_load_from_json` (the real `data/noise_rings.json` `colors` has three entries).

## Do not
- No change to `Noise`, `push_noise`, the zombie hearing, the sim's `noises` lists or `keep_waiting_noises`.
- No sound. No new light. No minimap change except the one draw call and the tick.
- No numbers in Rust: radius, cap, lifetime, colours all come from JSON.

## Worker notes
- (fill in: files, the exact `ActorsState` field line and its construction line for the LEAD, the lines in `main.rs` (`mod minimap_noise;`, `mod noise_wiring_tests;`), which caller feeds cars and screams, the `apply.rs` fn name, the axis convention you used)
