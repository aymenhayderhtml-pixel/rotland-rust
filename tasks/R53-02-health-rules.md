# R53-02: pure horse health rules (hit, badly hurt, flee, throw, death, heal)

Wave 1 (pure, compiles alone). Read first: `tasks/R53-common.md` (Shared names, Data files, Owner choices), `game_world/src/horses/config.rs` (how `HorseConfig::from_repo` reads `data/horse.json`, copy that pattern), `game_core/src/health.rs` (`Health`, `take_damage`, `heal`), `game_world/src/horses/mod.rs` (module list, do not edit it: lead adds `pub mod danger;`).

Test: horse_danger

Files: game_world/src/horses/danger.rs, data/horse_danger.json, game/tests/all/horse_danger_tests.rs, tasks/R53-02-health-rules.md

## Goal
A pure state machine for one horse's health and mood, with no game code. Every later R53 task calls it. It returns `HorseEvent`s; it never builds text.

## Do
1. `data/horse_danger.json` with a `_why` block (source: `DECISIONS 2026-12-03 (R53 danger)`, owner choices in `tasks/R53-common.md`), and these keys: `badlyHurtBelow` 30, `throwDamage` 10, `getUpSeconds` 1.0, `fleeClearM` 40, `feedHealHp` 10, `bandageHealHp` 60, `bandageItem` "bandage", `deadBodySeconds` 60, `hurtClipCooldownSec` 1.0. Do NOT copy `fleeSeconds`: read it from `data/horse.json` (`fleeSeconds` 6.0) in `DangerConfig::from_repo`, and `maxHealth` from `data/horse.json` too.
2. `danger.rs`:
   - `DangerConfig` (`from_repo`, `Default`, a test that the file's numbers load). Fields hold the numbers above plus `flee_seconds` and `max_health` from `horse.json`.
   - `HorseMood { Calm, Fleeing, Dead }`, `HorseEvent { Hit, BadlyHurt, Thrown, FleeStart, FleeEnd, Died, FedHeal, BandageHeal, BodyGone }` (Copy, Debug, PartialEq).
   - `HorseHealth { hp, max, mood, flee_s, body_s, hurt_clip_cd }` with `Default` (hp 0, Calm; the caller uses `HorseHealth::new(&cfg)` for full health).
   - `take_hit(dmg, ridden, cfg) -> Vec<HorseEvent>`: Dead ignores it. Otherwise hp -= dmg (min 0). Events: `Hit` (always, the caller shows the hurt clip only when `hurt_clip_cd` is 0; set `hurt_clip_cd = hurtClipCooldownSec` on each hit). If the hp was above `badlyHurtBelow` and is now at or below it: `BadlyHurt`, and mood becomes Fleeing with `flee_s = 0` and `FleeStart`; if `ridden`, also `Thrown`. If hp is 0: mood Dead, `body_s = deadBodySeconds`, `Died`. A Fleeing horse that is hit again stays Fleeing and keeps its timer.
   - `tick(dt, zombie_within_clear, cfg) -> Vec<HorseEvent>`: counts down `hurt_clip_cd`. Fleeing: `flee_s += dt`; when `flee_s >= flee_seconds` AND `zombie_within_clear` is false, mood Calm and `FleeEnd`. Dead: `body_s -= dt`; at 0 emit `BodyGone` once (mood stays Dead forever).
   - `heal_feed(cfg)`: hp += `feedHealHp`, capped at max; event `FedHeal`. A Dead horse is not healed (returns empty). Healing a Fleeing horse does not stop the flee.
   - `heal_bandage(cfg)`: same with `bandageHealHp` and `BandageHeal`. Same rules.
   - `throw_damage(cfg) -> f32` = `throwDamage`. `get_up_seconds(cfg) -> f32` = `getUpSeconds` (add these to `DangerConfig`).
   - `is_dead`, `is_fleeing`, `hp_fraction`. All pure.
   - `HorseHealth::from_saved(hp, dead, flee_s)` and the reverse (`to_saved`), so R53-09 can save it. A saved `dead` true gives Dead with `body_s` 0 (the body is gone after a load).
3. Every Rust number gets `// data: horse_danger.json <key>` or `// data: horse.json <key>`. The only literal allowed without a tag: 0.0 and 1.0 used as "zero" and "one".
4. Tests (`game/tests/all/horse_danger_tests.rs`, must be able to FAIL):
   - full hp 100, one hit of 60 ridden: hp 40 (above 30), events exactly `[Hit]`, mood Calm;
   - hit of 80 ridden from 100: events contain `Hit`, `BadlyHurt`, `Thrown`, `FleeStart` in that order, mood Fleeing;
   - the same hit unridden: no `Thrown`;
   - a hit of 100 at once: `Died`, mood Dead, `body_s` = 60, and `tick(61.0)` gives `BodyGone` once, then nothing;
   - a Dead horse ignores `take_hit` and `heal_feed`;
   - flee: after 6 s with a zombie at 10 m (`zombie_within_clear` false) the horse stays Fleeing; with the zombie gone it returns to Calm and emits `FleeEnd`. (Pass `zombie_within_clear = true` while a zombie is within 40 m.)
   - heal: hp 25 + `feedHealHp` = 35; hp 95 + bandage = 100 (capped); a Fleeing horse healed stays Fleeing.
   - the saved round trip: `from_saved(to_saved)` keeps hp, mood and flee_s; a saved dead horse is Dead.
   - `DangerConfig::from_repo()` loads `badlyHurtBelow` 30 and `fleeSeconds` 6.0 (from horse.json).

## Required checks
- `tools/gate.sh --task tasks/R53-02-health-rules.md` in the FOREGROUND until `GATE: PASS`.
- No pictures. No game run.

## Do NOT touch
`game_world/src/horses/mod.rs` (lead adds `pub mod danger;`), `game_world/src/horses/save.rs` (R53-09), `game_world/src/horses/config.rs`, `game_world/src/horses/state.rs`, `rotland/`, `game/src/`, `game_core/`, `data/horse.json`, `docs/`, `*/src/lib.rs`, `.commandcode/`, `model`.

## Worker notes
- Built: `game_world/src/horses/danger.rs` (DangerConfig, HorseMood, HorseEvent, HorseHealth, take_hit, tick, heal_feed, heal_bandage, throw_damage, get_up_seconds, from_saved, to_saved) and `data/horse_danger.json`. Tests: `game/tests/all/horse_danger_tests.rs` (15 tests, all named `horse_danger_*`).
- Shared lines the lead must add (I added them only to run the gate, then reverted them):
  - `game_world/src/horses/mod.rs`: add `pub mod danger;`
  - `game/tests/all/main.rs`: add `mod horse_danger_tests;`
- Signature changes from the common brief (lead please note):
  - `HorseHealth::from_saved(hp, dead, flee_s, cfg: &DangerConfig)` takes `cfg` too (it needs max). The common brief listed only three args.
  - `throw_damage(cfg)` and `get_up_seconds(cfg)` are free functions (as in the shared names), not methods.
  - `to_saved(&self) -> (f32, bool, f32)` returns (hp, dead, flee_s).
  - `DangerConfig::from_repo()` reads `fleeSeconds` and `maxHealth` from `HorseConfig::from_repo()` (`data/horse.json`), not from the danger file.
- Rules I chose (not in the brief):
  - A hit that brings hp to 0 gives only `Hit` + `Died` (no `BadlyHurt`, `Thrown`, `FleeStart`). A dead horse does not flee and is not thrown from.
  - A saved horse is Fleeing only if `flee_s > 0`. A horse that was fleeing with 0 s saved loads as Calm.
  - `BodyGone` needs `body_s > 0` before the tick, so `deadBodySeconds` must be > 0 (validated).
- Failing case seen first: `from_saved` test wanted a mutable binding (clippy error); fixed. The `hp_fraction` unused warning was fixed by a test that calls it.
- Gate: clippy PASS, test PASS (2293 passed, filter horse_danger 15 passed), numbers PASS, unused PASS. scope FAIL only on the two shared lines above (expected; they must be added by the lead). Final line: `GATE: FAIL (checks)`.
- Needed `assets/models.pack` copied into this worktree for the full suite (it is gitignored, not committed).
- Not run: no pictures, no game run (none asked).

## Gate report
- date: 2026-12-03
- base: main
- files changed (6): data/horse_danger.json, game/tests/all/horse_danger_tests.rs, game/tests/all/main.rs, game_world/src/horses/danger.rs, game_world/src/horses/mod.rs, tasks/R53-02-health-rules.md
- tests passed: 2293
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
