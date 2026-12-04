# R59 common: stable, kennel, squad

Rules: `AGENTS.md`, `tasks/LEAD.md`. Plan: `docs/PLAN_1.3.md` (R59 row, Known traps 5, 6, 7). Audit: `docs/AUDIT_R59_R63.md` (R59 section; its line numbers are from 5da4ded, grep again). Decisions: `docs/DECISIONS.md` (the R59 row is in `tasks/R59-round.md`; the lead pastes it).
Round: `tasks/R59-round.md`. Same worker rules as `tasks/R58-common.md` (gate, own worktree, `--save-dir=/tmp/<task>-saves`, no sounds, commit only your `Files:`).

## Owner scope (locked 2026-12-04)
- Stable (horse) and kennel (dog) models at camp. When a camp night attack starts and the animal is in camp, it goes BY ITSELF into its pen, is safe (never targeted, never bitten) and heals there, and comes out after the attack. Outside camp both can still die for good.
- Squad orders: Follow / Hold (stand here) / Stay back (follow far behind, fight only if attacked). ONE KEY switches all nearby recruits at once; a HUD message shows the new order. Existing Stay and Guard orders stay. Old saves keep working: only add enum variants, never rename.
- Recruits revive a downed player (Follow, Hold and Stay back, when within `teammateRange`). The player revives a downed recruit: prompt + hold E, timing `reviveSeconds` from `data/downed.json`. Downed recruits still recover at dawn if not revived.
- Heal rates and every new number go in `data/*.json`.

Done when: tests (horse/dog not targeted or bitten inside the pen; revive both ways; old save loads); pictures of stable, kennel, order HUD, revive prompt; scripted pen run per animal under 3 min; camp FPS average at least 20; old save COPY loads.
Out of scope: job board (R60), saddlebags (R61), Signal Surge (R68).

## Verified facts (scout pass at commit ca3fb982, 2026-12-04; grep again, lines move)
Horse
- Not targeted in camp: `game_zombie/src/horse_target.rs:64-71` `pick_target(.., horse_in_camp, ..)`, fed by `rotland/src/app/frame_sim.rs:106-116` (`settlements().iter().any(contains)`). Keep this rule.
- Heal: only feed and bandage. `game_world/src/horses/danger.rs:249` `heal_feed` (`cfg.feed_heal_hp`), `:254` `heal_bandage`. Config from `data/horse_danger.json` (`danger.rs:66`). `data/horse.json` `maxHealth` 100.

Dog
- Zombie bite on the dog: `game_world/src/dogs/combat.rs:248-279` `take_bites_from_zombies`; damage is the literal `amount: 10.0` at `:268` (no source tag). The dog's own bite uses `cfg.bite_damage` (`:232`, `data/dog.json` `biteDamage` 15).
- Regen: `game_world/src/dogs/dog.rs:202` `regenerate` (`regenPerSecond` 1 after `regenDelaySeconds` 10).
- Modes: `game_world/src/dogs/mode.rs:11` `DogMode { Follow, Stay, Home }` (saved). `dogs/manager.rs:90` `go_home` walks to camp then Stay. `dogs/manager.rs:254` `targets()` lists what zombies may hit.

Recruits and squad
- `game_camp/src/guild/recruits.rs`: `RecruitState` `:17` (`IdleAtCamp`, `FollowingPlayer`, `GuardingCamp`, `Dead`; serde snake_case, saved); `RecruitOrder` `:27` (`Stay`, `Follow`, `Guard`); `set_order` `:77` maps order to state; roster `set_order` `:265`.
- `game_camp/src/guild/companion/squad.rs`: member `downed` `:22`; `set_guard_anchor` `:60` (R58); `damage` `:158`; `targets` `:188` (downed skipped); `on_morning` `:198` recovers at `companions.json` `recoverHealthFraction` 0.5; `saved_health` `:237`; `set_health` `:245`; state to order map `:266-267`.
- `game_camp/src/guild/companion/tick.rs`: formation counts Follow only (`:33`); `match member.order` arms at `:259`, `:292`, `:304`, `:347`. Logic for new orders goes in a new file (tick.rs is 377 lines).
- Recruit revives the player: `rotland/src/app/frame_team_revive.rs:25` `step_player_revive`; eligibility at `:36-46` (`FollowingPlayer` only, alive, within `frame.teammate_range`); test at `:137`. Called from `rotland/src/app/frame_team.rs:261`. Dawn recovery: `frame_team.rs:136-145`.
- Downed numbers `data/downed.json`: `reviveSeconds` 4.0, `teammateRange` 12.0, `reviveHealth` 25.0, `selfReviveSeconds` 6.0, `bleedOutSeconds` 30.0.
- Order UI: `rotland_ui/src/camp_ui/guild/recruits_ui.rs:124-142` (Stay / Follow / Guard buttons). Order text: `rotland/src/app/frame_team.rs:302` `order_label`. Set path: `rotland/src/guild_play.rs:107` `set_recruit_order`.

Keys
- `game/src/keybinds/actions.rs`: 32 bindable actions; `game/tests/all/keybinds_tests.rs:12` asserts 32 (a new action makes it 33: update that line).
- Used: W S A D, Shift, Space, C, E, R, V, F5, F9, 1-6, Tab, L, J, M, P, Q, G, K, arrows, B. Raw (not bindable): F and T (car, boat), H (horse).
- FREE (grep): N, O, U, X, Y, Z, I. Proposed squad key: N.

Camp and models
- Camp zone: `world/src/settlement.rs:105` `contains(p, padding, cfg)`. Layout data: `data/camp_layout.json` (`doctorOffset` `[x, z]` site-local, `doctorYaw`, lines 20-21). Props: `world/src/camp_layout/{mod.rs, buildings.rs, walls.rs, types.rs}`; `mod.rs:36` `camp_upgrade_props_night`.
- Collider pattern: `tools/blender/buildings/camp_gate_wood.py:173-176` (`k.collider` on tower parts only).
- Animal scripts: `tools/blender/animals/` (`build_horse.py`, `horse_mesh.py`, `build_dog.py`, `dog_mesh.py`, `build_saddle.py`).
- Camp poses: `rotland/src/app/test_flags/camp_pose.rs` (enum with `north`, `inside`, `overview`; `camp_pose_xz` near `:107`).
- R58 night attack: `game_camp/src/camp_nights/`, `rotland/src/app/frame_camp_nights.rs`.
- Big files (new logic goes in NEW files): `rotland/src/app/frame_input.rs` 493, `game/src/keybinds/actions.rs` 282, `rotland/src/app/test_flags/mod.rs` 324, `game_camp/src/guild/companion/tick.rs` 377, `game_camp/src/guild/recruits.rs` 304, `rotland/src/app/frame_sim.rs` 340, `rotland/src/downed_play.rs` 337, `game_world/src/dogs/combat.rs` 285.

## Shared names (tasks must match EXACTLY)
- 01 `data/camp_layout.json`: `stableOffset` [x, z], `stableYaw`, `stableHalf` [hx, hz], `kennelOffset`, `kennelYaw`, `kennelHalf` (site-local, like `doctorOffset`). Models `camp_stable`, `camp_kennel` (`assets/models/buildings/*.glb`, packed).
- 01 world (`world/src/camp_layout/pens.rs`): `pub enum PenKind { Stable, Kennel }`, `pub struct PenPlace { pub centre: Vec3, pub half: Vec2, pub yaw: f32 }`, `pub fn camp_pen_place(site, cfg, kind) -> PenPlace`, `pub fn camp_pen_props(site, cfg) -> Vec<PropInstance>`.
- 02 `game_world::pens` (`game_world/src/pens/`): `PenBox::new(centre: Vec2, half: Vec2, yaw: f32)`, `PenBox::contains(&self, p: Vec3) -> bool`, `pen_heal(hp: f32, max: f32, per_second: f32, dt: f32) -> f32`. `Dogs::set_in_kennel(&mut self, bool)` (zombies skip a dog in its kennel). `HorseDanger` (the struct with `heal_feed`, `danger.rs:249`): `stable_heal_tick(&mut self, cfg: &DangerConfig, dt: f32)`. Data: `dog.json` `zombieBiteDamage` 10, `penHealPerSecond` 4; `horse_danger.json` `stableHealPerSecond` 3.
- 03 `RecruitOrder::{Hold, StayBack}`, `RecruitState::{HoldingPost, StayingBack}` (new snake_case names `holding_post`, `staying_back`). `RecruitOrder::can_revive(self) -> bool` (Follow, Hold, StayBack). `CompanionSquad::revive(&mut self, id: &str, events: &mut Vec<CompanionEvent>) -> bool` (health = max * `recoverHealthFraction`, new event `CompanionEvent::Revived { companion }`). Pure key helpers in `game_camp/src/guild/companion/order_keys.rs`: `next_order(RecruitOrder) -> RecruitOrder` (Follow to Hold to StayBack to Follow; Stay and Guard go to Follow), `order_message(RecruitOrder, count: usize) -> String`, `order_label(RecruitState) -> &'static str`, `in_order_range(...)`. Data `companions.json`: `orderRangeM` 25, `stayBackDistance` 14, `recruitReviveReachM` 2.5. `CompanionSquad::hold_here(&mut self, id: &str, at: Vec3)` sets the hold point. Hold point is runtime only (not saved): a recruit loaded as `holding_post` stands at its camp slot.
- 04 test flags: `--horse-hp-frac=<0..1>`, `--dog-hp-frac=<0..1>`, `--downed-recruit`, `--camp-pose=stable|kennel`, `--pen-run=horse|dog`. Output lines start `pen run:`. Pure judge `PenRun` in `rotland/src/app/test_flags/pen_run.rs`.
- 05 wiring: uses all of the above. Adds `Dogs` mode `DogMode::Kennel` (new variant, see round file).

## Rules for R59 helpers
- Gate: `tools/gate.sh --task tasks/<your task>.md --quick` while fixing, then the full gate once. Every cargo/game command under `flock /tmp/rotland-heavy.lock`.
- Every new number in Rust: `// data: <file> <key>` or `// new: DECISIONS 2026-12-04 (why)`. Every new number in data: a short note in the Worker notes.
- Test names: start each NEW test fn with your task's `Test:` word (01 `pen_model_`, 02 `pen_rules_`, 03 `squad_order_`, 04 `squad_flag_`, 05 `pen_wiring_`). Every new `pub` item must be used somewhere (a test counts), or the unused check fails.
- Old saves: new save data gets serde defaults. A test loads JSON with the key missing.
- `game_camp` has no `log` crate: pure code returns errors, never logs.
- Files under ~300 lines. No sounds, no light sources. Terrain and grass stay green. Blender only `flock /tmp/rotland-blender.lock blender -b --python <script>`; look at every preview.
- Lead-only shared lines (`*/src/lib.rs`, `mod` lines in `mod.rs`, `game/tests/all/main.rs`): add them only to run the gate, revert, and write them in Worker notes.
