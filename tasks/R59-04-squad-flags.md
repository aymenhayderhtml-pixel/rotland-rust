# R59-04: test flags for HP, a downed recruit, stable and kennel poses, and the pen run judge (wave 1)

Wave 1. Read first: `tasks/R59-common.md`, `rotland/src/app/test_flags/mod.rs` (`TestFlags` fields and `from_args`; it is 324 lines: add only a few lines there), `rotland/src/app/test_flags/camp_pose.rs` (the CampPose enum and `camp_pose_xz`), `rotland/src/app/test_flags/apply.rs` (`apply_startup`), `rotland/src/app/test_flags/tick.rs` (the print-and-quit block; see how R58 `camp_night_run` is reported), `rotland/src/app/test_flags/camp_night.rs` (the R58 judge: copy its style), `rotland/src/app/test_flags/recruits.rs` (existing recruit flags, 53 lines), `rotland/src/app/test_flags/horse.rs` (horse flags, first 80 lines).

Test: squad_flag

Files: rotland/src/app/test_flags/pen_run.rs, rotland/src/app/test_flags/pen_run_tests.rs, rotland/src/app/test_flags/squad_flags.rs, rotland/src/app/test_flags/squad_flags_tests.rs, rotland/src/app/test_flags/mod.rs, rotland/src/app/test_flags/apply.rs, rotland/src/app/test_flags/tick.rs, rotland/src/app/test_flags/camp_pose.rs, rotland/src/app/test_flags/camp_pen_pose.rs, tasks/R59-04-squad-flags.md

## Goal
Flags that let every helper take pictures and run the pen scripted check early: set the horse or dog HP, make the first hired recruit go down, and show the stable or kennel camp pose. The pen run judge is pure and is fed per frame by R59-05. Uses only existing APIs, so this compiles before the pen models and rules merge.

## Do
1. `squad_flags.rs` (NEW, under 180 lines): `pub fn parse_hp_frac(raw: &str) -> Option<f32>` (a number 0.0..=1.0, else None); `pub fn parse_pen_run(raw: &str) -> Option<PenAnimal>` with `pub enum PenAnimal { Horse, Dog }` (case-insensitive `horse` / `dog`); `pub const PEN_RUN_NAMES: &str = "horse|dog";`. Only these parsers live here.
2. `mod.rs`: `TestFlags` gets `horse_hp_frac: Option<f32>`, `dog_hp_frac: Option<f32>`, `downed_recruit: bool`, `pen_run: Option<PenAnimal>`, `pen_run_state: Option<PenRun>` (doc comments like the others). `from_args`: parse `--horse-hp`, `--dog-hp` (bad value: `log::warn!`), `--downed-recruit` (a bare flag), `--pen-run` (unknown: warn with `PEN_RUN_NAMES`). `pen_run_state = pen_run.map(PenRun::new)`. Keep the `from_args` addition to about 20 lines; put new logic in the new files.
3. `apply.rs` (`apply_startup`, after the existing horse and camp setup): if `horse_hp_frac` is Some and a tamed horse exists in `play.play` (look how `--horse=` flags find it), set the horse's HP to `max * frac` using the danger/health API already used by `horse_care_play/heal.rs`. Same for `dog_hp_frac` with `Dogs::dog_mut().health_mut()` (game_world/src/dogs/manager.rs:63), `set_health`-style: `Health` has `current`/`max`; use the existing setter pattern in the code. If `downed_recruit` and a hired recruit exists: call the existing squad damage path (`CompanionSquad::damage(id, 9999.0, &mut events)`, squad.rs `:158`) on the first hired member, so that member is downed at start. Print nothing; a missing animal logs one `log::warn!`.
4. `camp_pose.rs`: add `CampPose::Stable` ("stable") and `CampPose::Kennel` ("kennel") to the enum, the parser, and the name function. Their `camp_pose_xz` position: read `stableOffset`/`stableYaw` and `kennelOffset`/`kennelYaw` from `data/camp_layout.json` with `serde_json::Value` (the keys are added by R59-01; if the keys are missing, return None and log one warn, so the code compiles before 01 merges). Place the camera 9 m out from the pen, looking at it, same yaw convention as the other poses. Write the offset read in a new file `camp_pen_pose.rs` (NEW, under 120 lines) so `camp_pose.rs` only gets the match arms.
5. `pen_run.rs` (NEW, under 220 lines), pure, copy the style of `camp_night.rs`: `pub struct PenRun { pub animal: PenAnimal, pub elapsed: f32, pub attack_seen: bool, pub inside_seen: bool, pub bitten_inside: bool, pub out_seen: bool, pub hp_before: Option<f32>, pub hp_after: f32, pub reported: bool, done: bool }` with:
   - `pub fn new(animal: PenAnimal) -> Self`.
   - `pub fn step(&mut self, dt: f32, attack_active: bool, inside_pen: bool, bitten_while_inside: bool, hp: f32, max: f32)`: adds dt; first frame with `attack_active` sets `attack_seen` and `hp_before = Some(hp)`; `inside_seen |= inside_pen && attack_active`; `bitten_inside |= bitten_while_inside && inside_pen`; after `inside_seen`, `out_seen |= !inside_pen && !attack_active`; `hp_after = hp`. Done when `out_seen` (after the attack ended and the animal left the pen), or `elapsed >= RUN_LIMIT_S`.
   - `pub fn verdict(&self) -> Result<(), String>`: needs `attack_seen`; `inside_seen` ("animal never went into its pen"); `!bitten_inside` ("animal was bitten inside the pen"); `hp_after > hp_before` ("animal did not heal in the pen") when the start HP was below max (`hp_before < max`; store `max` in the run).
   - `pub fn report(&self) -> Vec<String>`: `pen run: animal=<horse|dog> t=<s:.1> inside=<bool> bitten_inside=<bool> hp=<before:.0>-><after:.0>` and `pen run: PASS` or `pen run: FAIL: <why>`.
   - Consts `RUN_LIMIT_S: f32 = 150.0` (`// new: DECISIONS 2026-12-04 (scripted pen run under 3 min)`).
6. `tick.rs`: when `pen_run_state` is done and not reported: print every `report()` line and set `session.quit = true`. The per-frame `step` call comes in R59-05 (do NOT add it here).
7. Old flags keep working. No existing flag changes meaning.

## Tests (`squad_flags_tests.rs` and `pen_run_tests.rs`, NEW)
- `squad_flag_parse_hp_accepts_unit_range_only` (0, 0.4, 1 accepted; -0.1, 1.5, "x" rejected).
- `squad_flag_parse_pen_run_any_case` ("Horse", "DOG" accepted; "cat" rejected).
- `squad_flag_camp_pose_names_stable_and_kennel` (parse "stable", "kennel"; names round-trip; other names unchanged).
- `squad_flag_pen_run_passes_full_cycle` (attack on, animal inside, hp 20 to 60 of 100, attack off, animal out: PASS).
- `squad_flag_pen_run_fails_when_bitten_inside` (verdict has the bitten text).
- `squad_flag_pen_run_fails_without_attack` (150 s with no attack: "no attack").
- `squad_flag_pen_run_no_heal_fails` (hp unchanged while hurt: "did not heal").
- `squad_flag_pen_run_report_two_lines` (2 lines starting `pen run:`).
- `squad_flag_from_args_parses_all_new_flags` (`--horse-hp=0.4 --dog-hp=0.5 --downed-recruit --pen-run=dog` on `TestFlags::from_args`).

## Do not
- No new sim code. No camp, world or game_camp logic. Do not touch `rotland/src/app/state.rs`, `main.rs`, `app/mod.rs`.
- Do not run the game (R59-06 takes the pictures). No sounds.

## How to see it (after R59-05)
`flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/r59-saves --camp-levels=1,0,0,0,0 --camp-night=probe --hour=21 --camp-pose=stable --horse-hp=0.4 --pen-run=horse --seconds=170`

## Worker notes
(fill: files, the flags, the `pen run:` text, whether the pose data keys were missing at test time, shared lines, test names)
