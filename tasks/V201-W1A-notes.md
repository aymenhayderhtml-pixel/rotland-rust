# v2.0.1 Wave 1-A Notes

Branch: `t3/223a19d8`
Entries: B001, B002, B003, B029, B030, B032, B034

## Per-entry summary

- **B001** (`world/src/camp_layout/types.rs`): **Fixed.** `CampLayoutConfigData::load_default` previously used relative `Path::new("data/camp_layout.json")` and `.unwrap_or_default()`. Updated to `paths::repo_path("data/camp_layout.json")` and `.unwrap_or_else(|e| { eprintln!("camp_layout.json: {e}"); Self::default() })` (using `eprintln!` like the rest of the `world` crate, since `world/Cargo.toml` does not depend on `log` and is outside scope).
  - Test added: `load_default_uses_the_repo_layout` (unit test in `world/src/camp_layout/types.rs`).

- **B002** (`rotland/src/session.rs`): **Fixed.** `capture` previously overwrote `ws.campfires` and `ws.fallen_trees` with `unwrap_or_default()`. Updated both to `match serde_json::from_value(...)` so conversion errors log via `log::warn!` and preserve the prior `ws` values from the base save.
  - Test added: none (per entry: defensive guard against invalid serialized `Value`).

- **B003** (`world/src/metro/tunnel_path.rs`): **Fixed.** `runs` previously divided by `len` without checking for zero-length segments. Added `if len <= f32::EPSILON { continue; }` before `d / len` so degenerate consecutive points are skipped without producing `NaN`.
  - Test added: `zero_length_segment_is_skipped` (unit test in `world/src/metro/tunnel_path.rs`).

- **B029** (`rotland/src/zombies/spawning.rs`): **Fixed.** `spawn_kind_look_without_model_is_a_plain_spawn` previously called `pick_spawn` twice with identical arguments and asserted equality against itself. Removed the duplicate `with_none` call and tautological `assert_eq!(plain, with_none);`, keeping the `look_name` assertion.
  - Test added: fixed existing test `spawn_kind_look_without_model_is_a_plain_spawn` in `rotland/src/zombies/spawning.rs`.

- **B030** (`rotland/src/bug_snapshot/events.rs`): **Fixed.** Renamed `global_ring_is_empty_before_init_and_never_panics` to `global_ring_push_and_read_never_panic` to match what the test actually checks.
  - Test added: renamed existing test `global_ring_push_and_read_never_panic` in `rotland/src/bug_snapshot/events.rs`.

- **B032** (`rotland/src/play/spawn.rs`, `rotland/src/app/frame_world.rs`): **Fixed.** Changed `PlayState::spawn_tick` return type from `Vec<HordeEvent>` to `()` and removed the unused `frame_events` vector while keeping `self.pending_horde_events.push(...)`. `rotland/src/app/frame_world.rs` already ignored the return value, so no edit was needed there.
  - Test added: none (per entry: dead-code deletion; existing suite covers horde/spawner logic).

- **B034** (`rotland/src/app/frame_cars.rs`, `rotland/src/app/frame_actors.rs`, `rotland/src/app/frame_audio.rs`): **Fixed.** Removed the three stale `// TODO(R11): move to game/ with tests` comments.
  - Test added: none (comment-only cleanup).

## Verification

- Test count: 3264 passed (`clippy: PASS`, `test: PASS (3264 passed)`, `numbers: PASS (0 checked)`, `unused: PASS`)
- Gate: `GATE: PASS`
