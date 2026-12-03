# R55 common: hit feel (hit pause, white flash, melee shake, blood marks, dog go home)

Rules: `AGENTS.md`, `tasks/LEAD.md`. Plan: `docs/PLAN_1.3.md` (R55 row + trap 4). Decisions: `docs/DECISIONS.md` (2026-12-03 R55 row).

## Owner scope (locked, 2026-12-03)
1. **Hit pause on player melee hits**: ~45 ms, value in `data/hit_feel.json`. Freezes only combat simulation/animation, never input, UI, or camera look. Repeated hits do not stack into a long freeze.
2. **White flash on zombies**: any player hit (melee, guns, bows/spears, grenades).
3. **Camera shake on player melee hits**: small and short, off while driving, values in `data/hit_feel.json`.
4. **Pooled ground blood marks**: when zombies are hit/killed, cap and lifetime in `data/hit_feel.json`; dark red flat low-poly splats on ground/floors; oldest reused at cap; cheap (1 batch); not saved; grass stays green.
5. **Dog "go home" on Shift+G**: wire `Dogs::go_home` (`game_world/src/dogs/manager.rs:90`). Old saves must keep loading.
6. **Done when**: pictures show white flash + blood; average FPS in a 20-zombie fight >= 20 at 1080p (Intel UHD). No sounds ever.

## Checked codebase facts

### A. Frame loop & where hit pause freezes (`rotland/src/main.rs`)
- `Game::update` runs in order: `frame_input::process_input` (121) -> `frame_actors::update_actors` (140) -> `frame_water::update_water_play` (154) -> `check_scripted_timers` (174) -> `frame_world::update_needs` (183) -> `frame_warmth::update_weather_and_warmth` (190) -> `frame_world::update_world_interactions` (192, calls `gun::gun_block`) -> `frame_audio::update_audio` (204) -> `frame_camp::update_camp_and_stats` (213) -> `frame_sim::update_sim` (224) -> `downed_play::tick` (234).
- `Game::render` calls `app::render_frame::render_frame` (244).
- `frame_actors::update_actors` (`rotland/src/app/frame_actors.rs`):
  - `rig.update(actions, p.crouching, dt)` (line 173) + `update_camera_and_aim` (326) handle camera look and zoom: must always use real `dt`.
  - `step_melee_and_respawn` (`frame_actors_combat.rs:14`): calls `c.update_with_wear(...)` (line 41); `c.hits > 0` (line 98) is set when melee hits land (`Combat::update_with_wear`, `rotland/src/combat.rs:173`). `Combat` uses `PLAYER_ID = 1` (`combat.rs:24`).
- `frame_sim::update_sim` (`rotland/src/app/frame_sim.rs`): inside `if let Some(z) = actors.zombies.as_mut()` (42-284) runs `step_zombies_and_events`, `horse_danger::zombie_pass::run`, toxic clouds, `step_poi_zombies`, `step_zombie_voices`, `step_camp_guards`, `step_wildlife`, `step_cars`, `frame_siege::update_siege`, `step_dogs`, `frame_team::update`, `apply_player_bites`.
- **Important trap**: `CharacterMover::move_and_slide` (`physics/src/mover.rs:63-70`) returns `on_floor: false` if `dt <= 0.0`. Do NOT call `Zombies::update_full` with `dt = 0.0`; skip stepping the zombie/combat sim block when `hit_paused` is true.
- Player animation: `render_frame.rs:320` already has `let anim_dt = if pose_frozen { 0.0 } else { session.last_dt };` (and saddle ride at line 262 uses `session.last_dt`). Zeroing `anim_dt` when `hit_paused` freezes the swing on impact.

### B. Zombie hits, white flash & shaders
- All player hits on zombies go through `Zombies::hit` (`rotland/src/zombies/combat_glue.rs:11`) via:
  - Melee (`combat.rs:174` -> `Prey::melee_hit` in `wildlife.rs:193`): `damage.source == Some(1)` (`melee.rs:235`).
  - Guns (`shooting/update.rs:162` -> `Prey::hit`): currently `guns_fire.rs:178` sets `source: None`. Setting `damage.source = Some(1)` in `shooting/update.rs` tags player gun hits uniformly.
  - Bow/crossbow/spear (`frame_actors_combat.rs:442` -> `Prey::hit`): `damage.source == Some(1)` (line 435).
  - Grenades (`grenade_play.rs:234` -> `zombies.hit`): `damage.source == Some(1)` (line 227).
  - Non-player hits: guards (`frame_sim_actors.rs:56`) and teammates (`frame_team.rs:206`) call `Zombies::hit_unclaimed` (`source: None`); dogs/wildlife/cars call `Zombies::hit` (`source != Some(1)`).
- `SkinInstance` (`engine/src/render/skinned.rs:9-46`): 80 bytes, `pub _pad: [u32; 3]`. `_pad[0]` is `@location(9) lod_fade: f32`. `_pad[1]` and `_pad[2]` are unused (`0`). Using `_pad[1]` as `@location(10) hit_flash: f32` keeps size = 80 and existing `SkinInstance::new` / `with_fade` calls unchanged (`hit_flash = 0.0`).
- `engine/src/render/lit.wgsl`: `VsOut` has `@location(0..6)` (`150-161`). `SkinIn` has `@location(0..9)` (`241-252`). `filmic(vec3(1.0)) == vec3(1.0)` (`92-98`), so `color = mix(color, vec3(1.0), clamp(i.hit_flash, 0.0, 1.0));` before `filmic(color)` produces pure white regardless of shadow/time of day.

### C. Camera shake & driving
- `update_camera_and_aim` (`frame_actors_move.rs:250-349`) computes `let driving = actors.riding.car_id().is_some();` (315) and adds `render.explosion_view.camera_shake_offset()` at line 348.
- Melee shake can compute local `right` / `up` from `render.camera.forward()` and add its offset at line 348 only when `!driving`.

### D. Ground blood marks
- `ExplosionView` (`rotland/src/explosion_view.rs`) and `GunFeelView` (`rotland/src/gun_feel_view.rs`) show the pattern: build a `GpuMesh` of `PackVertex` (`alpha = 255` for lit dark red, NOT `0`), emit one `SkinnedBatch { mesh, instances }` with `bone_base = 0` (identity matrix in `render.bones[0]`) pushed to `main` in `render_frame.rs:490-491` (not `shadow`).
- Ground/floor placement: `world.physics.raycast(pos + Vec3::Y * 0.8, Vec3::NEG_Y, 2.5)` gives exact surface `point` + `normal` (works on hills, roads, cabin floors, subway floors). Fallback: `(pos, Vec3::Y)`.

### E. Dog "go home" (Shift+G)
- `game/src/keybinds/actions.rs:221-235` already defines `"dog_stay"` (`KeyG`, `default_shift: false`) and `"dog_home"` (`KeyG`, `default_shift: true`).
- `game_world/src/dogs/manager.rs:90` already defines `Dogs::go_home(&mut self)` setting `DogMode::Home`.
- `game_world/src/dogs/dog_update.rs:183-212` implements `Dog::go_home`: walks toward `camp_pos` (`frame_sim_actors.rs:249`), switches to `DogMode::Stay` within `cfg.home_arrive_distance` (4 m).
- `game_world/src/dogs/save.rs:76-77` uses `DogMode::from_str_loose`, so old saves (`"Follow"`, `"Stay"`, or missing `"dog"`) already load cleanly.
- Missing wiring: `KeyMap` (`rotland/src/app/state.rs:44,60`) only stored `dog_stay: KeyCode` (no shift check, no `dog_home`), and `frame_input.rs:342-358` only checked `input.pressed(keys.dog_stay)` without checking Shift. Also when a `Home` dog leaves loaded physics chunks (`world.physics.ground_height` is `None`), `CharacterMover` has no floor so `frame_sim_actors.rs` must keep its `y` on `world.height(x, z)`.

## Shared names (tasks must match EXACTLY)
- `data/hit_feel.json` (R55-02): camelCase keys `hitPauseSec`, `hitPauseCooldownSec`, `flashDurationSec`, `shakeAmplitudeM`, `shakeDurationSec`, `shakeFreqHz`, `bloodMaxMarks`, `bloodLifetimeSec`, `bloodFadeSec`, `bloodHitRadiusM`, `bloodKillRadiusM`, `bloodYOffsetM`.
- `game_player/src/hit_feel.rs` (R55-02): `HitFeelConfig` (`from_repo() -> Result<Self, String>`, `Default`), `HitPause` (`new()`, `trigger(&mut self, cfg: &HitFeelConfig)`, `tick(&mut self, dt: f32) -> bool`, `is_paused(&self) -> bool`), `MeleeShake` (`new()`, `trigger(&mut self, cfg: &HitFeelConfig)`, `clear(&mut self)`, `update(&mut self, dt: f32, driving: bool, cfg: &HitFeelConfig)`, `offset(&self, right: Vec3, up: Vec3) -> Vec3`), `BloodMark`, `BloodPool` (`new(max_marks: usize)`, `spawn(&mut self, pos: Vec3, normal: Vec3, yaw: f32, radius: f32, lifetime: f32)`, `update(&mut self, dt: f32)`, `clear(&mut self)`, `marks(&self) -> &[BloodMark]`, `scale_factor(mark: &BloodMark, fade_sec: f32) -> f32`).
- `engine/src/render/skinned.rs` (R55-03): `SkinInstance::with_hit_flash(self, amount: f32) -> Self`, `SkinInstance::hit_flash(&self) -> f32`.
- `rotland/src/zombies/mod.rs` (R55-03): `Zombies.hit_flash_duration: f32`, `Zombies.blood_events: Vec<(Vec3, bool)>`, `Zombies::take_blood_events(&mut self) -> Vec<(Vec3, bool)>`.
- `rotland/src/blood_marks.rs` (R55-05): `BloodSplatInstance { pub pos: Vec3, pub normal: Vec3, pub yaw: f32, pub radius: f32 }`, `BloodSplatRenderer` (`new()`, `init(&mut self, device: &wgpu::Device)`, `build_batch<'a>(&'a mut self, device: &wgpu::Device, splats: &[BloodSplatInstance], y_offset: f32) -> Option<SkinnedBatch<'a>>`).

## Rules for R55 helpers
- Gate: `tools/gate.sh --task tasks/<your task>.md --quick` while fixing, full `tools/gate.sh --task tasks/<your task>.md` once before committing. Every cargo/game command under `flock /tmp/rotland-heavy.lock`.
- Edit ONLY files listed in your `Files:` line. Shared files (`*/src/lib.rs`, `rotland/src/main.rs`, `rotland/src/app/state.rs`, `game/tests/all/main.rs`) belong to the lead: add lines temporarily only to test/gate, revert them before commit, and paste exact lines in `## Worker notes`.
- Every new number in `game/src`, `world/src`, `humanoid/src` needs a source tag (`// data: hit_feel.json <key>` or `// new: DECISIONS 2026-12-03`).
- Files under ~300 lines. No sounds ever. No run over 3 minutes. Always `--save-dir=/tmp/<task>-saves` (never touch `~/.local/share/rotland-rust` or `~/.local/share/godot/...`).
- Commit once to your own branch (`git add <your files>`, never `-A`). Never push, never touch `main`.
