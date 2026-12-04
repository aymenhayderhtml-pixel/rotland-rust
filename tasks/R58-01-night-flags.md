# R58-01: camp night test flags, wall HP flag, scripted siege run (pure)

Wave 1. Read first: `tasks/R58-common.md`, `rotland/src/app/test_flags/mod.rs` (whole: `TestFlags`, `from_args`, `camp_pose` parse at `:229-235`), `rotland/src/app/test_flags/camp_pose.rs` (flag style), `rotland/src/app/test_flags/apply.rs:26-110` (`apply_startup`), `rotland/src/app/test_flags/tick.rs` (the `--horse=scare` print-and-quit block), `rotland/src/horse_tame_play/scare_run.rs:240-265` (report style), `rotland/src/camp.rs:60-100` (`Camp::new`), `rotland/src/camp/persist.rs:86-101`, `rotland/src/camp/tests.rs:1-10`.

Test: camp_night_flag

Files: rotland/src/app/test_flags/camp_night.rs, rotland/src/app/test_flags/camp_night_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/tick.rs, rotland/src/camp.rs, rotland/src/camp/persist.rs, rotland/src/camp/tests.rs, tasks/R58-01-night-flags.md

## Goal
Flags and a pure scripted-run judge, so the siege test (under 3 min) and the wall-look pictures work as soon as wiring lands. This task uses only code that exists today; R58-06 feeds the run each frame.

## Do
1. `test_flags/camp_night.rs` (NEW, under 220 lines):
   - `pub enum CampNightFlag { Warn, Probe, Siege, Breach, SiegeView }` (derive Clone, Copy, Debug, PartialEq, Eq) with `parse(&str) -> Option<Self>` (case-insensitive; `siege_view`) and `key(self) -> &'static str`. `pub const CAMP_NIGHT_FLAG_NAMES: &str = "warn|probe|siege|breach|siege_view";`
   - `pub fn parse_wall_hp(raw: &str) -> Option<f32>`: a number 0.0..=1.0, else None.
   - `pub fn start_wall_frac(flag: Option<CampNightFlag>, wall_hp: Option<f32>) -> Option<f32>`: `wall_hp` if given; else `Some(0.05)` for `Breach` (`// new: DECISIONS 2026-12-04 (breach test starts at 5% walls)`); else None.
   - `pub struct CampNightRun` (derive Clone, Debug, PartialEq): pub fields `flag`, `elapsed: f32`, `attack_seen: bool`, `max_attackers: usize`, `hp_start: Option<f32>`, `hp_min: f32`, `wall_max: f32`, `repair_asked: bool`, `repair_done: bool`, `hp_before_repair: f32`, `hp_after_repair: f32`, `breached_seen: bool`, `traders_closed_seen: bool`, `reported: bool`; private `done: bool`.
   - Consts: `RUN_LIMIT_S: f32 = 150.0` (`// new: DECISIONS 2026-12-04 (scripted siege under 3 min)`), `REPAIR_AFTER_DROP_FRAC: f32 = 0.1` (same tag, why: repair once walls lost 10%).
   - `pub fn new(flag: CampNightFlag) -> Option<Self>`: Some only for Probe, Siege, Breach.
   - `pub fn step(&mut self, dt: f32, attack_active: bool, attackers: usize, wall_hp: f32, wall_max: f32, traders_open: bool)`: adds dt; on the first frame with `attack_active` sets `attack_seen` and `hp_start = Some(wall_hp)`; tracks `max_attackers`, `hp_min`, `wall_max`; `breached_seen |= wall_max > 0.0 && wall_hp <= 0.0 && attack_seen`; `traders_closed_seen |= !traders_open`; Siege: when `hp_start - wall_hp >= REPAIR_AFTER_DROP_FRAC * wall_max` and not asked, set `repair_asked`. Done when: Siege and `repair_done`; Probe and `attack_seen && !attack_active`; Breach and `traders_closed_seen`; or `elapsed >= RUN_LIMIT_S`.
   - `pub fn wants_repair(&self) -> bool` (`repair_asked && !repair_done`), `pub fn note_repair(&mut self, hp_before: f32, hp_after: f32)`, `pub fn is_done(&self) -> bool`.
   - `pub fn verdict(&self) -> Result<(), String>`: all need `attack_seen` and `max_attackers >= 1`. Siege: also a drop of at least 10% of max and `repair_done && hp_after_repair > hp_before_repair`. Probe: also `!breached_seen`. Breach: `breached_seen && traders_closed_seen`. Fail text names the first missing thing, e.g. `"no attack in 150 s"`, `"walls did not lose 10%"`, `"repair did not raise wall HP"`.
   - `pub fn report(&self) -> Vec<String>`: line 1 `camp night: mode=<key> t=<s:.1> attackers=<n> hp_start=<.0> hp_min=<.0> repair=<before:.0>-><after:.0> breached=<bool> traders_closed=<bool>`, line 2 `camp night: PASS` or `camp night: FAIL: <why>`.
2. `test_flags/mod.rs`: `mod camp_night;`, `#[cfg(test)] mod camp_night_tests;`, `pub(crate) use camp_night::{CampNightFlag, CampNightRun, CAMP_NIGHT_FLAG_NAMES};`. New `TestFlags` fields: `camp_night: Option<CampNightFlag>`, `wall_hp_frac: Option<f32>`, `camp_night_run: Option<CampNightRun>` (doc comments like the others). In `from_args`: parse `--camp-night` (unknown: `log::warn!` with the names, like `--camp-pose`) and `--wall-hp` (bad value: warn); `wall_hp_frac = start_wall_frac(camp_night, parsed)`; `camp_night_run = camp_night.and_then(CampNightRun::new)`. Keep it to ~15 lines here (mod.rs is ~295 lines).
3. `test_flags/apply.rs` (`apply_startup`, next to the camp pose call): if `wall_hp_frac` is Some and `play.play` exists: `let max = p.camp.effects().wall_hp_max; p.camp.upgrades.wall_hp = max * frac;`.
4. `test_flags/tick.rs` (`tick_timers`, after the scare block): when `session.test_flags.camp_night_run` is Some, `is_done()` and not `reported`: set `reported`, `println!` every `report()` line, `session.quit = true`. (R58-06 adds the per-frame `step` call above it.)
5. `--camp-levels` wall HP fix: in `rotland/src/camp.rs` add a private `fn fill_override_walls(state: &mut CampUpgradeState, cfg: &CampUpgradesConfig)`: if `walls_level > 0 && wall_hp <= 0.0`, set `wall_hp = cfg.effects(state).wall_hp_max`. Call it right after the override levels are set in `Camp::new` (`:67-73`) and in `load_from` (`persist.rs:94-100`, inside the override `if`).

## Tests
- `camp_night_tests.rs`: parse every name in any case, rejects `"night"`; `parse_wall_hp` accepts 0, 0.4, 1 and rejects -0.1, 1.5, "x"; `start_wall_frac` (Breach default 0.05, explicit value wins, Siege none); `new` is None for Warn and SiegeView; Siege run: step with no attack 150 s -> done, FAIL "no attack"; Siege run: attack, hp 500 -> 440 asks repair, `note_repair(440, 565)` -> done, PASS; drop under 10% never asks repair; Probe PASS when the attack ends without breach; Breach PASS needs traders closed; `report()` has 2 lines starting `camp night:`.
- `rotland/src/camp/tests.rs`: `camp_night_flag_override_fills_wall_hp` (level 2, hp 0 -> 1200 from data; level 0 stays 0; hp 300 stays 300). Do NOT use `set_override_levels` (global, other tests run in parallel): call `fill_override_walls` directly.

## Do not
- Do not touch `rotland/src/app/state.rs`, `main.rs`, `app/mod.rs`, `game_camp/`, `world/`.
- Do not run the game (R58-08 runs the pictures). No sounds.

## How to see it (after R58-06/07)
`flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/r58-saves --camp-levels=1,0,0,0,0 --camp-night=siege --hour=21 --camp-pose=inside --give=wood:20 --seconds=170`

## Worker notes
- Files changed:
  - `rotland/src/app/test_flags/camp_night.rs`: `CampNightFlag` (`Warn`, `Probe`, `Siege`, `Breach`, `SiegeView`), `CAMP_NIGHT_FLAG_NAMES`, `parse_wall_hp`, `start_wall_frac`, `CampNightRun` (`new`, `step`, `wants_repair`, `note_repair`, `is_done`, `verdict`, `report`).
  - `rotland/src/app/test_flags/camp_night_tests.rs`: unit tests for flag parsing, wall HP parsing, start fractions, siege/probe/breach scripted run logic, and `TestFlags::from_args`.
  - `rotland/src/app/test_flags/mod.rs`: added `camp_night`, `wall_hp_frac`, `camp_night_run` to `TestFlags` and parsed `--camp-night` / `--wall-hp` in `from_args`.
  - `rotland/src/app/test_flags/apply.rs`: applies `wall_hp_frac` to `p.camp.upgrades.wall_hp` at startup when `play.play` is present.
  - `rotland/src/app/test_flags/tick.rs`: prints `CampNightRun::report()` once and sets `session.quit = true` when `camp_night_run` finishes.
  - `rotland/src/camp.rs` & `rotland/src/camp/persist.rs`: added private `fill_override_walls` and called it after `--camp-levels` override in `Camp::new` and `Camp::load_from`.
  - `rotland/src/camp/tests.rs`: added `camp_night_flag_override_fills_wall_hp`.
- `TestFlags` fields added: `camp_night: Option<CampNightFlag>`, `wall_hp_frac: Option<f32>`, `camp_night_run: Option<CampNightRun>`.
- Shared lines: none (this task owns all edited files).
- Test names:
  - `camp_night_flag_parse_accepts_any_case_and_rejects_other`
  - `camp_night_flag_parse_wall_hp_accepts_unit_range_only`
  - `camp_night_flag_start_wall_frac_and_new_rules`
  - `camp_night_flag_siege_timeout_fails_with_no_attack`
  - `camp_night_flag_siege_passes_after_drop_and_repair`
  - `camp_night_flag_probe_passes_when_attack_ends_without_breach`
  - `camp_night_flag_breach_needs_traders_closed`
  - `camp_night_flag_from_args_parses_night_and_wall_hp`
  - `camp_night_flag_override_fills_wall_hp`
- Open questions: none.

## Gate report
- date: 2026-12-04
- base: main
- files changed (9): rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/camp_night.rs, rotland/src/app/test_flags/camp_night_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/tick.rs, rotland/src/camp/persist.rs, rotland/src/camp.rs, rotland/src/camp/tests.rs, tasks/R58-01-night-flags.md
- tests passed: 2556
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
