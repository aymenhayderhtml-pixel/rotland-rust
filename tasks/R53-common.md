# R53 common: danger (zombies hurt the horse) and saddle fighting

Rules: `AGENTS.md`, `tasks/LEAD.md`. Plan: `docs/PLAN_1.2.md` (R53 row, traps 5 and 6, "Facts from R51"). Decisions: `docs/DECISIONS.md` (2026-12-03 R53 row). Previous round: `tasks/R52-common.md`.

## Owner choices (locked, 2026-12-03)
- **Zombies hurt the horse** when nobody rides it (waiting or following), but only OUTSIDE camp. Inside camp it is safe.
- **Badly hurt horse**: if ridden it throws the rider off, then runs away from the zombies. Unridden it flees too.
- **Thrown rider**: takes about 10 health and needs about 1 second to get up.
- **Healing**: feeding heals a little; a bandage (existing item `bandage`) heals a lot. No new item.
- **Horse health on the HUD / prompt**, with short notices.
- **Death**: at 0 health the horse dies for good (die clip, body, gone from the map, saved as dead). It never respawns as wild or tamed. The player can tame or buy a new one later.
- **Saddle fighting**: pistol and one-handed melee work while riding, drawn on the upper body over the riding pose. Two-handed weapons cannot be used from the saddle: a clear notice says to get off.
- **Wild horses: zombies IGNORE them** (lead default, owner did not object). Only the horse the player owns (waiting, following or ridden) is a zombie target.

## Lead defaults (technical; numbers go to data, see below)
- **Horse health**: max = `data/horse.json` `maxHealth` (100, already there). Use `game_core::health::Health` (`game_core/src/health.rs:45` `new`, `:93` `take_damage`, `:117` `heal`, `:127` `revive`, `:76` `is_dead`) so it matches the wild horse (`game_world/src/horse_herds/mod.rs:30`).
- **Badly hurt** = hp <= 30 (`badlyHurtBelow`, new). Crossing it: ridden -> thrown; then flee.
- **Flee**: runs AWAY from the nearest zombie for at least `horse.json` `fleeSeconds` (6.0, existing), and until no zombie is within 40 m (`fleeClearM`, new). Then it stands and goes back to its normal follow/stay.
- **Zombie hits**: a zombie within `hitRangeM` 2.0 m of the horse hits it at `attack_damage / max(attack_cooldown, MIN)` per second (the same formula as the teammate pass, `rotland/src/app/frame_team.rs:187-200`). No new brain state for the hit itself.
- **Zombie targeting**: a zombie within `aggroRangeM` 15 m of the horse, outside camp, and nearer to the horse than to the player, goes after the horse. Pick the target with a pure function (`game_zombie/src/horse_target.rs`, R53-05). The walk-to-horse is wired in R53-06 with `alert_chase` (`game_zombie/src/zombie/brain_extras.rs:42`). UNPROVEN: whether `enter_chase` walks to the noticed point or to `ctx.target` (the player). R53-06 must read `brain_actions.rs` first and report.
- **Camp check**: the same settlement test as the player (`rotland/src/app/frame_sim.rs:35-37`: `settlements().iter().any(|s| s.contains(pos, 0.0, g.config()))`). A horse inside camp takes no hits and nothing targets it there.
- **Hurt clip** (`hurt`, 0.5 s, `tools/blender/animals/horse_poses.py:15`) on each hit, at most once per `hurtClipCooldownSec` 1.0. **Rear** (`rear`, 0.9 s) on the first bad hurt. **Die** (`die`, 1.2 s) at 0 hp. These three clips exist in the baked horse (the R51 clip list, `rotland/src/horse_view/clips.rs:4`). The helper checks the baked lengths.
- **Death**: body stays `deadBodySeconds` 60 (new), then it is removed from the map. Saved as `dead: true`. A dead tamed horse keeps its wild uid in `tamed_wild_ids`, so it never respawns wild.
- **Heal**: feed (R52 food, `data/horse_care.json` `feedRestore`) adds `feedHealHp` 10 (new) health. Bandage (`data/items.json` `bandage`, consumed) adds `bandageHealHp` 60 (new), at the horse, by E when standing near it (same spot as feeding). Health is capped at max.
- **Thrown rider**: `throwDamage` 10 (owner) to the player's health (`game_core` player health, the same as a zombie bite), then `getUpSeconds` 1.0 (owner) before the rider can move. Uses the existing dismount path (`rotland/src/horse_ride/mount.rs:35` `request_dismount`), but forced and with no speed check.
- **Saddle fighting**: `allowed = kind is gun or melee AND not twoHanded` (`data/weapons.json`). Grenades and bows are blocked (not in the owner's list). Revolver counts as a one-handed gun (default, the owner named only the pistol). Blocked weapons show the notice text in `data/riding_weapons.json` (R53-03).
- **Upper-body pose**: a new Aim-type layer with `MaskId::Upper` over the seated riding clip (`humanoid/src/posture.rs:315` `apply_upper_body` and `humanoid/src/mask.rs:25-27` already do this for sprint arms with a weapon). Clips: `ride_aim_pistol` (loop, 1.0 s) and `ride_swing_1h` (one shot, 0.6 s). Both 60 fps.
- **Two-handed list (trap 5)**: ONE correct list = `data/weapons.json` `twoHanded` (15 ids, see below). The gameplay lock already reads the JSON (`rotland/src/app/frame_actors.rs:175-179`), the pose list does not (`humanoid/src/weapon.rs:48`).
- **Save**: `HorseRecord` (`game_world/src/horses/save.rs:19-35`) gains serde-default fields `hp` (max, from data), `dead` (false), `flee_s` (0.0). Old R52 saves load at full health, alive, not fleeing. The rider is still NOT saved.
- **Events**: every R53 state change is reported as a `HorseEvent` (defined in R53-02). Only R53-09 turns events into HUD text and notices. Other tasks never write notice strings.

## Two-handed list (trap 5): the correct one is `data/weapons.json`
Parsed from `data/weapons.json` (top-level `twoHanded: true`, 15 ids): `ak47, army_rifle, axe, bat, bow, crossbow, crowbar, fire_axe, hammer, hunting_rifle, katana, rifle, shotgun, smg, spear`.
`humanoid/src/weapon.rs:48-50` `TWO_HANDED_WEAPONS` has only 8 of them: `ak47, axe, bat, crowbar, katana, rifle, shotgun, smg`.
**Missing from the code list (7), all in the JSON only:** `army_rifle, bow, crossbow, fire_axe, hammer, hunting_rifle, spear`.
Decision: the JSON is right for all 7 (rifles, bows and long-hafted weapons are held with two hands; the models' `hold` and `anim` entries say `melee_2h` for fire_axe, hammer and spear). R53-03 makes the humanoid list equal the JSON (a test reads the JSON and compares). A pose change for those 7 weapons is expected: check it in a picture.

## Facts checked (file:line; re-check before relying on one)
- `game_world/src/horses/state.rs:95-105` `TamedHorse` has NO health field. `game_world/src/horse_herds/mod.rs:30` wild horses do (`Health`).
- `game_world/src/horses/config.rs:124` `max_health: 100.0` with `// data: horse.json maxHealth`. `rotland/src/horse_view/config.rs:46` has a TEST default of `101.0` (test only, not game data). Do not copy it.
- `rotland/src/horse_view/sim.rs:58` `HorseSim` (fields: `tamed`, `care`, `ride`, `ride_phase`, ...). Wild hit: `sim.rs:282` `hit_wild`.
- Zombies target the player only: `game_zombie/src/zombie/brain_actions.rs` uses `ctx.target` (the player). Zombie reach fields: `game_zombie/src/zombie/defs.rs:22-25` (`attack_range`, `attack_damage`, `attack_windup`, `attack_cooldown`).
- Teammate pass (the pattern to copy): `rotland/src/app/frame_team.rs:187-200`; `MIN_ATTACK_COOLDOWN` at `:25`.
- Zombies' safe zone for the player: `rotland/src/app/frame_sim.rs:35-37`; zombie brain reads `player_in_safe_zone` (`rotland/src/zombies/mod.rs:135`).
- Shots and swings are blocked while riding: `rotland/src/app/frame_world/gun.rs:30-33` (`horse_busy` blocks the gun); `rotland/src/app/frame_actors.rs:270` (`swing_blocked = ... || horse_busy`). R53-08 changes both: only a two-handed weapon is blocked.
- `rotland/src/horse_ride/mod.rs:43` `is_busy`; `rotland/src/horse_ride/mount.rs:25` `request_mount`, `:35` `request_dismount`.
- `game_player/src/boats/weapon_rule.rs:7` `weapon_allowed_in_boat(two_handed)` (the rowing rule, the model for the saddle rule).
- `game_core/src/weapons/mod.rs:87` `two_handed` field (from JSON).
- Seated weapons: `humanoid/src/layers.rs` (`LayerId`, `AnimLayer.mask`), `humanoid/src/mask.rs` (`MaskId::Upper`). The rowing boat has NO weapon layer (`humanoid/src/boat_anim.rs` plays `boat_row` only).
- Horse clips and lengths: `tools/blender/animals/horse_poses.py:15` (`rear` 0.9, `hurt` 0.5, `die` 1.2). Horse FPS 60 (`build_horse.py:50`).
- Rider clips (R52): `tools/blender/characters/poses_ride.py`, `humanoid/src/ride_anim.rs`, `rotland/src/app/render_frame/ride_pose.rs`.
- `data/items.json` `bandage` effects `health: 25` (player). `medkit` 70.
- `game_zombie/src/lib.rs` `mod flowfield_scan;` is private. `game_zombie/src/lib.rs` is LEAD-only.
- Team pass: `frame_team.rs` (not horse). Dog: `dog_view.rs`.

## Shared names & signatures (parallel tasks must match EXACTLY)
Lead-added to `HorseSim` (`rotland/src/horse_view/sim.rs`) BEFORE wave 2, nobody else edits that file in R53: `pub danger: HorseHealth`, `pub danger_cfg: DangerConfig`, `pub danger_events: Vec<HorseEvent>`, `pub throw_pending: bool`, `pub zombie_clear: bool`, `pub getup_s: f32`.
Lead-added module root `rotland/src/horse_danger.rs` (before wave 2): `pub mod zombie_pass; pub mod react;`. `pub mod notice;` is added before wave 3.
`game_world/src/horses/danger.rs` [R53-02] (pure):
- `pub struct DangerConfig` (`from_repo() -> Result<Self, String>`, `Default`, camelCase from `data/horse_danger.json`).
- `pub enum HorseMood { Calm, Fleeing, Dead }`.
- `pub enum HorseEvent { Hit, BadlyHurt, Thrown, FleeStart, FleeEnd, Died, FedHeal, BandageHeal, BodyGone }` (Copy, PartialEq, Debug).
- `pub struct HorseHealth { pub hp: f32, pub max: f32, pub mood: HorseMood, pub flee_s: f32, pub body_s: f32, pub hurt_clip_cd: f32 }` with `Default` (full hp from config is `HorseHealth::new(&DangerConfig)`).
- `pub fn take_hit(&mut self, dmg: f32, ridden: bool, cfg: &DangerConfig) -> Vec<HorseEvent>` (Dead ignores hits).
- `pub fn tick(&mut self, dt: f32, zombie_within_clear: bool, cfg: &DangerConfig) -> Vec<HorseEvent>` (flee timer, body timer).
- `pub fn heal_feed(&mut self, cfg) -> Vec<HorseEvent>`; `pub fn heal_bandage(&mut self, cfg) -> Vec<HorseEvent>`.
- `pub fn throw_damage(cfg: &DangerConfig) -> f32`.

`game_zombie/src/horse_target.rs` [R53-05] (pure):
- `pub struct TargetConfig` (`from_repo`, `Default`, from `data/horse_targeting.json`).
- `pub enum ZombieTarget { Player, Horse }`.
- `pub fn pick_target(zombie_xz: [f32; 2], horse_xz: [f32; 2], player_xz: [f32; 2], horse_in_camp: bool, cfg: &TargetConfig) -> ZombieTarget` (Player unless the horse is in range, nearer than the player, and not in camp).
- `pub fn horse_hit_per_second(attack_damage: f32, attack_cooldown: f32) -> f32`; `pub fn in_hit_reach(zombie_xz, horse_xz, cfg) -> bool`.

`game_player/src/riding_weapon.rs` [R53-03] (pure): `pub fn weapon_allowed_on_horse(kind: &str, two_handed: bool) -> bool` (kind "gun" or "melee", not two-handed); `pub fn saddle_blocked_notice() -> &'static str` (text from `data/riding_weapons.json`, the constant is a helper fn loaded with `from_repo` as `RidingWeaponsText`).

`humanoid/src/ride_anim.rs` [R53-04]: `pub const RIDE_AIM_PISTOL: &str = "ride_aim_pistol";`, `pub const RIDE_SWING_1H: &str = "ride_swing_1h";`, `pub fn ride_upper_clip_for(action: RideUpperAction) -> Option<&'static str>` with `pub enum RideUpperAction { None, AimPistol, Swing1h }`.

`rotland/src/app/test_flags/horse.rs` [R53-01]: `HORSE_FLAG_NAMES` = the R52 list + `|danger|hurt|dead|fight`. `--horse-hp=<0-100>` (parse only), `--horse-weapon=pistol|knife|bat|spear` (parse only).

## Data files (new numbers go here; every Rust number gets `// data:` or `// new: DECISIONS 2026-12-03`)
- `data/horse_danger.json` [R53-02]: `badlyHurtBelow` 30, `throwDamage` 10, `getUpSeconds` 1.0, `fleeClearM` 40, `feedHealHp` 10, `bandageHealHp` 60, `bandageItem` "bandage", `deadBodySeconds` 60, `hurtClipCooldownSec` 1.0. Flee minimum uses `horse.json` `fleeSeconds` (do not copy it).
- `data/horse_targeting.json` [R53-05]: `aggroRangeM` 15, `hitRangeM` 2.0, `minAttackCooldownSec` (copy the value of `frame_team.rs:25`, tag it).
- `data/riding_weapons.json` [R53-03]: `blockedNotice` ("Get off to use a two-handed weapon."), `mustBeOnFootNotice` (text for other refusals).
- `data/weapons.json` is READ ONLY in R53 (its `twoHanded` is the truth).

## Rules for R53 helpers
- Gate: `tools/gate.sh --task tasks/<your task>.md` in the FOREGROUND. `--quick` while fixing. Never run `cargo` or the game outside the gate unless your task says so.
- Shared files (`*/src/lib.rs`, `rotland/src/main.rs`, `rotland/src/app/{state,mod}.rs`, `game/tests/all/main.rs`, `game_world/src/horses/mod.rs`, `humanoid/src/lib.rs`, `game_player/src/lib.rs`, `game_zombie/src/lib.rs`, `rotland/src/horse_danger.rs`, `Cargo.toml`) belong to the lead: revert them before commit; list the exact lines in `## Worker notes`.
- Every non-exempt number in `world/`, `game_world/`, `game/`, `game_zombie/`, `game_player/`, `humanoid/` and `rotland/` gets a source tag.
- Commit once to your own branch (`git add <your files>`); never push; never touch `main`, `.commandcode/`, `model`.
- Tests must be able to FAIL. Show the failing case first (one line in Worker notes).
- Pictures: every pose or model task takes the pictures named in its task, and you look at every one. Report what you saw, not what you expected.
- No sounds, ever. No monitors, no background waits. No game run longer than 3 minutes (the owner tests by playing).
- Never write to real save folders (`~/.local/share/godot/...`, `~/.local/share/rotland-rust`). Use `--save-dir=/tmp/<r53>-saves`.
- Detail first: average FPS of the changed scene at least 20 at 1080p. Terrain and grass stay green.
