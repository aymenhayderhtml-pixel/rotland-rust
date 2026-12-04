# R57 common: camp upgrades for real

Rules: `AGENTS.md`, `tasks/LEAD.md`. Plan: `docs/PLAN_1.3.md` (R57 row). Decisions: `docs/DECISIONS.md` (2026-12-04 R57 row).
Round: `tasks/R57-round.md`. Same worker rules as `tasks/R56-common.md` (gate, worktree, `--save-dir=/tmp/<task>-saves`, no sounds, commit only your `Files:`).

## Owner scope
Each camp upgrade line does what its text says, and the built parts show the level.
Done when: a test per upgrade line, camp pictures per level, an old save loads and applies its levels.
Out of scope (R58): wall damage, wall HP use, repair, sieges. Wall tiers are LOOK only.

## Verified facts (scout pass, 2026-12-04)

### Upgrade text (what the player reads), `rotland/src/camp/upgrades.rs:81-121`
- Walls `:100`: "+N Wall HP, +M m safe zone".
- Guards `:104`: "N guards (D dmg, R m)".
- Workshop `:108`: "Unlocks tier N crafting recipes".
- Traders `:116`: "+N stock slots (Doctor, Mechanic)".
- Gunsmith `:120`: "Unlocks tier N gunsmith stock".
- Level 0 summaries `:83-87`: "No perimeter walls", "2 basic camp guards", "Basic hand crafting", "Single trader stock", "Basic pistol & ammo".

### What works today
| Line | Effect | Status | Where |
|---|---|---|---|
| Walls | safe zone +M m | WORKS (2 callers only: hint and HUD) | `rotland/src/app/frame_camp.rs:108`, `rotland/src/app/frame_ui/hud.rs:103` |
| Walls | wall HP | stored and shown only; R58 uses it | `game_camp/src/camp_upgrades/logic.rs:113-150` |
| Walls | wall tiers (wood, metal, concrete) | VISIBLE, works | `world/src/camp_layout/walls.rs:15-22` |
| Guards | damage, range, fire interval | WORKS (applied each frame) | `rotland/src/app/frame_camp.rs:157-161`, `game_camp/src/camp_guards/guards.rs:164,188,240` |
| Guards | guard count | BROKEN: always 2 guards | `game_camp/src/camp/npc.rs:136-157` (two fixed `guard` NPCs), `game_camp/src/camp/director.rs:40-45` |
| Guards | towers | VISIBLE (wood L1-2, metal L3), no guard on them | `world/src/camp_layout/buildings.rs:18-62` |
| Workshop | recipe tier | WORKS | `rotland/src/app/frame_ui/camp.rs:38` |
| Workshop | visible parts | VISIBLE per level (`camp_workshop_1..3`) | `world/src/camp_layout/buildings.rs:64-80` |
| Traders | stock slots | BROKEN: `trader_slots_bonus` unused; the trader always lists all 24 kinds | `game_camp/src/camp_upgrades/config.rs:186`, `rotland_ui/src/camp_ui/draw_shop.rs:37` |
| Traders | stock tier | BROKEN: `trader_stock_tier` unused | `game_camp/src/camp_upgrades/config.rs:189` |
| Traders | Doctor (heal $30) | WORKS (upgrades screen button) | `rotland/src/app/frame_ui/camp.rs:52-63`, `rotland_ui/src/camp_ui/upgrades/chrome.rs:96` |
| Traders | Mechanic (repair $50, +300 condition to each damaged car) | WORKS | `rotland/src/app/frame_ui/camp.rs:65-88`, `chrome.rs:110` |
| Traders | doctor / mechanic visible | VISIBLE (L2 doctor, L3 mechanic) | `world/src/camp_layout/buildings.rs:82-99` |
| Gunsmith | tier gates camp stock | WORKS (tier = gunsmith level) | `rotland/src/app/frame_world/npc_prompts.rs:81-88`, `game_camp/src/gunsmith/actions.rs:102-105` |
| Gunsmith | visible parts | NONE per level (bench always) | `world/src/camp_layout/buildings.rs:101-114` |

Other facts:
- Doctor and mechanic numbers are literals (`cost = 30` at `frame_ui/camp.rs:53`, `cost = 50` at `:66`, `repair(300.0)` at `:72`; labels `chrome.rs:96,110`). Comments say "data:" but no key exists in `data/camp_upgrades.json`.
- `gate_count` (`camp_upgrades/types.rs` CampEffects) is unused; the ring always has one gate (`world/src/camp_layout/walls.rs:42-44`). The text never promises gates. Leave it.
- Levels: saved under `settlements.camp_upgrades` (`rotland/src/camp/upgrades.rs:34-72`), loaded in `rotland/src/camp/persist.rs:86-87`. Gunsmith also has a legacy key `gunsmith_level` (`persist.rs:17-19,68-70`).
- Props follow levels every frame: `rotland/src/app/render_frame/stream.rs:56` calls `CampUpgradeView::update` with `camp.levels()`. `rotland/src/camp_upgrade_view.rs:140-165` rebuilds props and colliders from the SAME prop list (model and collider from one `PropInstance`), so new parts get colliders for free.
- Test override: `--camp-levels=W,G,K,T[,S]` already works (`rotland/src/camp_upgrade_view.rs:19-65`, applied `rotland/src/camp/persist.rs:94-100`).
- Camp guard posts are built each frame from `fixed_npcs` with role `guard` (`rotland/src/app/frame_sim_actors.rs:21-40`). Guard NPCs are created once in `start_world` (`rotland/src/app/start_world.rs:189-198`), so a level change needs a rebuild (wave 2).
- Tower guard height: the wood tower's `guard_1` empty sits on a platform at z 6.0 (`tools/blender/buildings/camp_tower_wood.py` header and `PLATFORM_Z`); the metal tower platform is z 7.0 (`camp_tower_metal.py` header). These are not in data yet.
- Metal tower already has a static spotlight (`tools/blender/buildings/camp_tower_metal.py:133-140`).
- Trader stock is one list: `data/economy.json` `stock` (24 kinds); restock in `game_camp/src/economy/trader.rs:85-102`, `Trader::tick` called from `rotland/src/camp.rs:101`.
- Camp layout keys: `data/camp_layout.json` (tower corners, guard tower corners `"1":[1]`, `"2":[1]`, `"3":[1,3]`, workshop, doctor, mechanic, gunsmith offsets). Loader `world/src/camp_layout/types.rs` (pub fields, `load_default`).
- Camp scripts are run one by one: `flock /tmp/rotland-blender.lock blender -b --python tools/blender/buildings/<name>.py`, then `flock /tmp/rotland-heavy.lock cargo run --release -p baker`. Models land in `assets/models/buildings/`, pack is `assets/models.pack` (gitignored).

## Design defaults (owner may tune after play test)
1. **Guards**: guard count = 2 ground guards (existing `npc_guard_1/2`) + one guard per guard tower. Tower guards stand on the tower's `guard_1` point (corner position + platform height). L1 = 3, L2 = 3, L3 = 4, matching `data/camp_upgrades.json` `guardCount`. Guard damage, range and fire interval keep working. (new: DECISIONS 2026-12-04)
2. **Floodlights** (L3 "Twin Towers & Spotlight"): two floodlight masts at the two tower corners WITHOUT a tower at L3 (corners 0 and 2, data `floodlightCorners`). Cheap: NO dynamic light source, no extra shadow casters; the lamp glass glows at night (self-lit mesh, R57-05). (new: DECISIONS 2026-12-04)
3. **Traders**: visible stock kinds = `traderBaseSlots` 12 (data) + the cumulative bonus of every level 1..current (bonuses 4, 4, 6, 8), capped at the stock list length. Level 0 shows 12 kinds (today 24): confirmed by the owner 2026-12-04. (new: DECISIONS 2026-12-04)
4. **Stock tier** (L4 "Second Trader"): restock quantity times `traderStockMultipliers[tier]` = [1.0, 2.0] (data). Name says "Second Trader" but NO second NPC is built: a second stall and double restock (confirmed by the owner 2026-12-04). (new: DECISIONS 2026-12-04)
5. **Doctor and mechanic**: same behaviour, numbers moved to `data/camp_upgrades.json` (`doctorHealCash` 30, `mechanicRepairCash` 50, `mechanicRepairAmount` 300). Labels read the data. (data: camp_upgrades.json)
6. **Visible parts per level** (all new models are detailed low-poly, blender-art rules, never plain boxes):
   - Walls L1 wood, L2 metal, L3 concrete ring + gates: EXISTS.
   - Guards L1-L2 one wood tower with a guard: towers EXIST, guard NEW. L3 two metal towers with spotlight: EXISTS, guards NEW, plus floodlight masts NEW.
   - Workshop L1-L3: EXISTS.
   - Traders L1 stall NEW, L2 doctor EXISTS, L3 mechanic EXISTS, L4 second stall NEW.
   - Gunsmith L1 reloading press NEW, L2 armory rack NEW, L3 canopy NEW.
7. **Walls**: safe zone keeps working; wall HP stays as now (shown, not used until R58).

## Data keys (new; each with its loader field in its config .rs)
- `data/camp_upgrades.json` root: `traderBaseSlots` (12), `traderStockMultipliers` ([1.0, 2.0]), `doctorHealCash` (30), `mechanicRepairCash` (50), `mechanicRepairAmount` (300). Loader: `game_camp/src/camp_upgrades/config.rs` (serde defaults so old copies load).
- `data/camp_layout.json`: `towerWoodPlatformY` (6.0), `towerMetalPlatformY` (7.0), `floodlightCorners` ([0, 2]), new offsets for trader stall(s), gunsmith press, rack, canopy. Loader: `world/src/camp_layout/types.rs` (serde defaults = current values).

## Shared names (tasks must match EXACTLY)
- Test flags (R57-01): `--camp-levels=max` (all levels at max, `rotland/src/camp_upgrade_view.rs`), `--camp-pose=north|east|south|west|inside|overview` (`rotland/src/app/test_flags/camp_pose.rs`). Pose label goes into a HUD notification: `"Camp pose <side>, levels W<w> G<g> K<k> T<t> S<s>"`.
- Guard posts (R57-02, `game_camp/src/camp/director.rs`): `CampLifeDirector::set_guard_level(&mut self, guards_level: u8, layout: &world::CampLayoutConfigData, cfg: &SettlementConfigData, wood_y: f32, metal_y: f32) -> bool` (true when the NPC list changed). Tower guard ids `npc_guard_tower_<n>` (n from 1). Ground guards `npc_guard_1/2` never change.
- Pure helper (R57-02): `game_camp/src/camp/guard_posts.rs`: `pub fn tower_guard_positions(site: &SettlementSite, layout: &CampLayoutConfigData, guards_level: u8, wood_y: f32, metal_y: f32) -> Vec<(Vec3, f32)>`.
- Trader slots (R57-03): `CampEffects.trader_slots: u32` (cumulative total, capped at the stock length by the caller) and `CampEffects.trader_restock_mult: f32`. `rotland_ui` `CampView.trader_visible: usize`.
- Layout (R57-04): `CampLayoutConfigData` new pub fields `tower_wood_platform_y: f32`, `tower_metal_platform_y: f32`, `floodlight_corners: Vec<usize>`, and the new offsets. Placement fn `camp_upgrade_props_with_config` unchanged in signature.

## Shared lines (lead adds at merge, text copied from Worker notes)
- `game/tests/all/main.rs`: `mod camp_guard_posts_tests;` (02).
- Other new test files: none. 03 and 04 edit existing test files only.

## Rules for R57 helpers
- Gate: `tools/gate.sh --task tasks/<your task>.md --quick` while fixing, then the full gate once. Every cargo/game command under `flock /tmp/rotland-heavy.lock`.
- Every new number: `// data: <file> <key>` or `// new: DECISIONS 2026-12-04 (why)`.
- Old saves: new save data needs serde defaults; a test loads JSON with the key missing.
- Every visible solid part: its collider comes from the same prop list (do not add a second list).
- Every new camp model: a unit test that the prop list places it at each level where it should appear.
- Test names: start every NEW test function name with your task's `Test:` word (01 `camp_pose_`, 02 `camp_guard_posts_`, 03 `trader_perks_`, 04 `camp_parts_`, 05 `guard_wiring_`), so the gate's filter runs it. Existing tests you edit keep their names.
- Read `docs/CODEMAP.md` only to find files; use grep, do not trust old line numbers.
- Blender: only `flock /tmp/rotland-blender.lock blender -b --python <script>`; look at every preview.
- Files under ~300 lines. No sounds. No light sources. Ground stays green.
