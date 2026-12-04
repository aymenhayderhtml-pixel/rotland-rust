# R58 common: camp nights

Rules: `AGENTS.md`, `tasks/LEAD.md`. Plan: `docs/PLAN_1.3.md` (R58 row, Known traps 2, 3, 6, 7). Decisions: `docs/DECISIONS.md` (2026-12-03 "Camp nights" row; the R58 row the lead adds from `tasks/R58-round.md`).
Round: `tasks/R58-round.md`. Same worker rules as `tasks/R57-common.md` (gate, worktree, `--save-dir=/tmp/<task>-saves`, no sounds, commit only your `Files:`).

## Owner scope
Most nights a small group probes the walls and the guards handle it. Every 5th night a big siege, warned 24 h ahead (red smoke at camp, HUD countdown, map warning). Walls lose HP (3 looks: whole, damaged, breached) and are repaired with wood / scrap. A breach closes the traders until the yard is clear; the bank is never touched. Rescued survivors (teammates on the Guard order) hold the gate during attacks.
Done when: scripted siege under 3 min (walls lose HP, repair works); pictures of the 3 wall looks; old save loads.
Out of scope: stable/kennel (R59), squad orders (R59), Signal Surge siege (R68).

## Verified facts (scout pass at commit 5da4ded, 2026-12-04; grep again, lines move)
- Old night horde: `game_zombie/src/director/system.rs:122-137` emits `CampAttack { size: night_horde_size }` once per night after `night_horde_delay` (data `director.json` `rules.nightHordeDelay` 30, `nightHordeSize` 20). Spawned in `rotland/src/play/spawn.rs:129-201` 70-90 m from the PLAYER, target = gate point `site.local(0,0,-safe_zone_half)`. Harmless today: `think_chase` wanders when the player is in the safe zone (`game_zombie/src/zombie/brain_actions.rs:96-99`).
- Director is NOT saved (`to_save_state` has no caller). `DirectorRulesConfig` literal only in `game_zombie/src/director/config.rs:117`. Test `director_one_night_horde_per_night` (`game/tests/all/director_tests.rs:98`) uses `load_default()`.
- Wall HP logic, never called: `damage_walls`, `repair_walls`, `walls_breached` (`game_camp/src/camp_upgrades/logic.rs:113-150`). `wall_hp` is saved (`rotland/src/camp/upgrades.rs:46,56`). Max per level `data/camp_upgrades.json` walls `wallHp` 0/500/1200/2500. Repair values `wallRepairHp` {wood 25, scrap_metal 50} (`config.rs:97` `wall_repair_hp`).
- `--camp-levels` override sets levels but leaves `wall_hp` 0 (`rotland/src/camp.rs:67-73`, `rotland/src/camp/persist.rs:94-100`): walls look "breached" at once. R58-01 fixes this.
- Wall ring: square, half size `wallRadius` 20, sections 4 m (`world/src/camp_layout/walls.rs:24-77`), gate on local -Z (north) at `local(0,0,-radius)`, north coords -18,-14,-10,-6 and 6,10,14,18 (|coord|<4 skipped). Gate model has a CLEAR 6 m opening (colliders on its towers only, `tools/blender/buildings/camp_gate_wood.py:173-176`). Wall colliders come from the model (`k.collider`), placed by `CampUpgradeView::sync_colliders` (`rotland/src/camp_upgrade_view.rs`).
- `SettlementSite::local(x,y,z)` = `(c*x + s*z, y, -s*x + c*z)`, c = cos(yaw), s = sin(yaw) (`world/src/settlement.rs:98-102`). Safe zone half 17.5 (`data/settlements.json`).
- Night in rotland = `!(6.0..20.0).contains(&hour)` (`rotland/src/app/frame_world.rs:127`). Clock: `play.clock.day` (from 1), `play.hour`. `--hour=H` FREEZES the clock (`rotland/src/app/startup.rs:38-47`).
- Zombie brain: `walk_to_spot(spot)` (`game_zombie/src/zombie/brain_extras.rs:116-122`); private `enter_investigate(spot, bang_on_arrive)` (`:148`) walks there ignoring the player, then `Bang` for `bangSeconds` 20 (`data/zombies.json`), then wanders. `ZombieState` has `Idle, Wander, Investigate, Chase, Attack, Dead, Scream, Eat, Bang` (`game_zombie/src/zombie/state.rs`).
- Zombies (`rotland/src/zombies/types.rs:43-81`): `id: u64`, `kind: String`, `position`, `health.is_dead()`, `brain`. `zombies.spawn_kind(kind, at) -> Option<u64>`, `zombies.alive()`. Spawner despawns zombies 120 m from the player (`data/spawning.json` `despawnDist`). Walker HP 60, brute 400.
- Camp guards shoot with line of sight (`game_camp/src/camp_guards/guards.rs:99-170`); level 0 = 2 guards, 60 dmg, 40 m.
- Safe zone for zombies: `rotland/src/app/frame_sim.rs:70-72` (`player_in_safe_zone`).
- Traders: E on role `trader` / `gunsmith` in `rotland/src/app/frame_world/npc_prompts.rs` (gunsmith `:65-93`, trader/banker `:95-123`). Bank = role `banker`.
- Rescue adds the survivor as a hired teammate (`game_camp/src/rescue.rs:233-257`). Order `Guard` patrols near camp: `game_camp/src/guild/companion/tick.rs:291-333`.
- HUD: `rotland/src/app/frame_ui/hud.rs:194-196` draws the base-siege alert (`rotland/src/siege_view.rs`, offset 74 px). Map: `rotland_ui/src/map_ui/view.rs` `MapView`, built ONLY at `rotland/src/app/frame_ui/hub.rs:94`.
- Camp props: `CampUpgradeView::update(device, pack, library, physics, site, levels)` called at `rotland/src/app/render_frame/stream.rs:56`; props come from `world::camp_upgrade_props(site, levels)`. `library.get(.., building=true)` always casts a shadow; `rotland/src/props/rules.rs:60-77` lists no-shadow prefixes (`green_smoke_`).
- Save: camp systems save in `rotland/src/camp/persist.rs` (`sys.extra.insert("<id>", value)`); a missing key = default (old saves).
- Name clash: `game::building::siege` and `data/siege.json` are the PLAYER-BUILT base siege. R58 uses the names `camp_nights` / `CampNights*` only.

## Design defaults (owner may tune after play test; numbers in `data/camp_nights.json`)
1. Rhythm: a night = 20:00-06:00 and belongs to the day it started. Night N is a SIEGE when N >= `next_siege_day` (first = first multiple of `siegeEveryNights` 5 at or after today), else a PROBE. After a siege, `next_siege_day += 5`.
2. Attack starts `attackDelaySec` 30 s after nightfall. Player within `nearCampM` 150 m of camp: zombies really spawn `spawnDistM` 60 m from the camp centre (probe 6, siege 20 + 2 brutes). Player away: probe = nothing happens; siege = walls lose `awaySiegeWallDamageFrac` 0.5 of max HP and CAN reach 0 = breached (OWNER CHOICE 2026-12-04, see "Away breach" below).
3. Attackers walk to the wall spot nearest to them (`attackSpotOutM` 1.2 m outside) and bang (Bang state). Each banging attacker within `wallReachM` 3 m of the wall does `wallDps[kind]` HP per second (walker 1.0, brute 8.0; max 24 attackers). No walls (level 0) or 0 HP: attackers walk into the yard.
4. Breach = walls at 0 HP (or no walls) with an attack on and a zombie inside the ring. While breached: traders and gunsmith closed, the camp is not a safe zone (zombies attack the player). Clears when no zombie is inside the ring. Bank, board, doctor stay open.
5. Warning: from 24 h before the siege night: red smoke at camp (`camp_red_smoke` prop), HUD line "Siege at nightfall in N h", map warning at the camp icon.
6. Wall looks: whole; damaged (HP below `damagedBelowFrac` 0.5 of max: every 2nd section uses `camp_wall_<tier>_damaged`); breached (0 HP: every section damaged, and the 2 north sections at x = -6 and +6 next to the gate are gone).
7. Repair: E within `repairReachM` 3 m of the wall (inside or outside): takes up to `repairPerPress` 5 items, wood first, then scrap metal (`repairOrder`), restores `wallRepairHp` each. Works any time.
8. Teammates on the Guard order (rescued survivors included) stand at the gate inside (`guardPostInsetM` 3 m from the wall) while an attack or breach is on.
9. Old director night horde switched off (`director.json` `rules.nightHordeEnabled` false).
10. Test mode (any `--camp-night=` flag): `testMode.attackDelaySec` 3, `testMode.spawnDistM` 30, `testMode.wallDamageMult` 10.

## Shared names (tasks must match EXACTLY; full API in R58-02 / R58-03 / R58-05)
- Pure core (02): module `game::camp_nights` (`game_camp/src/camp_nights/`): `CampNightsConfig`, `CampNightsTestMode`, `NightKind { Probe, Siege }`, `CampNights`, `CampNightInput<'a>`, `NightZombie<'a>`, `CampNightOut`, `CampNightEvent`, `AttackerOrder { BangAt(Vec3), EnterYard(Vec3) }`, `CampNightHud { text, wall_fraction, danger }`, fns `repair_take`, `ring_distance`, `event_message`, `event_is_danger`.
- World (03): `world::WallLook { Whole, Damaged, Breached }` with `WallLook::from_hp(hp, max, damaged_below)`, `world::CampNightLook { wall: WallLook, red_smoke: bool }`, `world::camp_upgrade_props_night(site, levels, look, cfg)`. Models `camp_wall_wood_damaged`, `camp_wall_metal_damaged`, `camp_wall_concrete_damaged`, `camp_red_smoke`.
- Hooks (05): `ZombieBrain::bang_at(&mut self, spot: Vec3)`, `CompanionSquad::set_guard_anchor(&mut self, anchor: Option<Vec3>)`, `CompanionSquad::guard_anchor(&self) -> Option<Vec3>`, `DirectorRulesConfig.night_horde_enabled: bool`.
- UI (04): `crate::camp_night_view::draw_camp_night_panel(ctx, text: &str, wall_fraction: Option<f32>, danger: bool)`; `MapView.camp_warning: Option<&'a str>`.
- Flags (01): `--camp-night=warn|probe|siege|breach|siege_view`, `--wall-hp=<0..1>`; `TestFlags.camp_night: Option<CampNightFlag>`, `TestFlags.wall_hp_frac: Option<f32>`, `TestFlags.camp_night_run: Option<CampNightRun>`. Output lines start `camp night:`.
- Wiring (06): field `Camp.nights: game::camp_nights::CampNights`; `Camp::repair_walls_from_bag(&mut self, bag: &mut Inventory) -> Option<(f32, Vec<(String, u32)>)>`; `Camp::night_look(&self) -> world::CampNightLook`; `PlayState::spawn_camp_night_attack(...)`.

## Rules for R58 helpers
- Gate: `tools/gate.sh --task tasks/<your task>.md --quick` while fixing, then the full gate once. Every cargo/game command under `flock /tmp/rotland-heavy.lock`.
- Every new number in Rust: `// data: <file> <key>` or `// new: DECISIONS 2026-12-04 (why)` (that date has DECISIONS rows; do not use another date).
- Test names: start every NEW test fn with your task's `Test:` word (01 `camp_night_flag_`, 02 `camp_nights_`, 03 `wall_look_`, 04 `night_hud_`, 05 `siege_hooks_`, 06 `night_wiring_`, 07 `night_look_wiring_`). Every new `pub` item must be used somewhere (a test counts), or the gate's unused check fails.
- Old saves: new save data gets serde defaults; a test loads JSON with the key missing.
- `game_camp` has no `log` crate: pure code returns errors, never logs.
- Files under ~300 lines. No sounds, no light sources. Ground stays green. Blender only `flock /tmp/rotland-blender.lock blender -b --python <script>`; look at every preview.

## Away breach (OWNER CHOICE 2026-12-04, overrides any "never break" wording)
- A siege while the player is away can take walls to 0 HP. Then the camp is breached: `WallsBreached` fires, traders are closed.
- `CampNightsSave` also keeps `pending_yard: bool` (serde default false), set by an away breach.
- When the player next comes within `nearCampM`, `probeSize` zombies spawn in the yard and `pending_yard` clears; `YardCleared` only after they are gone.
- R58-02 implements and tests this (including save round trip); R58-06 spawns the yard group.

