# R59-02: pen rules (pure): zone, dog safe in kennel, pen heal, dog bite number to data

Wave 1. Read first: `tasks/R59-common.md`, `game_world/src/dogs/combat.rs` (whole: `take_bites_from_zombies` `:248-279`, bite `:232`), `game_world/src/dogs/config.rs` (`DogConfigData`, `from_repo` `:111`), `data/dog.json`, `game_world/src/dogs/manager.rs:254-275` (`targets`), `game_world/src/dogs/dog_update.rs` (the `step` call), `game_world/src/horses/danger.rs:240-265` (`heal_feed`, `heal_bandage`, `heal_by`) and `:60-75` (`from_repo`), `data/horse_danger.json`, `game_world/src/lib.rs` (module list only).

Test: pen_rules

Files: game_world/src/pens/mod.rs, game_world/src/pens/pen_box.rs, game_world/src/pens/heal.rs, game_world/src/dogs/combat.rs, game_world/src/dogs/config.rs, game_world/src/dogs/manager.rs, game_world/src/horses/danger.rs, data/dog.json, data/horse_danger.json, game/tests/all/pen_rules_tests.rs, tasks/R59-02-pen-rules.md

## Goal
Pure rules the wiring can call: a rectangle "pen" test, a dog that cannot be bitten while in its kennel, a per-second heal for animals in a pen, and the zombie bite number moved out of code into `data/dog.json`. No camp, no UI, no walking.

## Do
1. `game_world/src/pens/pen_box.rs` (NEW, under 120 lines): `pub struct PenBox { centre: Vec2, half: Vec2, yaw: f32 }` (derive Clone, Copy, Debug, PartialEq). `PenBox::new(centre: Vec2, half: Vec2, yaw: f32) -> Self`. `PenBox::contains(&self, p: Vec3) -> bool`: rotate `(p.x - centre.x, p.z - centre.y)` by `-yaw` with the Godot convention (`game/AGENTS.md` rule 7: forward `(-sin yaw, -cos yaw)`; use the same rotation the world uses for `SettlementSite::local`, see `world/src/settlement.rs:98-102`), then check `|x| <= half.x && |z| <= half.y`. Ignore y.
2. `game_world/src/pens/heal.rs` (NEW, under 80 lines): `pub fn pen_heal(hp: f32, max: f32, per_second: f32, dt: f32) -> f32`: returns `(hp + per_second * dt).min(max)` for `hp > 0` and finite inputs; a dead animal (`hp <= 0`) stays at 0; `dt` or `per_second` negative or not finite gives `hp` back unchanged.
3. `game_world/src/pens/mod.rs` (NEW, under 40 lines): `mod pen_box; mod heal; pub use pen_box::PenBox; pub use heal::pen_heal;`. The `mod pens;` line in `game_world/src/lib.rs` is a LEAD shared line: add it only to run the gate, revert, and write it in Worker notes.
4. `data/dog.json`: add `"zombieBiteDamage": 10` (the value of the literal at `combat.rs:268`) and `"penHealPerSecond": 4` (new: DECISIONS 2026-12-04, dog max 80 so about 20 s from zero). Add both fields to `DogConfigData` (`config.rs`, serde default `10.0` and `4.0`), and replace the literal `amount: 10.0` in `combat.rs:268` with `cfg.zombie_bite_damage`.
5. `game_world/src/dogs/combat.rs` and `dogs/manager.rs`: a dog in its kennel cannot be bitten. Add `pub fn set_in_kennel(&mut self, in_kennel: bool)` to `Dogs` (manager.rs) and store the flag on the combat state (`DogCombat`). `take_bites_from_zombies` returns early when the flag is set. `Dogs::targets()` (`manager.rs:254`) leaves out a dog that is in its kennel. A dog in the kennel is still able to bite zombies that come close (its own bite stays on). Keep the flag out of the save (default false; it is set each frame by the wiring).
6. `data/horse_danger.json`: add `"stableHealPerSecond": 3` (new: DECISIONS 2026-12-04; horse max 100). Add `stable_heal_per_second: f32` to `DangerConfig` (serde default 3.0).
7. `game_world/src/horses/danger.rs`: add `pub fn stable_heal_tick(&mut self, cfg: &DangerConfig, dt: f32)` on the same struct as `heal_feed`: `pen_heal` on its HP, using `cfg.stable_heal_per_second`. It must not heal a dead horse and must not revive it. Do NOT change `heal_feed`/`heal_bandage` (existing numbers, existing tests).
8. Keep every file under 300 lines. `combat.rs` is 285 lines: keep the change small; move new helpers into `pens/` if needed.

## Tests (`game/tests/all/pen_rules_tests.rs`, NEW; add `mod pen_rules_tests;` to `game/tests/all/main.rs` only for the gate, then revert and write it in Worker notes)
- `pen_rules_box_contains_centre_and_edges` (inside at the centre, at the edge; outside by 0.01 m).
- `pen_rules_box_respects_yaw` (a 4 m by 2 m box at yaw PI/2 includes the point 1.5 m along world x and excludes 1.5 m along world z).
- `pen_rules_heal_caps_at_max_and_ignores_dead` (hp 78, max 80, rate 4, dt 1 gives 80; hp 0 stays 0; NaN dt gives hp back).
- `pen_rules_dog_bite_number_from_data` (`DogConfigData::default()` or the loaded file has `zombie_bite_damage == 10.0`; a second check that the bite happens with the value from config).
- `pen_rules_dog_in_kennel_is_not_bitten` (a zombie in bite range, `set_in_kennel(true)`: no bite; `set_in_kennel(false)`: bite).
- `pen_rules_dog_in_kennel_not_a_target` (`targets()` count drops by one when in kennel).
- `pen_rules_dog_old_save_loads_with_defaults` (a dog save JSON without the new fields loads; the flag is false).
- `pen_rules_horse_stable_heal_tick` (hp 40 of 100, 2 s, with `stable_heal_per_second` 3 gives 46; dead horse stays dead; `heal_feed` unchanged).
- `pen_rules_horse_danger_config_default_without_key` (horse_danger JSON without the new key loads with 3.0).

## Do not
- No walking, no AI mode, no camp code, no UI. Do not touch `rotland/`. No sounds.
- Do not change `DogMode` (wiring owns that). Do not change horse targeting (`horse_target.rs` is correct as is).

## How to see it
Not visible until R59-05 wiring. Tests only.

## Worker notes
- Files: new `game_world/src/pens/{mod,pen_box,heal}.rs`; edited `game_world/src/dogs/{combat,config,manager}.rs`, `game_world/src/horses/danger.rs`, `data/dog.json`, `data/horse_danger.json`; new `game/tests/all/pen_rules_tests.rs`.
- New data keys: `data/dog.json` `zombieBiteDamage` 10 (was the literal in combat.rs), `penHealPerSecond` 4 (new: DECISIONS 2026-12-04). `data/horse_danger.json` `stableHealPerSecond` 3 (new: DECISIONS 2026-12-04). Serde defaults in code match (10, 4, 3). Old config without the keys loads (test checks it).
- New API: `Dogs::set_in_kennel(bool)` (sets `DogCombat.in_kennel`, not saved); `Dogs::targets()` skips a dog in kennel; `take_bites_from_zombies` returns early in kennel (the dog's own bite still works). `HorseHealth::stable_heal_tick(&DangerConfig, dt)` (the struct with `heal_feed` is `HorseHealth`, not `HorseDanger`). `DangerConfig.stable_heal_per_second`.
- Shared lines (LEAD): both were added only for the gate and then REVERTED before commit. The lead must add them: `game_world/src/lib.rs` line `pub mod pens;` (needed: `horses/danger.rs` calls `crate::pens::pen_heal`; without it the crate does not build), and `game/tests/all/main.rs` line `mod pen_rules_tests;` (without it the 9 tests do not run).
- Test names: pen_rules_box_contains_centre_and_edges, pen_rules_box_respects_yaw, pen_rules_heal_caps_at_max_and_ignores_dead, pen_rules_dog_bite_number_from_data, pen_rules_dog_in_kennel_is_not_bitten, pen_rules_dog_in_kennel_not_a_target, pen_rules_dog_old_save_loads_with_defaults (checks old config JSON; the kennel flag is not in the save, so no save file change), pen_rules_horse_stable_heal_tick, pen_rules_horse_danger_config_default_without_key. All 9 pass.
- Brief mismatch: the brief's yaw test said a 4 m x 2 m box at PI/2 includes 1.5 m along world x. With the `SettlementSite::local` rule the long side runs along world z, so the test checks the opposite (inside along z, outside along x). Code follows the stated convention.
- Dog save: `DogCombat` is not serialized, so no old-save risk. Not checked against a real save file.
- Gate: full run gives clippy PASS, 2618 tests PASS, numbers PASS, unused PASS. Only scope FAILS, because of the two shared lines above. `assets/models.pack` was copied from main into this worktree for the tests (it is git-ignored).

## Gate report
- date: 2026-12-04
- base: main
- files changed (13): data/dog.json, data/horse_danger.json, game/tests/all/main.rs, game/tests/all/pen_rules_tests.rs, game_world/src/dogs/combat.rs, game_world/src/dogs/config.rs, game_world/src/dogs/manager.rs, game_world/src/horses/danger.rs, game_world/src/lib.rs, game_world/src/pens/heal.rs, game_world/src/pens/mod.rs, game_world/src/pens/pen_box.rs, tasks/R59-02-pen-rules.md
- tests passed: 2618
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
