# R55-02: hit feel data (`data/hit_feel.json`) + pure rules (`HitPause`, `MeleeShake`, `BloodPool`)

Wave 1. Read first: `tasks/R55-common.md`, `game_player/src/hit_react.rs` (for data-loading pattern), `game_player/src/lib.rs`, `game/src/lib.rs`, `game/tests/all/main.rs`, `game/tests/all/hit_react_tests.rs`.

Test: hit_feel_rules

Files: data/hit_feel.json, game_player/src/hit_feel.rs, game/tests/all/hit_feel_tests.rs, tasks/R55-02-hit-feel-data-rules.md

## Goal
Put all hit feel numbers in `data/hit_feel.json` and implement pure, deterministic logic for hit pause, melee camera shake, and pooled ground blood marks in `game_player/src/hit_feel.rs` with thorough unit tests.

## Do
1. `data/hit_feel.json`:
   ```json
   {
     "_source": "new: DECISIONS 2026-12-03 (R55 hit feel defaults)",
     "hitPauseSec": 0.045,
     "hitPauseCooldownSec": 0.08,
     "flashDurationSec": 0.12,
     "shakeAmplitudeM": 0.045,
     "shakeDurationSec": 0.14,
     "shakeFreqHz": 38.0,
     "bloodMaxMarks": 48,
     "bloodLifetimeSec": 25.0,
     "bloodFadeSec": 4.0,
     "bloodHitRadiusM": 0.38,
     "bloodKillRadiusM": 0.62,
     "bloodYOffsetM": 0.025
   }
   ```
2. `game_player/src/hit_feel.rs` (under 250 lines):
   - `#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)] #[serde(rename_all = "camelCase")] pub struct HitFeelConfig` with `from_repo() -> Result<Self, String>` (`paths::repo_path("data/hit_feel.json")`) and `Default` matching the JSON (every number tagged `// data: hit_feel.json <key>`).
   - `#[derive(Clone, Copy, Debug, Default, PartialEq)] pub struct HitPause { remaining: f32, cooldown: f32 }`:
     - `pub fn new() -> Self`
     - `pub fn trigger(&mut self, cfg: &HitFeelConfig)`: ONLY activates if `self.remaining <= 0.0 && self.cooldown <= 0.0` (`self.remaining = cfg.hit_pause_sec.max(0.0); self.cooldown = cfg.hit_pause_cooldown_sec.max(0.0);`). Repeated hits never add or stack!
     - `pub fn tick(&mut self, dt: f32) -> bool`: if `dt > 0.0`, decrements `remaining` and `cooldown` (clamped `>= 0.0`). Returns `self.is_paused()`.
     - `pub fn is_paused(&self) -> bool { self.remaining > 0.0 }`
   - `#[derive(Clone, Copy, Debug, Default, PartialEq)] pub struct MeleeShake { timer: f32, duration: f32, amp: f32, freq_hz: f32, seed: u32 }`:
     - `pub fn new() -> Self`
     - `pub fn trigger(&mut self, cfg: &HitFeelConfig)`: resets `timer = cfg.shake_duration_sec.max(0.0)`, `duration = cfg.shake_duration_sec`, `amp = cfg.shake_amplitude_m`, `freq_hz = cfg.shake_freq_hz`, increments `seed` wrappingly so each hit alternates kick sign.
     - `pub fn clear(&mut self)` (zeros timer).
     - `pub fn update(&mut self, dt: f32, driving: bool, cfg: &HitFeelConfig)`: if `driving`, calls `clear()` and returns; else decrements `timer` by `dt.max(0.0)`. (Use `cfg` or keep signature clean without unused params: if `cfg` unused, omit `cfg`? Keep `update(&mut self, dt: f32, driving: bool)` if `cfg` isn't needed, or match `R55-common.md` by using `_cfg`? Clippy warns on unused? No, `_cfg` is clean, or read `freq_hz` from `cfg`.)
     - `pub fn offset(&self, right: Vec3, up: Vec3) -> Vec3`: when `timer <= 0.0 || duration <= 0.0 || amp <= 0.0`, returns `Vec3::ZERO`. Otherwise damped envelope `(timer / duration)` * sine/cosine in `right` and `up` using `TAU * freq_hz * elapsed` and `seed` sign.
   - `#[derive(Clone, Copy, Debug, PartialEq)] pub struct BloodMark { pub pos: Vec3, pub normal: Vec3, pub yaw: f32, pub radius: f32, pub age: f32, pub lifetime: f32 }`
   - `#[derive(Clone, Debug, Default)] pub struct BloodPool { marks: Vec<BloodMark>, max_marks: usize }`:
     - `pub fn new(max_marks: usize) -> Self`
     - `pub fn spawn(&mut self, pos: Vec3, normal: Vec3, yaw: f32, radius: f32, lifetime: f32)`: if `max_marks == 0 || lifetime <= 0.0 || radius <= 0.0`, return. If `marks.len() >= max_marks`, find the oldest mark (`max_by` `age`, breaking ties on earlier index) and overwrite it in place! Else push.
     - `pub fn update(&mut self, dt: f32)`: if `dt > 0.0`, add `dt` to each `age` and `retain(|m| m.age < m.lifetime)`.
     - `pub fn clear(&mut self)`, `pub fn marks(&self) -> &[BloodMark]`
     - `pub fn scale_factor(mark: &BloodMark, fade_sec: f32) -> f32`: `1.0` until `lifetime - fade_sec`, then linear down to `0.0`.
3. Tests (`game/tests/all/hit_feel_tests.rs`, prefix `hit_feel_rules_`):
   - `HitFeelConfig::from_repo()` loads `data/hit_feel.json` and matches `Default` (`hit_pause_sec == 0.045`, `blood_max_marks == 48`, etc.).
   - `HitPause`: triggers 45 ms pause, ticks down and unpauses, and calling `trigger()` again while paused or inside cooldown does NOT extend `remaining` (non-stacking!).
   - `MeleeShake`: returns non-zero offset after `trigger`, decays to `Vec3::ZERO` after `shake_duration_sec`, and `update(dt, true, ...)` (driving) clears it immediately to `Vec3::ZERO`.
   - `BloodPool`: capping at `max_marks`, spawning one more reuses the oldest mark (verify newest stays, oldest replaced), `update(dt)` removes expired marks, `scale_factor` shrinks cleanly in the last `fade_sec`.

## Do not
- Shared files (`game_player/src/lib.rs`, `game/src/lib.rs`, `game/tests/all/main.rs`): add lines ONLY to run `tools/gate.sh --task`, then `git checkout --` those 3 shared files before committing and copy the exact lines into `## Worker notes`.
