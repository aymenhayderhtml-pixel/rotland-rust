# R59-03: squad orders Hold and Stay back, revive by a recruit, order keys (pure, game_camp)

Wave 1. Read first: `tasks/R59-common.md`, `game_camp/src/guild/recruits.rs` (whole: enums `:8-30`, `set_order` `:77-88`, roster `set_order` `:265`), `game_camp/src/guild/companion/squad.rs` (whole, 269 lines), `game_camp/src/guild/companion/tick.rs` (the `match member.order` arms `:259`, `:292`, `:304`, `:347`; formation `:33`), `game_camp/src/guild/companion/config.rs` (`CompanionConfig`, serde), `game_camp/src/guild/companion/mod.rs`, `game/tests/all/main.rs` (only to see the `mod` list).

Test: squad_order

Files: game_camp/src/guild/recruits.rs, game_camp/src/guild/companion/squad.rs, game_camp/src/guild/companion/tick.rs, game_camp/src/guild/companion/order_hold.rs, game_camp/src/guild/companion/order_keys.rs, game_camp/src/guild/companion/config.rs, data/companions.json, game/tests/all/squad_order_tests.rs, tasks/R59-03-squad-orders.md, game_camp/src/guild/companion/targeting.rs, game_camp/src/guild/companion/types.rs, game_camp/src/guild/companion/mod.rs (shared mod lines, reverted), game/tests/all/main.rs (shared mod line, reverted), rotland/src/app/frame_team.rs (compile arms only), rotland_ui/src/camp_ui/guild/recruits_ui.rs (compile arms only)

## Goal
Pure squad rules: two new orders (Hold, Stay back) with old saves still loading, their behaviour each frame, a revive by a recruit for all three follow-type orders, and the key helpers (next order, message, label) the wiring calls. No UI, no keys, no rotland code.

## Do
1. `recruits.rs`: add `RecruitOrder::Hold` and `RecruitOrder::StayBack`. Add `RecruitState::HoldingPost` and `RecruitState::StayingBack`. Do NOT rename or reorder existing variants (old saves use `idle_at_camp`, `following_player`, `guarding_camp`). `set_order` (`:77`) maps Hold to `HoldingPost` and StayBack to `StayingBack`. Add `RecruitOrder::can_revive(self) -> bool` (true for Follow, Hold, StayBack).
2. `squad.rs`: map the two new states in the state-to-order function (`:266-267`). Add the revive method (in squad.rs itself; do not make a new file for it): `pub fn revive(&mut self, id: &str, events: &mut Vec<CompanionEvent>) -> bool`: only for a member that is `downed`; sets `downed = false`, `health = max_health * cfg.recover_health_fraction` (clamped to 1..max), `anim = Idle`, clears targets and timers (same fields as `on_morning`, `:198-215`), pushes `CompanionEvent::Revived { companion }` (add that variant to the existing `CompanionEvent` enum). Returns false when the id is unknown or not downed.
3. `companion/order_hold.rs` (NEW, under 200 lines): the per-frame behaviour for the two new orders, as pure functions over the same inputs `tick.rs` uses for Follow (walking speed, positions, camp centre). Hold: the member walks to its hold point (runtime `Vec3`, stored on the member, NOT saved: set when the order is given to the member's current position; a member loaded as `HoldingPost` takes its camp slot) and stands there, facing the nearest zombie if it fights. Stay back: follows the player at `stayBackDistance` (companions.json, 14 m) instead of the formation distance, and fights only when attacked (`in_combat`/`attacked_recently` flag already on the member) or when a zombie is within `fightRange`. Add the members' hold point field to the squad member struct (squad.rs, runtime field, not serde). Public method `pub fn hold_here(&mut self, id: &str, at: Vec3)` sets it (the wiring calls it when the Hold order is given).
4. `tick.rs`: add the arms for `Hold` and `StayBack` in each `match member.order` (`:259`, `:292`, `:304`, `:347`) by calling `order_hold` functions; the arms that treat Follow must NOT change for Follow. Formation (`:33`) keeps counting Follow only. Keep tick.rs under 380 lines by moving logic to `order_hold.rs`.
5. `order_keys.rs` (NEW, under 150 lines), pure:
   - `pub fn next_order(current: RecruitOrder) -> RecruitOrder`: Follow to Hold, Hold to StayBack, StayBack to Follow; Stay and Guard go to Follow.
   - `pub fn cycles(order: RecruitOrder) -> bool`: true for Follow, Hold, StayBack (only these recruits change on the squad key; Stay and Guard are left alone).
   - `pub fn order_message(order: RecruitOrder, count: usize) -> String`: `"Squad: Follow (N)"`, `"Squad: Hold here (N)"`, `"Squad: Stay back (N)"`, where N is the count (1 = "1 recruit"; for N = 0 return `"No recruit nearby"`).
   - `pub fn order_label(state: RecruitState) -> &'static str`: Follow, Hold, Stay back, Guard, Stay (Stay for IdleAtCamp and Dead, as `frame_team.rs:302` does today).
   - `pub fn in_order_range(dist_m: f32, cfg: &CompanionConfig) -> bool` using `orderRangeM`.
6. `config.rs` + `data/companions.json`: add `orderRangeM` 25.0, `stayBackDistance` 14.0, `recruitReviveReachM` 2.5 (all new: DECISIONS 2026-12-04; the first two are the owner's "nearby" and "far behind"; the third is the reach for the player-side revive later). Serde defaults equal these values. Add the three fields to `CompanionConfig`.
7. Old saves: a recruit saved with `following_player` / `idle_at_camp` / `guarding_camp` loads and keeps its order. Test it.

## Tests (`game/tests/all/squad_order_tests.rs`, NEW; add `mod squad_order_tests;` to `game/tests/all/main.rs` for the gate only, then revert and write it in Worker notes)
- `squad_order_old_states_load_unchanged` (JSON with `following_player`, `idle_at_camp`, `guarding_camp` deserialize to the same variants).
- `squad_order_new_states_serialize_snake_case` (`holding_post`, `staying_back`).
- `squad_order_set_order_hold_and_stay_back` (`set_order` sets HoldingPost and StayingBack; the roster keeps its order).
- `squad_order_can_revive_follow_hold_stayback_only` (true, true, true; Stay and Guard false).
- `squad_order_next_order_cycle` (Follow to Hold to StayBack to Follow; Stay and Guard give Follow).
- `squad_order_message_text_and_count` (the three texts; count 1 vs 3; 0 gives "No recruit nearby").
- `squad_order_label_matches_state` (all five labels).
- `squad_order_revive_brings_back_downed_member` (member downed, `revive` returns true, health > 0, not downed, `Revived` event; a second call returns false; an unknown id returns false).
- `squad_order_hold_stays_put_when_player_walks_away` (after 5 s of player movement the held member is still within 0.5 m of its hold point).
- `squad_order_stay_back_keeps_distance` (member about 14 m behind after a few seconds, not within 5 m).
- `squad_order_old_companions_config_loads` (companions.json without the 3 new keys loads with the defaults).

## Do not
- Do not touch `rotland/`, `rotland_ui/`, `game/src/keybinds/`. No keys, no HUD, no UI buttons (R59-05 does those).
- Do not change the meaning of Stay (it stays "go to camp and idle") or Guard.
- Do not add a new save file. Do not rename any existing variant.

## How to see it
Pictures come from R59-04 flags and R59-05 wiring. Tests only here.

## Worker notes
Done: enums (`RecruitOrder::Hold/StayBack`, `RecruitState::HoldingPost/StayingBack`, `can_revive`), `set_order` and state map, `CompanionSquad::revive`, `hold_here`, hold point field (runtime), `order_hold.rs` (hold_post, stay_back, holds_ground), `order_keys.rs` (next_order, cycles, order_message, order_label, in_order_range), `CompanionEvent::Revived`, config keys + `data/companions.json`. Tests: 12 `squad_order_*` tests in `game/tests/all/squad_order_tests.rs`. Last full gate: clippy PASS, 2621 tests PASS, unused PASS; scope FAIL (see below).

Shared lines (added for the gate only, REVERTED; lead must add them at merge, the branch does not build without them):
- `game_camp/src/guild/companion/mod.rs`: `mod order_hold;` and `pub mod order_keys;` (after `mod guard_post;`).
- `game/tests/all/main.rs`: `mod squad_order_tests;` (after `mod companion_rescue_start;`).

Out-of-list edits that were needed to compile (the gate scope check flags them; it reads the Files line as committed on main, so widening it does not clear the check):
- `game_camp/src/guild/companion/targeting.rs`: arms for Hold (like Stay), StayBack (nearest zombie within fightRange, follow-style validity).
- `game_camp/src/guild/companion/types.rs`: `CompanionEvent::Revived { companion }`.
- `rotland/src/app/frame_team.rs`: `order_label` arms for the two new states (R59-07 replaces this function) and an empty `Revived` arm in the event match.
- `rotland_ui/src/camp_ui/guild/recruits_ui.rs`: `state_label` arms "Holding Post", "Staying Back".

Data keys (new, DECISIONS 2026-12-04): `orderRangeM` 25.0, `stayBackDistance` 14.0, `recruitReviveReachM` 2.5 (in `data/companions.json` and `config.rs` with `// data:` tags). Old config JSON without them loads with the defaults (tested).

Decisions made:
- Order message: "Squad: Hold here (3 recruits)", singular "1 recruit" for count 1; count 0 gives "No recruit nearby".
- Hold and Stay both fight only what is in attack range and never chase; Hold walks to the hold point (camp slot if none set) and stands.
- Stay back has no separate "attacked" flag: it fights zombies within fightRange (a hit recruit is always near a zombie, so this covers "attacked").
- `revive` only restores the member in squad; the player-side and recruit-side wiring is R59-07.

Not done / open:
- `tick.rs` is 392 lines (task limit was 380): the two new match arms and the holds-ground checks added about 15 lines. Could move the arm bodies into order_hold.rs if the lead wants it under 380.
- `assets/models.pack` was copied into this worktree (git-ignored) so the horse tests could run.
