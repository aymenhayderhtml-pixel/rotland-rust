# R53-03: one two-handed list (trap 5) and the saddle weapon rule (pure)

Wave 1. Read first: `tasks/R53-common.md` (Two-handed list section), `humanoid/src/weapon.rs` (lines 44-70), `humanoid/tests/two_hand_swing_tests.rs`, `game_player/src/boats/weapon_rule.rs` (the rowing rule, the model), `game_core/src/weapons/mod.rs` (line 87 `two_handed`), `game_player/src/lib.rs` (lead adds `pub mod riding_weapon;`).

Test: weapon_rules

Files: humanoid/src/weapon.rs, humanoid/tests/two_hand_swing_tests.rs, game_player/src/riding_weapon.rs (new), data/riding_weapons.json (new), game/tests/all/riding_weapon_tests.rs (new), tasks/R53-03-weapon-rules.md

## Goal
(a) The pose code uses the SAME two-handed list as the gameplay code (`data/weapons.json` `twoHanded`). (b) A pure rule says which weapons may be used from the saddle.

## Do
1. `humanoid/src/weapon.rs`: `TWO_HANDED_WEAPONS` becomes exactly the 15 ids from `data/weapons.json` `twoHanded: true`: `ak47, army_rifle, axe, bat, bow, crossbow, crowbar, fire_axe, hammer, hunting_rifle, katana, rifle, shotgun, smg, spear` (sorted). Update the doc comment: "Must equal the `twoHanded` ids in data/weapons.json; a test checks it." Do not change any other pose number. If a weapon in the new list has no `weapon_hold_for` entry, say so in Worker notes and keep its default hold (do not invent a hold).
2. `humanoid/tests/two_hand_swing_tests.rs`: new test that reads `data/weapons.json` (`paths::repo_path` if humanoid has that dependency; else `std::fs` with the path from the test's `CARGO_MANIFEST_DIR` parent: check what the crate already does; do not add a dependency without saying so in Worker notes) and asserts the set of `twoHanded: true` top-level ids equals `TWO_HANDED_WEAPONS`. Assert `is_two_handed("spear")`, `is_two_handed("hammer")`, `is_two_handed("bow")` and `!is_two_handed("pistol")`, `!is_two_handed("knife")`, `!is_two_handed("revolver")`.
3. `game_player/src/riding_weapon.rs` (pure):
   - `pub fn weapon_allowed_on_horse(kind: &str, two_handed: bool) -> bool`: true only for kind "gun" or "melee" with `two_handed` false. Kind "bow", "throwable" and anything else: false.
   - `pub struct RidingWeaponText { pub blocked_notice: String }` with `from_repo() -> Result<Self, String>` reading `data/riding_weapons.json` (`paths::repo_path`, the same way `game_player/src/boats/...` loads its json if it does; check, do not guess) and `Default`.
   - `pub fn saddle_refusal(kind: &str, two_handed: bool, text: &RidingWeaponText) -> Option<&str>`: None when allowed, else `Some(&text.blocked_notice)`.
4. `data/riding_weapons.json` with `_why` (source: `DECISIONS 2026-12-03 (R53 saddle fighting)`, owner: "pistol and one-handed melee work from the saddle; two-handed weapons need a get-off") and keys `blockedNotice` "Get off to use a two-handed weapon." and `mustBeOnFootNotice` "Get off to throw or shoot that." (the second key is for bows and grenades; used by R53-08).
5. Tests (must be able to FAIL), in `game/tests/all/riding_weapon_tests.rs`:
   - `weapon_allowed_on_horse("gun", false)` true (pistol), `("melee", false)` true (knife), `("gun", true)` false (rifle), `("melee", true)` false (spear), `("bow", false)` false, `("throwable", false)` false;
   - the real JSON: every id in `data/weapons.json` with kind gun or melee and `twoHanded` false is allowed; every other is refused (loop over the registry: `game_core::weapons::WeaponRegistry::from_json`, as `game_player/src/boats/weapon_rule.rs` tests do);
   - `saddle_refusal("melee", true, &text)` is `Some("Get off to use a two-handed weapon.")`;
   - `RidingWeaponText::from_repo()` loads both notices.
6. Pictures: none in this task. The pose change for the 7 weapons is checked in R53-08 (and by the lead).

## Required checks
- `tools/gate.sh --task tasks/R53-03-weapon-rules.md` in the FOREGROUND until `GATE: PASS`.
- Clippy must stay clean for `humanoid` (the test file is in `humanoid/tests/`).

## Do NOT touch
`humanoid/src/lib.rs`, `game_player/src/lib.rs` (lead adds `pub mod riding_weapon;` and a re-export if the test needs one), `game_core/`, `data/weapons.json` (READ ONLY), `rotland/`, `game/src/`, `humanoid/src/ride_anim.rs` (R53-04 owns it), `docs/`, `*/src/lib.rs`, `.commandcode/`, `model`.

## Worker notes
- Done: `TWO_HANDED_WEAPONS` = the 15 ids of `data/weapons.json` `twoHanded` (sorted). No other pose number changed.
- Holds: `weapon_hold_for` has NO entry for `army_rifle`, `crossbow`, `fire_axe`, `hammer`, `hunting_rifle`, `spear` (default hold kept, nothing invented). `bow` already has an entry.
- The humanoid test reads `data/weapons.json` with `paths::repo_path` + `serde_json` (both already humanoid deps). No new dependency.
- `RidingWeaponText` has a second field `must_be_on_foot_notice` (so "loads both notices" can be tested). Pure fns: `weapon_allowed_on_horse`, `saddle_refusal`, `RidingWeaponText::{from_json, from_repo, Default}`.
- Tests (names contain `weapon_rules`): humanoid `two_hand_list_weapon_rules_matches_weapons_json`; game `riding_weapon_rules_*` (4 tests, real registry loop included). Gate test filter: 5 passed.
- Failing case: the humanoid test fails on the old 8-id list (7 ids from the JSON missing). Not run against the old code; reasoned from the list.
- Shared lines (lead, NOT committed; reverted before commit):
  - `game_player/src/lib.rs`: after `pub mod riding;` add `pub mod riding_weapon;`
  - `game/tests/all/main.rs`: after `mod camera_wall_tests;` add `mod riding_weapon_tests;`
- Gate result: clippy PASS, test PASS (2283 passed), numbers PASS (0 checked), unused PASS. **scope FAIL**: the scope checker (`tools/gate_checks.py` `base_files`) does not strip the ` (new)` suffix in the Files line, so `data/riding_weapons.json`, `game_player/src/riding_weapon.rs` and `game/tests/all/riding_weapon_tests.rs` show as outside scope. The two shared lines also show (they are reverted before commit). Lead: drop the `(new)` suffixes in the Files line or fix the parser. Full gate is NOT PASS from this branch as it stands.
- Gate needs `assets/models.pack` in the worktree (copied from main, not committed, git-ignored).
- Not run: no game run, no pictures (none asked in this task).

## Gate report
- date: 2026-12-03
- base: main
- files changed (8): data/riding_weapons.json, game_player/src/lib.rs, game_player/src/riding_weapon.rs, game/tests/all/main.rs, game/tests/all/riding_weapon_tests.rs, humanoid/src/weapon.rs, humanoid/tests/two_hand_swing_tests.rs, tasks/R53-03-weapon-rules.md
- tests passed: 2283
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
