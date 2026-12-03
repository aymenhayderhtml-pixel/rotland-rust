# R53-09: healing by feed and bandage, horse health on the prompt, notices, save and load

Wave 3 (needs waves 1-2). Read first: `tasks/R53-common.md` (Lead defaults: Heal, Save, Events), `game_world/src/horses/save.rs` (whole file, 111+ lines: `HorseRecord` lines 19-35, `default_fed`, `to_save_with_care` line 89, `from_save` line 111), `rotland/src/horse_save.rs` (`to_extra`, `restore`), `rotland/src/horse_care_play.rs` and `rotland/src/horse_care_play/` (the E feed path; `try_feed` in `game_world/src/horses/care.rs`), `game_world/src/horses/care.rs` (`try_feed`, `try_saddle` signatures; READ ONLY here unless a line is needed), `rotland/src/horse_tame_play/prompt.rs` (the prompt text), `rotland/src/horse_danger/react.rs` (R53-07: `danger_events`, `throw_pending`), `data/horse_danger.json` (R53-02 keys; you may add a `notices` block).

Test: horse_heal_save

Files: game_world/src/horses/save.rs, rotland/src/horse_save.rs, rotland/src/horse_care_play.rs (E heal and bandage branch), rotland/src/horse_care_play/tests.rs, rotland/src/horse_tame_play/prompt.rs, rotland/src/horse_danger/notice.rs (new), rotland/src/horse_danger/notice_tests.rs (new), data/horse_danger.json (add a `notices` block only), game/tests/all/horse_danger_save_tests.rs (new), tasks/R53-09-heal-save-hud.md

## Goal
Feeding and bandages heal the horse; the prompt shows its health; events become short notices; health, dead and flee state are saved; old saves load at full health; a dead horse is not a horse for buying or mounting.

## Do
1. Heal (`horse_care_play.rs`, E near the horse, same spot as feed):
   - Food: `try_feed` still gives fed. Also call `sim.danger.heal_feed(cfg)` and push its events. Feed is allowed when `fed < 100 OR hp < max` (new rule: say so; the R52 rule was fed < 100 only). A Dead horse is refused: "The horse is dead".
   - Bandage: if the bag has `bandage` (`data/horse_danger.json` `bandageItem`), remove ONE from the bag, call `heal_bandage`, push events. Refused at full hp: "The horse is not hurt." (no item used). Bag removal uses the same `Inventory` calls as `try_feed`.
   - Pure part (testable): `pub fn try_bandage(hp_full: bool, has_item: bool) -> Result<(), &'static str>` in `horse_danger/notice.rs` or the file that holds the heal rule.
2. Save (`game_world/src/horses/save.rs`): `HorseRecord` gains `#[serde(default = "default_hp")] pub hp: f32` (default = max from `data/horse.json` `maxHealth`, tag `// data: horse.json maxHealth`), `#[serde(default)] pub dead: bool`, `#[serde(default)] pub flee_s: f32`. `to_save_with_care` takes the horse's `HorseHealth` (add one argument; update every caller in `rotland/src/horse_save.rs`). `from_save` reads them. Old records load with hp = max, alive, not fleeing.
   - Rules: a dead record is saved only while its body is still there (`sim.tamed` is Some). On load: `dead: true` means no tamed horse is restored (the body is gone after a load); its wild uid stays in `tamed_wild_ids` (the record's id is still saved in the existing list). Keep the file under 300 lines (split a `save_health.rs` if needed; say so).
3. Restore (`rotland/src/horse_save.rs`): sets `sim.danger` from the record (`HorseHealth::from_saved`), `sim.danger_events` empty, `sim.getup_s` 0.
4. Buying: the dealer's "has a horse" check (`buy_horse(wallet, has_horse, cfg)`, R52) must be `has_horse = sim.tamed.is_some() && !sim.danger.is_dead()`, so after a death the player can buy a new one. Find the caller (`world/src/towns` / `rotland/src/app/frame_world/npc_prompts.rs`) and change only that argument line. Report the line.
5. Notices (`horse_danger/notice.rs`): `pub fn notice_for(event: HorseEvent, cfg: &NoticeText) -> Option<&str>` (text from `data/horse_danger.json` `notices`: `hit` none (too noisy), `badlyHurt` "The horse is badly hurt!", `thrown` "You were thrown!", `fleeStart` "The horse runs away!", `fleeEnd` "The horse is calm again.", `died` "Your horse died.", `bodyGone` "Your horse is gone.", `fedHeal` "The horse eats and feels better.", `bandageHeal` "You bandaged the horse."). Each event becomes at most one toast; the caller drains `sim.danger_events` once per frame (the list is emptied here). Hit and BodyGone at most once per event type per 10 s (a cooldown in the caller).
6. Prompt (`horse_tame_play/prompt.rs`): when the player is within `hudShowRangeM` (`horse.json` 15.0) of a horse, show `Horse health: 45/100` (hp rounded, no decimals). When dead: `Your horse is dead` (no E prompt). Keep the existing prompt lines.
7. Tests (`horse_danger_save_tests.rs` and `notice_tests.rs`, must be able to FAIL):
   - a record with hp 40, flee_s 2.0, dead false round-trips;
   - an R52 record with no hp/dead/flee fields loads with hp = 100, alive, flee_s 0;
   - a dead record loads with no tamed horse but the wild uid stays in `tamed_wild_ids`;
   - `try_bandage(true, true)` is Err, `(false, false)` is Err, `(false, true)` is Ok;
   - `notice_for(Thrown)` is "You were thrown!"; `notice_for(Hit)` is None;
   - feeding at fed 100 and hp 60 is allowed (the new rule); feeding at fed 100 and hp 100 is refused (the R52 refusal stays);
   - `has_horse` is false after death.

## Required checks
- `tools/gate.sh --task tasks/R53-09-heal-save-hud.md` in the FOREGROUND until `GATE: PASS`.
- Save check (no real folders): a copy of an old R52 save from a scratch folder must load (`--save-dir=/tmp/r53-saves`); the real save folder is never opened. The lead runs the copy check; you only write the unit test.
- No pictures in this task (R53-10 takes them).

## Do NOT touch
`rotland/src/horse_danger/react.rs` and `zombie_pass.rs` (R53-06/07), `rotland/src/horse_ride/*`, `rotland/src/app/frame_world/gun.rs`, `rotland/src/app/frame_actors.rs`, `rotland/src/app/render_frame/*`, `rotland/src/horse_view/*`, `rotland/src/app/test_flags/*` (lead, after wave 2), `game_world/src/horses/danger.rs` (read only), `game_world/src/horses/care.rs` (read only unless a line is needed for the feed rule; say so), `docs/`, `*/src/lib.rs`, `.commandcode/`, `model`.

## Worker notes
(filled by the helper: the caller lines changed for `has_horse` and `to_save_with_care`, the new save helper file if any, the feed rule as built, failing case, what was not run)
