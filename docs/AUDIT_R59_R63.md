# Audit R59-R63 (read-only, 2026-12-04)

Checked against `docs/PLAN_1.3.md` rows R59-R63 on `main` at `5da4ded` (R57 still in progress, R58 not started).
Read by Claude (Opus); nothing was built or run. Line numbers drift: grep the names.

## Cross-round facts
- **Camp nights (R58) do not exist yet.** `game_camp/src/building/siege.rs` + `rotland/src/app/frame_siege.rs` + `data/siege.json` are the *player base-building* siege (zombies hit built parts), not camp nights. Name clash: call the R58 thing "camp night"/"raid", never `siege::`. R59 "safe during sieges" depends on R58.
- **One settlement everywhere:** 18 non-test calls of `settlements().first()` / `[0]` in `rotland/src` (spawn, save_load, frame_team, frame_sim_actors, start_world, hud ...). `systems.settlements.camp_upgrades` is one record (`save/src/systems/settlements.rs:14`). Anything "per town" (R63 militia) must not reuse these.
- **Saves:** typed systems in `save/src/file.rs:45-70`; everything else lives in `systems.extra[<key>]` (keys today: bank, boosts, bounties, cars, dog, farm, guild, horses, boats, map, settlements, street_herds, trader ...). New data = new `extra` key with `#[serde(default)]`; old saves then load unchanged.
- **Trap:** rescue progress is stored *inside* the `"guild"` entry as `rescued_ids` (`rotland/src/rescue_play.rs:61-69`). Any rewrite of guild save must keep that key.
- **R57 overlap:** R57 helpers edit `data/camp_layout.json`, `world/src/camp_layout/*`, `rotland/src/camp/*`, `game_camp/src/camp_guards/*`. R59 stable/kennel touch the same files: start R59 only after R57 is merged.
- **Big files already near the limit:** `rotland/src/app/state.rs` 464, `minimap_draw.rs` 425, `guild/companion/tick.rs` 364, `guild/task_hooks.rs` 356, `downed_play.rs` 337, `frame_sim.rs` 340, `frame_team.rs` 311. New logic goes in new files.

---

## R59 Stable, kennel, squad

**EXISTS**
- Horse not targeted inside camp: `game_zombie/src/horse_target.rs:64` `pick_target(.., horse_in_camp, ..)`, fed by `rotland/src/app/frame_sim.rs:104-114` (`settlements().iter().any(contains)`).
- Recruit revives downed player: `rotland/src/app/frame_team_revive.rs:25` `step_player_revive` (only `Follow` teammates in `teammateRange`, `data/downed.json`), event "Revived by teammate" `rotland/src/downed_play.rs:173-180`. Test at `frame_team_revive.rs:137`.
- Recruit downed state: `game_camp/src/guild/companion/squad.rs:145` `damage` -> `downed`; zombies skip downed (`targets`, :175); recovery only at dawn `on_morning` (:185, called `frame_team.rs:145`).
- Orders: `RecruitOrder { Stay, Follow, Guard }` `game_camp/src/guild/recruits.rs:27`, mapped to `RecruitState` (:17) which is saved. Set only from the camp Guild screen (`rotland_ui/src/camp_ui/guild/recruits_ui.rs:124-142`).
- Dog: `DogMode { Follow, Stay, Home }` `game_world/src/dogs/mode.rs:11`; Shift+G `go_home` `dogs/manager.rs:90` (R55).
- Saddle model already has saddlebags (visual) `tools/blender/animals/saddle_straps.py:1,23`.

**PARTLY**
- "Stay" today means *go back to camp and idle* (`IdleAtCamp`), not "hold here". Plan's Follow / Hold / Stay back are different meanings.
- Horse heals only by feed/bandage (`rotland/src/horse_care_play/heal.rs`); no passive heal anywhere (`horses/ride.rs:41-94` regen is stamina only).

**MISSING**
- Stable + kennel models, offsets in `data/camp_layout.json`, props in `world/src/camp_layout/buildings.rs`. No "stable"/"kennel" string anywhere.
- Dog safety: zombies bite the dog with no camp check, `game_world/src/dogs/combat.rs:248-279`; damage is a literal `amount: 10.0` (:268, no source tag).
- Heal-in-stable/kennel tick (horse HP, dog HP) while inside the zone.
- Field order keys (no hotkey/radial for recruits outside camp). A `Hold` (stand at a point) and `StayBack` (follow at longer distance, fight only if attacked) order.
- Player revives a downed recruit: no prompt, no `squad.revive(id)`; nothing calls recovery except `on_morning`.

**Traps**
- `RecruitState` is serde `snake_case` in the save: add new variants, never rename `idle_at_camp`/`following_player`/`guarding_camp`.
- `saved_health` never returns 0 (`frame_team.rs:123-129`), so a downed recruit loads standing. Fine, but a test must cover it.
- `tick.rs:33` formation counts only `Follow`; a new order must be added to every `match member.order` (tick.rs:52, 99, 117, 155, 158, 225, 236, 258).
- Camp zone check differs: horse uses `settlements().any(contains)`, spawn uses `.first()`. Make one helper `in_camp(pos)` and use it for horse, dog, stable.

**Split (5 tasks, parallel after R57 merge)**
1. `R59-01 stable-kennel-models`: Blender scripts + `camp_layout.json` offsets + placement (art only).
2. `R59-02 pen-safety` (pure, `game_world`): `in_pen(pos)` zone rule; dog not bitten inside camp; move dog bite 10.0 to `data/dog.json`; horse/dog heal per second inside (numbers in data). Tests.
3. `R59-03 squad-orders` (pure, `game_camp`): add `Hold`/`StayBack` to `RecruitOrder`/`RecruitState` with old-save test; tick behaviour + tests.
4. `R59-04 order-keys` (wiring): key/radial to cycle orders on nearby Follow recruits; HUD text.
5. `R59-05 player-revives-recruit`: `CompanionSquad::revive(id, frac)` + E-hold prompt beside a downed teammate (reuse downed revive timing from `data/downed.json`). Tests both ways.

---

## R60 One job board

**EXISTS**
- Bounties: `game_camp/src/bounties/*` (manager, roller, progress, turn-in; save key `bounties`). UI: camp screen `rotland_ui/src/camp_ui/draw_bounties.rs` and hub tab "Bounties (J)" `rotland_ui/src/hub_ui/draw_bounties.rs`.
- Guild tasks: `game_camp/src/guild/{board,tasks,task_hooks}.rs`, kinds Kill/Fetch/Explore/Clear (`tasks.rs`); events wired (`camp.rs:118`, `frame_sim_zombies.rs:354-362`, `frame_guild.rs:126`). Save key `guild` (`guild/save.rs`).
- HUD tracker: guild tasks only, `rotland/src/guild_task_view.rs` (3 rows, `MAX_ROWS` :14).
- Map pins: only `CLEAR_POI` bounties (`game_camp/src/map/markers.rs:80-84`); `MapMarkerKind` has no Guild/Rescue kind (:13).
- Rescues: world survivors with E-prompt (`game_camp/src/rescue.rs`, `rotland/src/rescue_play.rs`), `active_spots()` :148.

**PARTLY**
- Two separate camp screens (`CampScreen::Bounties`, `CampScreen::Guild`, opened by NPC role `frame_world/npc_prompts.rs:99-101`). Guild screen also holds recruits + shop.
- Rescues have **no job/offer concept**: no accept, no list, no "distress call". The tab needs a new thin layer.

**MISSING**
- One board screen with 3 tabs (Quick Bounties / Field Contracts / Radio Distress).
- `RescueJob` list: pick N un-rescued `active_spots` as distress calls (accepted ones only get pins). Its own save key (e.g. `extra["distress"]`).
- One merged tracker (bounties + guild + distress), `MapMarkerKind::Job` pins for accepted jobs with a position.

**Traps**
- Guild Clear tasks name a building *type*, not a spot (`frame_sim_zombies.rs:355-362`) -> no single pin position; Explore uses a town name (needs place lookup).
- Keep each save key; the board is a view only. Test: an old save with active bounties + guild tasks + rescued ids shows them all.
- Guild recruits/shop must keep a place (leave a "Guild" screen for recruits/shop, move tasks to the board).

**Split (4 tasks)**
1. `R60-01 distress-jobs` (pure, `game_camp`): distress offers from rescue spots, accept/complete, save key + old-save test.
2. `R60-02 job-board-ui` (`rotland_ui`): one screen, 3 tabs reusing `draw_bounties` / `guild/tasks_ui`; NPC prompt routes to it.
3. `R60-03 tracker` : `JobRow` list from all three sources; extend `guild_task_view.rs` (cap in data).
4. `R60-04 map-pins`: `MapMarkerKind::Job` + positions for bounty / explore / clear (nearest known spot) / distress.

---

## R61 Storage, heavy loot, noise

**EXISTS**
- Trunk: `Car.trunk: Inventory` (`game_player/src/vehicles/car.rs:57`), UI `rotland_ui/src/hub_ui/draw_trunk.rs`, view `trunk_inventory: Option<&Inventory>` (`hub_ui/view.rs:66`), action `HubAction::TrunkMove` (`hub_ui/action.rs:43`), apply `rotland/src/trunk_play.rs:94`.
- Inventory weight cap: `game_core/src/items/inventory.rs:14,65` (hard cap, no slowdown).
- Speed hook: `Player.speed_multiplier` (`game_player/src/player.rs:115`), set by water (`apply_water_movement` :162) and crawl (`frame_actors_move.rs:228-237`).
- Noise: `zombie::Noise { position, radius }` (`game_zombie/src/zombie/senses.rs:19`), pushed by guns (`frame_actors_combat.rs:324,399`), grenades, cars/horn (`frame_cars.rs:63-65`), boats, screamer (`rotland/src/zombies/mod.rs:362`).

**PARTLY**
- Trunk screen is hard-wired to cars: `open_trunk: Option<String>` car id (`app/state.rs:185`), close rule reads `actors.cars` (`frame_camp.rs:218-231`), `apply_trunk_action(&mut Car)`.
- Saddlebags exist only as mesh.

**MISSING**
- Storage target enum (Car id / Horse / Boat id) + inventories on horse (`horses/save.rs` is hand-written JSON :43-226) and boats (`boat_save.rs`, key `boats`).
- Heavy salvage: no heavy item category/flag in `data/items.json`; heaviest is `fuel_can` 10. Need a `heavy` flag + speed rule.
- Noise has no *kind* and lives one frame; minimap rings need a small pooled list (kind, pos, radius, age) and a draw in `rotland/src/app/minimap_draw.rs` (already 425 lines: new file).
- **Night stalker does not exist at all.** Zombie types: walker, runner, brute, screamer, crawler, frozen, husk, bloater (`data/zombies.json`). Only `docs/GAME_DESIGN.md:44` mentions it. Eye glow needs a whole new type first.

**Traps**
- Horse save is manual JSON: add `bags` with `unwrap_or_default`, test old file.
- Boat ids/save: rowing vs motor (`game_player/src/boats/kind.rs:15`); pick which boats get a hold (data).
- `speed_multiplier` is overwritten by water every frame (`player.rs:162`): heavy slowdown must multiply after, like crawl does.
- Eye glow: reuse the self-lit trick of `rotland/src/floodlight_glow.rs` (vertex alpha 0, no light source) to stay cheap.

**Split (6 tasks)**
1. `R61-01 storage-target`: generalize trunk open/close/apply to an enum; car behaviour unchanged (tests).
2. `R61-02 saddlebags`: horse inventory (needs saddle; slots/weight in `data/horse_care.json`), save + old-save test, E prompt at the horse.
3. `R61-03 boat-hold`: same for boats, save under `boats`.
4. `R61-04 heavy-salvage`: `heavy` items in data, slowdown rule (pure, `game_player`), wiring after water multiplier.
5. `R61-05 noise-rings`: `NoiseKind` + ring pool (cap/lifetime in data) + minimap draw.
6. `R61-06 night-stalker`: new zombie type (data, night-only spawn rule, model) + eye glow mesh. Biggest task; may need its own round.

---

## R62 Field contracts

**EXISTS (building blocks only)**
- Guild task engine (accept/progress/claim, rank rep) in `game_camp/src/guild/`; kinds are only Kill/Fetch/Explore/Clear (`tasks.rs`).
- Car trunk, boats + island crates (`data/island_content.json` `cabinCrates`, `beachCrateM`), horse riding, dog follow, fishing (`game_player/src/fishing/`), `dirty_water` -> boil, items `fish_raw`/`fish_cooked`/`water_bottle`.
- Clock: `world/src/time.rs` `is_night` :65 (night 20:00, day 05:00).

**MISSING**
- Tier table (pay, distance, enemies) in data; no "tier" on guild tasks.
- New task kinds with steps: `Haul { item, from, to, vehicle }`, `Dispatch { place, before_hour, mount }`, `ScentTrail`, `Rations { items }`, `Hunt { zombie_type, area }`.
- Mission items (power crate, sealed crate) in `items.json` (+ `heavy` from R61).
- Dog scent trail: no tracking behaviour in `game_world/src/dogs/` (needs a trail-point list + dog "lead" mode).
- Park stalker hunt **needs R61-06 stalker**.
- Proof of vehicle use ("by car/boat/horse"): no record of how an item got to camp.

**Traps**
- `GuildTaskKind` is serialized in the `guild` save (externally tagged enum): only add variants; old saves carry Kill/Fetch/... unchanged.
- "Subway haul (car)": cars cannot go underground; the job is subway -> street exit -> car trunk -> camp. Needs R61 storage + heavy.
- Steps: today a task is one counter (`progress/target`). Multi-step jobs need a `step` field with `#[serde(default)]`.

**Split (7 tasks)**
1. `R62-01 tiers+steps` (pure): tier table in `data/guild.json`, `step` on `GuildTask`, new kinds, roller picks by tier. Old-save test.
2-6. One task per job (pure step logic + test + small wiring): `haul-subway`, `island-crate`, `horse-dispatch`, `rations`, `dog-scent` (largest).
7. `R62-07 stalker-hunt` (only after the stalker exists).

---

## R63 Ranks, chains, world effects

**EXISTS**
- 5 ranks with rep, `max_recruits` 1-5 and `shop_tier` 1-5 (`data/guild.json` ranks; `guild/rank.rs`, `manager.rs:123`).
- Daily refresh at `reset_hour` 6.0 (= dawn) in guild config.
- Map fog reveal `game_camp/src/map/explore.rs:81` `reveal(centre, radius)` (base for intel maps).
- "Stay dead until next day" memory for street herds: `game_zombie/src/street_herds.rs:26` `killed_on_day`, saved as `street_herds`.

**PARTLY**
- Ranks give recruit slots and shop tier, not field tools. Plan says "squad cap 2-3" but data already allows 5 hired at Legend: decide if "squad cap" = how many may *Follow* at once (new rule) vs hired count.

**MISSING**
- Rank reward table (intel map, saddlebags/holds unlock, squad cap, radio scanner, master keys, town militia) in data + unlock checks.
- **Master keys: there are no locked doors or keys anywhere** (no lock in items/POIs). Needs a lock system first.
- **Radio scanner:** no item, no logic (only the R43 rooftop radio story `game_world/src/radio.rs`).
- **Town militia:** towns are not settlements (`world/src/generator_world.rs:398`), no NPC guards in towns; belongs with R65/R66.
- Chains: no prerequisite/next-task field; nothing unlocks "at dawn" except the general refresh.
- Quieter road: the spawner has no road concept (`game_zombie/src/spawner.rs` context has city/town/biome/tier, no road); roads exist in `world/src/roads/mod.rs:36,84`. Need road-segment ids, a "cleared" rule, and a density multiplier for 3 days.

**Traps**
- `street_herds.rs:11,61` uses a fixed `SECONDS_PER_GAME_DAY = 1440` instead of the clock: wrong day if `minutes_per_game_hour` changes. Use the clock day for the 3-day timer.
- R61 adds saddlebags/holds; R63 gates them by rank. Decide now whether R61 ships them ungated (old players keep them) or gated.
- "Cleared" must be defined (kills on a segment? a herd killed?). Ask the owner only if it changes feel; default: killing a street herd or N zombies within X m of a road segment.

**Split (6 tasks)**
1. `R63-01 rank-rewards` (pure): reward table + `unlocked(reward, rep)`; squad Follow cap rule.
2. `R63-02 intel-maps`: rank reward reveals map regions (reuse `explore.reveal`).
3. `R63-03 chains`: `chain_id`/`chain_step` on tasks, next step offered at next dawn refresh; old-save test.
4. `R63-04 quiet-roads` (pure, `game_zombie`): road segment index + cleared-day record (save key) + spawn multiplier; fix day source.
5. `R63-05 radio-scanner`: item + shows distress jobs (R60) / stalker on minimap.
6. Defer: master keys (needs a lock system) and town militia (needs R65 outposts). Say so in the round plan.

---

## Suggested order risks
R59 waits for R57 merge (+ R58 for "during sieges"). R61-06 stalker blocks R62-07 and R61 eye glow. R60 distress layer feeds R63 radio scanner. Master keys and militia are not doable in R63 without new systems.
