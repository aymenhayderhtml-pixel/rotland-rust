# R59-07: wiring B: squad key, recruits revive, player revives recruit (wave 2)

Wave 2 (after wave 1 merged). Read first: `tasks/R59-common.md`, then the merged code of 01 (`world/src/camp_layout/pens.rs`), 02 (`game_world/src/pens/`, `Dogs::set_in_kennel`, `HorseDanger::stable_heal_tick`), 03 (`order_keys.rs`, `hold_here`, `revive`, `can_revive`), 04 (`pen_run.rs`, `--pen-run`), `rotland/src/app/frame_camp_nights.rs` (the R58 night loop: attack start, attack end, `camp.nights`), `rotland/src/app/frame_team_revive.rs` (whole, 221 lines), `rotland/src/app/frame_input.rs` (only the key-handling part; 493 lines), `rotland/src/app/frame_team.rs:302` (`order_label`), `rotland/src/guild_play.rs:107`, `rotland/src/downed_play.rs` (the revive timer, `DownedConfig`), `game_world/src/dogs/mode.rs`, `game_world/src/dogs/manager.rs:81-110` (toggle_stay, go_home, set_mode), `rotland_ui/src/camp_ui/guild/recruits_ui.rs:115-150`.

Test: _wiring_

Files: game/src/keybinds/actions.rs, game/tests/all/keybinds_tests.rs, rotland/src/app/frame_squad_keys.rs, rotland/src/app/frame_squad_keys_tests.rs, rotland/src/app/frame_input.rs, rotland/src/app/frame_team.rs, rotland/src/app/frame_team_revive.rs, rotland/src/app/frame_recruit_revive.rs, rotland/src/app/frame_world.rs, rotland/src/app/frame_world/recruit_revive_prompt.rs, rotland_ui/src/camp_ui/guild/recruits_ui.rs, rotland_ui/src/camp_ui/guild/recruits_ui_orders.rs, tasks/R59-07-order-revive-wiring.md, game_camp/src/guild/companion/targeting.rs, game_camp/src/guild/companion/squad.rs, game_camp/src/guild/companion/types.rs, game/tests/all/squad_order_tests.rs, data/companions.json, game_camp/src/guild/companion/config.rs

## Goal
Make R59 real in the game: the stable and kennel stand at camp; when a camp night attack starts and the animal is in camp, it walks into its pen by itself, cannot be targeted or bitten there, heals, and comes out when the attack ends; one key switches all nearby recruits between Follow, Hold and Stay back with a HUD message; recruits on any follow-type order revive a downed player; the player can hold E beside a downed recruit to revive it; map shows "Stable" and "Kennel" labels.

## Do (in this order)
5. Squad key: `game/src/keybinds/actions.rs`: add a bindable action `squad_order` (label "Squad order", default `KeyCode::KeyN`, same shape as the other rows). `game/tests/all/keybinds_tests.rs:12` 32 becomes 33. The new key must not conflict with any default (grep first; N is free).
   - `rotland/src/app/frame_squad_keys.rs` (NEW, under 150 lines): on the key: take the hired recruits within `in_order_range` of the player (`order_keys::in_order_range`); if none: notification "No recruit nearby" (`rotland_ui/src/hud/notification.rs:66` `push`). Else pick `next_order` of the first recruit with `cycles(order)` (if none cycles, use Follow), apply to every recruit with `cycles(order)` in range through `set_recruit_order` (`guild_play.rs:107`), call `hold_here(id, player-or-recruit pos)` for Hold, push `order_message(order, count)`. Stay and Guard recruits are not changed.
   - `rotland/src/app/frame_input.rs`: one line calling `frame_squad_keys::on_squad_key(...)` when the action is pressed (the file is 493 lines: no logic here).
   - `rotland/src/app/frame_team.rs`: delete `order_label` (`:302`) and use `order_keys::order_label`.
   - `rotland_ui/src/camp_ui/guild/recruits_ui.rs` (`:124-142`): add "Hold" and "Stay back" buttons beside Stay / Follow / Guard, using the same pattern (`GuildCampAction::SetRecruitOrder`). If the file goes over 300 lines, put the new buttons in a new file `recruits_ui_orders.rs` instead.
6. Revive by recruits: `frame_team_revive.rs` `is_eligible` (`:36-46`): accept any state for which the recruit's order `can_revive()` (FollowingPlayer, HoldingPost, StayingBack map to Follow, Hold, StayBack). Keep the distance check and the alive check. Staying back at 14 m only revives when within `teammateRange` (12 m): that is intended, note it in Worker notes.
7. Player revives a downed recruit: `rotland/src/app/frame_recruit_revive.rs` (NEW, under 200 lines): when the player is within `recruitReviveReachM` (2.5 m, companions.json) of a downed hired recruit, show prompt "Hold E: revive <name>" (`rotland/src/app/frame_world/recruit_revive_prompt.rs`, NEW, under 120 lines, same shape as `npc_prompts.rs`). Holding E (the interact key, state from `downed_play`'s existing hold timing) for `reviveSeconds` (4.0, `data/downed.json`, via the existing `DownedConfig`) calls `squad.revive(id, events)` (03). Toast "Revived <name>". Do not start it while the player is downed or while another E prompt is closer. Dawn recovery is unchanged.
9. Tests (pure helpers only): `order_wiring_` in `frame_squad_keys_tests.rs`; `revive_wiring_` (eligibility per order; reach; hold timing from data) in `frame_team_revive.rs` or `frame_recruit_revive.rs`.
10. Gate: `tools/gate.sh --task tasks/R59-07-order-revive-wiring.md --quick` while fixing, then the full gate until GATE: PASS.

11. Lead fix (do before the gate): the owner's rule for Stay back is "follow far behind, fight ONLY IF ATTACKED". Wave 1 made it fight any zombie within fightRange. Change it: a Stay back recruit fights only after it was hit (keep a short "attacked" timer, seconds in `data/companions.json`, `// data:` tag, set in `damage`) or when a zombie is within its attack reach (it is on top of it). Add/adjust `squad_order_` tests.

## Do not
- Do not change Stay, Guard, Follow or Home behaviour. Do not rename any enum variant. Do not add save fields without serde defaults.
- Do not commit `assets/models.pack`. No sounds. No light sources. Never write to real save folders (`--save-dir` always).
- Keep every file under 300 lines (frame_input.rs, frame_sim.rs, recruits_ui.rs and frame_team.rs are near or over: the change there is one call line each).

## How to see it
Stable pose: `--camp-pose=stable --hour=12 --horse-hp-frac=0.4`. Kennel: `--camp-pose=kennel`. Revive prompt: `--downed-recruit --camp-pose=inside`. Order key: press N with recruits in camp.

## Worker notes
(fill: every shared line the lead must add (mod lines in `rotland/src/app/mod.rs`, `game_world/src/lib.rs` if needed), the `pen run:` lines of the 2 runs, the FAULT list, what could not be checked live (horse walk API used, ridden horse case, E-hold timing), line counts of frame_input.rs, frame_sim.rs, recruits_ui.rs, frame_team.rs before and after)
