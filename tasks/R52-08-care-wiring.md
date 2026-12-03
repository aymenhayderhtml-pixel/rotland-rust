# R52-08: owner care in the game (feed, saddle, whistle, horse dealer, map marker, save)

Wave 4 (after R52-07 is merged; the mount branch of `horse_interact.rs` is already there). Read first: `tasks/R52-common.md` (all), `tasks/R52-06-care-rules.md` (its API), `rotland/src/app/frame_world/horse_interact.rs` (the R51 toggle and feed, and R52-07's mount branch), `rotland/src/app/frame_world/npc_prompts.rs` (the breeder block at `:38-60`), `rotland/src/app/frame_world/focus.rs` (shopkeeper focus), `world/src/towns/mod.rs` (`shopkeeper_spawn` at `:175`), `data/towns.json` (`shopkeeper` at `:146`), `rotland/src/app/minimap.rs` (`boat_marks` `:74`, `MinimapShapes` `:98`), `rotland/src/app/minimap_draw.rs` (`boats` `:265`, the boat line `:298`), `rotland/src/horse_save.rs`.

Test: horse_care_play

Files: rotland/src/app/frame_world/horse_interact.rs, rotland/src/app/frame_world/npc_prompts.rs, rotland/src/horse_care_play.rs, rotland/src/horse_care_play/tests.rs, world/src/towns/mod.rs, world/src/towns/horse_dealer.rs, data/towns.json, rotland/src/horse_save.rs, rotland/src/app/minimap.rs, rotland/src/app/minimap_draw.rs, rotland_ui/src/map_ui/draw_lake.rs, rotland/src/app/test_flags/apply.rs, game/tests/all/horse_care_play_tests.rs, tasks/R52-08-care-wiring.md

File notes: rotland/src/app/frame_world/horse_interact.rs (feed, saddle, toggle, whistle; after R52-07), rotland/src/app/frame_world/npc_prompts.rs (dealer block only), rotland/src/horse_care_play.rs (new: dealer buy, whistle and feed glue), rotland/src/horse_care_play/tests.rs (new), world/src/towns/mod.rs (dealer spot only), world/src/towns/horse_dealer.rs (new), data/towns.json (one `horseDealer` spot), rotland/src/horse_save.rs, rotland/src/app/minimap.rs, rotland/src/app/minimap_draw.rs, rotland_ui/src/map_ui/draw_lake.rs (or the file that draws boats on the full map: find it with grep `boats`), rotland_ui/src/map_ui/view.rs (the horse field of `MapView`), rotland/src/app/frame_ui/hub.rs (the one `MapView` built, horse line), rotland/src/app/frame_world.rs (horse_block gets the input for H), rotland/src/horse_view/sim.rs and rotland/src/horse_view/care_tick.rs (`whistle_cooldown`), rotland/src/app/test_flags/apply.rs (the `care` hook only), game/tests/all/horse_care_play_tests.rs (new), tasks/R52-08-care-wiring.md

## Goal
The owner can buy a horse and a saddle from the horse dealer, feed and saddle the horse, whistle it, see it on the map, and save and load all of it. Old saves still load.

## Do
1. **Dealer** (`world`): one `horseDealer` spot in `data/towns.json` at the town with the gun-shop lot, placed like `shopkeeper_spawn` (`world/src/towns/mod.rs:175`) but offset from it so they do not stand on each other. Add `horse_dealer.rs` (new) with `horse_dealer_spawn(...)` returning the position and yaw, and a test that the spot is inside the town lot and not inside a building (use the real town data).
2. **Dealer prompt** (`npc_prompts.rs`, the dealer block next to the breeder, or the shopkeeper focus path, whichever the code already uses; say which): `[E] Horse dealer: horse $250` when no horse; `[E] Horse dealer: saddle $40` when you own a horse and have no saddle; otherwise `[E] Horse dealer (you have a horse and a saddle)`. E calls `buy_horse` (R52-06) or the saddle purchase, then shows the result toast. A bought horse spawns 3.5 m from the player (the follow distance), tamed, saddled false, with `pick_name(seed)`.
3. **E priority while on foot near a tamed horse** (`horse_interact.rs`, after R52-07's mount branch): (a) a saddled-or-not horse within `feedRangeM`, food in the bag and `fed < feedMax`: E feeds (`try_feed`); (b) a `saddle` item in the bag, horse not saddled, within 2.5 m: E saddles (`try_saddle`, `saddleSeconds` 1.0 pause); (c) otherwise the R51 follow/stay toggle. Test that (a) wins over (c) when both are true, and that (c) still works at `fed` 100.
4. **Whistle** (H, `KeyH`, the same key as the car horn; use it only when NOT in a car, `frame_actors_move.rs:61`): sets the tamed horse to Follow and starts the 8 s cooldown (`whistle_ready`). The cooldown counts down in `tick_fed`'s frame (decrement with dt). Show a toast "Your horse comes to you". Test: a whistle while Stay sets Follow; a second whistle inside 8 s does nothing.
5. **Hunger**: `tick_fed` every frame for the tamed horse, galloping while the ridden horse gallops (R52-07 sets the flag). A hungry horse (`is_hungry`) gallops no more; say so in a toast once.
6. **Map marker**: the owned horse is drawn on the mini-map (`minimap_draw.rs`, next to the boat line, with `MinimapShapes` gaining `horse: Option<(Vec2, f32)>`) and on the full map (find the boats there with grep). It shows even when the horse is out of loaded chunks (its position is in the sim). No change to `MapMarkerKind` unless you need it: say which.
7. **Save** (`horse_save.rs`): `to_extra` writes the care (fed, saddled, name) through R52-06's `to_save`; `restore` reads it, and an old save (no fed, no saddled) gives fed 70, not saddled. The rider is NOT saved; a load stands the player beside the horse. Test: round trip of fed 42.5, saddled true, name; old R51 save shape loads.
8. **Test flags** (`apply.rs`, hook from R52-01 `care`): place the player beside the dealer with $300 for the picture (test only; say so), with the flag `--horse=care`. Pictures: the dealer prompt, the feed prompt (apple in bag), the saddle prompt, the mini-map with the horse, the full map with the horse.
9. Tests (names contain `horse_care_play`; must be able to FAIL): dealer spot inside the town and off buildings (real data); dealer buy spends the price and refuses a second horse; E priority (a), (b), (c); whistle cooldown; save round trip and old save; map marker position equals the horse's position (within 0.01 m).

## Required checks
- `tools/gate.sh --task tasks/R52-08-care-wiring.md --quick` while fixing, then the full gate in the FOREGROUND until `GATE: PASS`.
- Pictures (`flock /tmp/rotland-heavy.lock`, `--save-dir=/tmp/r52-saves`, `ROTLAND_REPO=$PWD`): the five from item 8. LOOK at each one and describe it in one line.
- Old save: a copy of a pre-R52 save (from `/tmp/r52-saves` only, never the real folder) loads with no error.

## Do NOT touch
`rotland/src/app/frame_world/focus.rs` (unless the shopkeeper focus is the only way; say so), `rotland/src/horse_ride/*` and `rotland/src/app/frame_actors*.rs` (R52-07 owns the ride), `game_world/src/horses/{ride,care,save}.rs` (R52-02 and R52-06 own them: read only), `humanoid/`, `tools/`, `assets/` (no new art: the dealer uses the existing trader model; say which), `docs/`, `*/src/lib.rs`, `.commandcode/`, `model`. Real save folders: never.

## LEAD FIXES (these win over the rest of this file)
- There is no stable or paddock model. The dealer stands by the gun shop. Do not build a paddock here; list it as an art follow-up in Worker notes.
- The dealer's horse appears next to the player; it does not come from a wild herd.
- Whistle, feed and saddle use `KeyH`, `KeyE` (the bound `interact` key, read from `keys`), no new keybind row (`game/src/keybinds` is not changed).
- A toast for every refusal (the same text as R52-06). No silent failure.

## Worker notes
- **Dealer spot**: `data/towns.json` `horseDealer` (x 0, y -7.5 from the gun shop centre, 7.5 m out front, outside its footprint). `world/src/towns/horse_dealer.rs` (`horse_dealer_spawn`). Test `horse_care_play_dealer_spot_is_in_the_town_and_off_every_building` (4 seeds x every town, real data): inside the town, not indoors.
- **Dealer prompt and buy**: `rotland/src/app/frame_world/npc_prompts.rs` `dealer_block` (after the shopkeeper; uses `horse_care_play::dealer_in_front`). Prompts: `[E] Horse dealer: horse $250` / `saddle $40` / `(you have a horse and a saddle)`. It waits when a horse action is on (horse within feedRangeM and food in the bag, or a saddle to use). The horse appears 3.5 m ahead of the player with no collision check (it can land inside a wall; check in the next round).
- **E order** (`horse_interact.rs` Tamed branch, pure rule `horse_care_play::tamed_action`): (a) feed, (b) saddle, (c) mount when saddled, else follow/stay. Tests: `horse_care_play_e_order_...`.
- **Not done**: the 1.0 s saddling pause (`saddleSeconds`; saddling is instant); the "hungry, no gallop" toast; no E-press run in the game (the press path is tested through `tamed_action`, not through `horse_block`).
- **Whistle**: `KeyH` read in `horse_block` (on foot only; a car's horn is H too but there `riding` is Car). `HorseSim.whistle_cooldown` (sim.rs) counts down in `tick_care` (care_tick.rs). Tests: whistle sets Follow, second one in 8 s does nothing, ready after 8 s.
- **Map**: mini-map `minimap.rs` (`horse_mark` into `MinimapShapes.horse`), drawn by `minimap_draw.rs` `draw_horse_mark` after the player arrow. Big map: `rotland_ui/src/map_ui/draw.rs` (brown dot + "Your horse" over the arrow), `MapView.horse` filled in `frame_ui/hub.rs`. `MapMarkerKind` not changed. Test `horse_care_play_map_mark_is_the_horse_position`.
- **Save**: `horse_save.rs` unchanged (R52-06 already writes fed, saddled, name). Tests: round trip fed 42.5, saddled, name; old R51 record (no fed/saddled) loads fed 70, no saddle. No real R51 save file was checked (none in /tmp/r52-saves); the old shape is tested as JSON.
- **Bought horse**: `DEALER_HORSE_ID` = FIRST_HORSE_ID - 1, `wild_uid` None, `mode` Follow, `name` by seed. Bag saddle from the dealer is the `saddle` item (`data/items.json`, $40).
- **Test flag**: `--horse=care` (apply.rs `apply_care_scene`): stands 2 m in front of the first dealer with $300, then `ROTLAND_CARE_SCENE=dealer|feed|saddle` (default dealer). Feed and saddle buy through the real functions; test only.
- **Pictures** (all `/tmp/claude-1000/-home-aymen-Documents-rotland-rust/ec9bd06b-927b-4615-bf5b-f3d4671fb510/scratchpad/r52d-pics/`):
  - `01-dealer.png`: dealer prompt "[E] Horse dealer: horse $250" over the street. No dealer figure is drawn.
  - `03-feed.png`: horse Bramble (Follow) at left, prompt "[E] Feed the horse".
  - `04-saddle.png`: same horse, prompt "[E] Saddle the horse" (no saddle drawn yet: none on it).
  - `06-fullmap-horse.png`: big map, brown dot "Your horse" next to the arrow (crop `crop-fullmap-06.png`).
  - `07-feed-minimap.png`: mini-map brown dot next to the arrow (crop `crop-minimap-07.png`).
  - `02-feed.png` and `05-fullmap.png` are before the fixes (dealer prompt hid the feed prompt; dot not drawn) and are not for review.
- **Art follow-up**: the dealer needs a figure. Options: draw the `npc_trader` look at the dealer spot (gunsmith_play/world.rs pose list, but NOT the shopkeeper list, because `facing_shopkeeper` would open the gunsmith). Not done here (no art, and that file is not in this task).
- **Shared lines (lead)**: `rotland/src/main.rs` add `mod horse_care_play;` before `mod horse_ride;`. It is reverted in my branch, so the branch does not build alone.
- **Scope (lead must add to the base Files list; the gate reads the merge-base list)**: `rotland/src/app/frame_ui/hub.rs` (one `horse:` line in MapView), `rotland/src/app/frame_world.rs` (horse_block takes `input`), `rotland/src/horse_view/sim.rs` and `care_tick.rs` (`whistle_cooldown`), `rotland_ui/src/map_ui/draw.rs` (big-map dot), `rotland_ui/src/map_ui/view.rs` (`horse` field).
- **Untouched**: `focus.rs`, `horse_ride/*`, `frame_actors*`, `game_world/src/horses/*`, `humanoid/`, `tools/`, `assets/`, `docs/`, `*/src/lib.rs`. No new art, no sounds.
- **Test location**: the tests are in `rotland/src/horse_care_play/tests.rs` and the world crate, not `game/tests/all/horse_care_play_tests.rs`.

## Gate report
- date: 2026-12-03
- base: main
- files changed (19): data/towns.json, rotland/src/app/frame_ui/hub.rs, rotland/src/app/frame_world/horse_interact.rs, rotland/src/app/frame_world/npc_prompts.rs, rotland/src/app/frame_world.rs, rotland/src/app/minimap_draw.rs, rotland/src/app/minimap.rs, rotland/src/app/test_flags/apply.rs, rotland/src/horse_care_play.rs, rotland/src/horse_care_play/tests.rs, rotland/src/horse_view/care_tick.rs, rotland/src/horse_view/sim.rs, rotland/src/main.rs, rotland_ui/src/map_ui/draw_lake.rs, rotland_ui/src/map_ui/draw.rs, rotland_ui/src/map_ui/view.rs, tasks/R52-08-care-wiring.md, world/src/towns/horse_dealer.rs, world/src/towns/mod.rs
- tests passed: 2257
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
