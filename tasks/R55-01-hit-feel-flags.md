# R55-01: hit feel test flags (`--hit-feel=fight|gun|horde20`)

Wave 1 (compiles WITHOUT R55-02..06). Read first: `tasks/R55-common.md`, `rotland/src/app/test_flags/mod.rs`, `rotland/src/app/test_flags/apply.rs`, `rotland/src/app/test_flags/tp.rs` (`apply_biome_tp`), `rotland/src/app/test_flags/gear.rs` (`equip_test_weapon`), `rotland/src/app/startup.rs` (lines 48-55, 160-170), `rotland/src/zombies/spawning.rs` (`spawn_idle_showcase`, `spawn_ring`).

Test: hit_feel_flag

Files: rotland/src/app/test_flags/hit_feel.rs, rotland/src/app/test_flags/hit_feel_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/startup.rs, tasks/R55-01-hit-feel-flags.md

## Goal
Give every R55 helper and Wave 3 a deterministic, fast (<3 min) test pose on flat green plains outside camp:
- `--hit-feel=fight`: bat equipped, 2 walkers close in front, autoattack active (melee hit flash, pause, shake, blood).
- `--hit-feel=gun`: pistol equipped with ammo, 2 walkers ahead along camera aim, autoattack active (gun hit flash, blood).
- `--hit-feel=horde20`: bat equipped, 20 walkers in a combat ring (6..16 m), autoattack + god mode active (for 30 s 20-zombie fight FPS).

## Do
1. `rotland/src/app/test_flags/hit_feel.rs` (under 140 lines):
   - `pub const HIT_FEEL_FLAG_NAMES: &str = "fight|gun|horde20";`
   - `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum HitFeelFlag { Fight, Gun, Horde20 }` with `parse(&str) -> Option<Self>` (case-insensitive) and `key(self) -> &'static str`.
   - `pub(super) fn apply_hit_feel_flag(gpu, render, world, actors, play, ui, session, flag)`:
     - Teleport to flat plains outside camp with `super::tp::apply_biome_tp(gpu, render, world, actors, session, world::BiomeId::Plains)` so no camp guards or safe-zone blocks interfere.
     - Clear existing zombies (`if let Some(z) = actors.zombies.as_mut() { z.list.clear(); }`) for a clean pose.
     - Read player position & forward (`game::yaw_forward(p.yaw)`), right (`game::yaw_right(p.yaw)`), and camera rig pitch.
     - `Fight`: `equip_test_weapon(render, world, actors, play, "bat")`; set `rig.pitch = -0.15`; spawn 2 walkers (`spawn_idle_showcase("walker", at, face_player_yaw, 2.0)`) at `1.6 m` and `2.1 m` ahead of player (ground height via `world.physics.ground_height`).
     - `Gun`: `equip_test_weapon(render, world, actors, play, "pistol")`; ensure `pistol_ammo` (36) in `play.play` inventory; set `rig.pitch = -0.08` so 3rd-person camera aim hits chest height at 4-5 m; compute spawn XZ aligned with `render.camera.position + render.camera.forward() * 8.0` (ground height via physics) and a second walker 1.2 m behind it (`spawn_idle_showcase(..., 2.0)`).
     - `Horde20`: `equip_test_weapon(render, world, actors, play, "bat")`; set `rig.pitch = -0.25`; call `z.spawn_ring("walker", pos, 20, 6.0, 16.0, &world.physics)`; set `ui.dev_panel.god_mode = true` so the 30 s FPS fight never dies early.
2. `rotland/src/app/test_flags/mod.rs`:
   - Add `mod hit_feel;` and `#[cfg(test)] mod hit_feel_tests;`, `pub(crate) use hit_feel::{HitFeelFlag, HIT_FEEL_FLAG_NAMES};`.
   - Add `pub hit_feel: Option<HitFeelFlag>` to `TestFlags`, parse `--hit-feel` in `from_args` (unknown logs a warning with `HIT_FEEL_FLAG_NAMES`, no panic).
3. `rotland/src/app/test_flags/apply.rs`:
   - Pass `ui` into `apply_hit_feel_flag` (note: `apply_startup` already takes `ui: &mut UiState`) and call it when `session.test_flags.hit_feel` is `Some(flag)`.
4. `rotland/src/app/startup.rs`:
   - After `session.test_flags = ...` (around line 166): `session.autoattack = session.autoattack || session.test_flags.hit_feel.is_some();`.
5. `rotland/src/app/test_flags/hit_feel_tests.rs`:
   - Round-trip `parse`/`key` for `fight`, `gun`, `horde20` (case-insensitive); `"bogus"` -> `None`.
   - `TestFlags::from_args` parses `--hit-feel=horde20` to `Some(HitFeelFlag::Horde20)` and ignores `--hit-feel=bad` cleanly.

## Do not
- No game loop, shader, or zombie combat changes here. No sounds. No writes to real save folders.
- No shared-file edits needed (all files above are owned by R55-01).
