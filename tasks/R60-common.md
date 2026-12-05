# R60 common: one job board

Rules: `AGENTS.md`, `tasks/LEAD.md`. Plan: `docs/PLAN_1.3.md` (R60 row, Known traps 5, 6, 7). Audit: `docs/AUDIT_R59_R63.md` (R60 section and Cross-round facts; line numbers drift, grep the names). Decisions: the R60 row in `docs/DECISIONS.md`.
Round: `tasks/R60-round.md`. Same worker rules as `tasks/R59-common.md` (gate, own worktree, `--save-dir=/tmp/<task>-saves`, no sounds, commit only your `Files:`).

## Owner scope (plan v1.3, R60 row)
- ONE "Job Board" screen with 3 tabs: **Quick Bounties** (the existing bounties), **Field Contracts** (the existing guild tasks), **Radio Distress** (NEW rescue calls).
- The bounty NPC opens the board on Quick Bounties. The guild NPC opens it on Field Contracts. The Guild screen keeps recruits and the shop, plus a button "Job board".
- Radio Distress: up to 3 calls, picked from rescue spots that are not rescued yet, refreshed at dawn (same hook as the guild board reset). Accept = the call gets a HUD row and a map pin. At most 3 accepted. Rescuing a survivor without accepting still works exactly as now.
- Hub tab "Bounties (J)" becomes "Jobs (J)" with the same 3 tabs. Rights: see R60-08 (read-only today; Radio accept is the one new action).
- One HUD tracker for all three sources, max 4 rows (data), replacing the guild-only tracker.
- Map: a job pin for accepted jobs that have a position: guild Explore (town place), guild Clear (nearest known building of that type; no pin + a notice if none is known), distress call. Kill / Fetch: no pin. Clear-POI bounty pin: the existing `Bounty` pin, unchanged.
- No existing action may be lost. Old saves load and keep every bounty, guild task and rescued id.

## Verified facts (scout pass on main at 11f6b03e, 2026-12-05; grep again)
Bounties
- `game_camp/src/bounties/def.rs:67` `BountyDef` (`id`, `bounty_type`, `progress`, `target`); `:113` `is_done`; `:118` `target_xz`.
- `game_camp/src/bounties/manager.rs:66` `active()`, `:62` `offered()`, `:130` `accept`, `:170` `abandon`, `:178` `claim`. Save: `:229` `to_save`, `:234` `from_save`.
- `game_camp/src/bounties/config.rs:6` `CLEAR_POI = "clear_poi"`.
- Bounty pin: `game_camp/src/map/markers.rs:80-86` (only CLEAR_POI, not done).
- Bounty HUD: `rotland_ui/src/camp_ui/draw_bounties.rs:141` `draw_bounty_tracker`, called every frame from `rotland/src/app/frame_ui/camp.rs:46` (shown even while a camp screen is open).
- Camp bounty list: `rotland_ui/src/camp_ui/draw_bounties.rs:11` `draw_bounties(ui, state, view) -> Option<CampAction>`; actions `CampAction::Accept` `:54`, `Abandon` `:116`, `TurnIn` `:122`.
- Hub bounty tab: `rotland_ui/src/hub_ui/draw_bounties.rs:11-132` READ-ONLY (returns `None` at `:132`).

Guild tasks
- `game_camp/src/guild/tasks.rs:7-22` `GuildTaskKind { Kill, Fetch { item_id }, Explore { place_name }, Clear { poi_id } }`. `poi_id` is a BUILDING TYPE (`data/guild.json` `poi_id`: `house_small`, `gas_station`, `shop`), see `game_camp/src/guild/roller.rs:69-72`.
- `game_camp/src/guild/tasks.rs:34` `GuildTask` (`id`, `title`, `kind`, `target`, `progress`), `:63` `is_done`.
- Guild manager: `game_camp/src/guild/manager.rs` (`refresh_morning` `:160`, `last_refresh_day` `:155`); save struct `game_camp/src/guild/save.rs:11` `GuildState` (`active_tasks`, `offered_tasks`).
- Clear event maps the zombie site to its building type: `rotland/src/app/frame_sim_zombies.rs:354-361`.
- Guild tracker: `rotland/src/guild_task_view.rs:14` `MAX_ROWS = 3` (`// data: guild.json max_active`), `:27` `draw_task_tracker(ctx, rows: &[TaskRow], below)`. Rows: `game_camp/src/guild/task_hooks.rs:322` `TaskRow { title, progress, target, ready }`, `:331` `tracker_rows`. Panel: `rotland/src/app/frame_guild.rs:132` (`guild_panel.rows = tracker_rows(...)`). Shown from `rotland/src/app/frame_ui/hud.rs:213-220` (hidden while camp screen, hub, gunsmith or menu is open).
- Guild screen: `rotland_ui/src/camp_ui/guild/mod.rs` `draw_guild` `:20`; 3 columns `:37-44` (tasks `[0]`, recruits `[1]`, shop). Tasks column: `rotland_ui/src/camp_ui/guild/tasks_ui.rs:46` `draw_tasks_column` (actions `GuildCampAction::{ClaimTask, HandIn, AbandonTask, AcceptTask}`, `:126-200`).
- Camp actions enum: `rotland_ui/src/camp_ui/action.rs:9` `CampAction` (`Guild(GuildCampAction)` at `rotland/src/camp/actions.rs:88`).

Camp screens and NPCs
- `rotland_ui/src/camp_ui/screen.rs:5-13` `CampScreen { Shop, Bank, Crafting, Bounties, Upgrades, Guild }`; titles `:22` "Bounty board", tab names `:34` "Bounties". KEEP the variant name `Bounties` (renaming breaks `npc_prompts.rs:104`, `startup.rs:81`, tests).
- Tab row: `rotland_ui/src/camp_ui/draw.rs:110-120`; dispatch `:157` `CampScreen::Bounties => draw_bounties(...)`. Upgrades header tabs: `rotland_ui/src/camp_ui/upgrades/chrome.rs:26`.
- Camp UI state: `rotland_ui/src/camp_ui/state.rs:7-13` `CampUiState { screen, requested_screen, selected_row, count, status }`.
- NPC roles: `rotland/src/app/frame_world/npc_prompts.rs:102-106` (`bounty*` to Bounties, `guild` to Guild).
- Startup flags: `rotland/src/app/startup.rs:64-83` (`--hub=`, `--camp-screen=shop|bank|crafting|bounties|upgrades|board|guild`).
- CampView literal: `rotland/src/app/frame_ui/camp.rs:27-44` (struct literal, so a new field must be added there too). `..CampView::default()` is used in tests.
- Camp action apply: `rotland/src/camp/actions.rs:9` `match action` (check for a `_` arm before adding a variant).
- Camp tick: `rotland/src/camp.rs:108-115` (`tick` runs bounties, then `guild.refresh_morning`, returns `morning`); caller `rotland/src/app/frame_camp.rs:147`.

Hub
- `rotland_ui/src/hub_ui/screen.rs:5-13` `HubTab { Profile, Bag, Skills, Bounties, Map, Settings }`; labels `:31` "Bounties (J)", `:43` "Bounties".
- Hub view: `rotland/src/app/frame_ui/hub.rs:70` (`bounty_manager: Some(&play_state.camp.bounties)`).
- Hub tests: `rotland_ui/src/hub_ui/tests.rs:16-38` (tab order).

Rescues
- `game_camp/src/rescue_place.rs:36-46` `RescueSpot { id, poi_id, building_id, name, role, level, daily_wage, max_health, position: Vec3, yaw }`.
- `game_camp/src/rescue.rs:116-119` `RescueState { config, spots, rescued_ids: HashSet<String> }`; `:148` `active_spots()`; `:153` `is_rescued(id)`; `:133` `restore_rescued`.
- Rescue save: `rotland/src/rescue_play.rs:61-69` writes `rescued_ids` INTO the `"guild"` entry (keep it). `:74` `interact_tick` (E prompt). Data: `data/rescue.json`.

Saves
- `save/src/file.rs:70` `Systems.extra: HashMap<String, Value>` (flatten). Camp writes: `rotland/src/camp/persist.rs:21` (`bounties`), `:22-24` (`guild`); reads `:75` (`bounties`), `:81` (`guild`). New key `distress` goes here.

Map
- `game_camp/src/map/markers.rs:12-21` `MapMarkerKind { Camp, Building, Bounty, Death, Waypoint, Car }`; `:25` `MapMarker { kind, position: Vec2, building_type, dim }`; `:60-64` `collect_markers(state, camps, bounties)`.
- `game_camp/src/map/state.rs:14-18` `MapBuilding { id, building_type, position: Vec2, looted }`; `:35-42` `MapState { explore, found: Vec<MapBuilding>, death_spot, waypoint, parked_cars }`.
- Minimap: `game_camp/src/map/minimap.rs` `collect_minimap_markers` (7 params; an 8th param breaks clippy), called from `rotland/src/app/minimap.rs:225`.
- Marker matches (must get a new arm if a variant is added): `rotland/src/app/minimap_draw.rs:221` (Bounty arm), `rotland_ui/src/map_ui/draw.rs:173-179` (Bounty arm), collect call `rotland_ui/src/map_ui/draw.rs:165`.

Tests and flags
- Test flags: `rotland/src/app/test_flags/mod.rs` (352 lines, near the limit: new code in new files). Parse helper: `test_flags/parse.rs`. Camp pose flags: `test_flags/camp_pose.rs`.
- Facade: `game/src/lib.rs:61,70,78` glob re-exports of `game_camp::{bounties, guild, map}`. `game_camp/src/lib.rs:5-21` `pub mod` list.
- Test folder: `game/tests/all/main.rs` (one `mod` line per file). No `log` crate in `game_camp` (pure code returns errors).

Data
- Existing: `data/bounties.json`, `data/guild.json` (`max_active`), `data/rescue.json`, `data/camp_layout.json`.
- NEW: `data/jobs.json` (R60-01 creates it): `offerCount` 3, `maxAccepted` 3, `trackerMaxRows` 4.

## Shared names (tasks must match EXACTLY; wave 1 tasks cannot compile against each other, so use only these names)
- 01 `game_camp::distress` (`game_camp/src/distress/`): `DistressConfig { offer_count: usize, max_accepted: usize }`; `DistressCall { id: String, name: String, position: [f32; 3] }` (serde); `DistressState` with `new(config)`, `offers() -> &[DistressCall]`, `accepted() -> &[DistressCall]`, `refresh_offers(&mut self, spots: &[(String, String, [f32; 3])], seed: i32, day: i32)`, `prune_rescued(&mut self, is_rescued: &dyn Fn(&str) -> bool) -> Vec<DistressCall>`, `accept(&mut self, id: &str) -> Result<DistressCall, DistressAcceptError>`, `abandon(&mut self, id: &str) -> bool`, `to_save(&self) -> serde_json::Value`, `from_save(&mut self, v: &serde_json::Value) -> Result<(), String>`. Save key `distress`.
- 02 `rotland_ui::camp_ui::jobs`: `JobTab { Quick, Field, Radio }` (default Quick); `CampUiState.job_tab: JobTab`; `DistressRow { id: String, name: String, accepted: bool }`; `DistressTabInfo { rows: Vec<DistressRow>, accepted: usize, max_accepted: usize }` (Default); `CampView.distress: DistressTabInfo`; `CampAction::AcceptDistress { id: String }`, `CampAction::AbandonDistress { id: String }`.
- 03 `game_camp::jobs`: `JobSource { Bounty, Guild, Distress }`; `JobRow { source: JobSource, title: String, progress: u32, target: u32, ready: bool }`; `job_rows(bounties: &[BountyDef], guild_tasks: &[GuildTask], distress_names: &[String]) -> Vec<JobRow>`; `cap_rows(rows: &[JobRow], max: usize) -> &[JobRow]`; `TrackerConfig { max_rows: usize }` from `data/jobs.json` key `trackerMaxRows`.
- 04 `game_camp::map` (`job_pins.rs`): `JobPinSources<'a> { player_xz: Vec2, explore_places: &'a [(String, Vec3)], explore_names: &'a [String], clear_building_types: &'a [String], found: &'a [MapBuilding], distress_spots: &'a [[f32; 3]] }`; `job_pin_markers(src: &JobPinSources) -> (Vec<MapMarker>, Vec<String>)` (the Vec<String> = notices, e.g. "No known house on the map"); `MapMarkerKind::Job`.
- 06 (core wiring, `rotland/src/app/frame_ui/job_view.rs` created here, used by 07 and 08): `Camp.distress: DistressState`; `Camp::accept_distress(&mut self, id) -> String`, `Camp::abandon_distress(&mut self, id) -> String`; `rotland/src/distress_play.rs` (`sync(...)`: dawn refresh + prune); `rotland/src/app/frame_ui/job_view.rs` (`distress_info(&DistressState) -> DistressTabInfo`, `tracker_rows(&Camp) -> Vec<JobRow>`, `pin_sources(...)`).

## Rules for R60 helpers
- Gate: `tools/gate.sh --task tasks/<your task>.md --quick` while fixing, then the full gate once. Every cargo/game command under `flock /tmp/rotland-heavy.lock`.
- Every new number in Rust: `// data: <file> <key>` or `// new: DECISIONS 2026-12-05 (why)`. Numbers in JSON get a line in Worker notes.
- Test names: start each NEW test fn with your task's `Test:` word (01 `distress_`, 02 `job_board_ui_`, 03 `job_tracker_`, 04 `job_pin_`, 05 `job_flag_`, 06 `job_wiring_`, 07 `job_screen_`, 08 `job_hub_`, 09 `job_save_`).
- Every new `pub` item must be used somewhere (a test counts), or the unused check fails.
- Old saves: new save data gets serde defaults; a test loads JSON with the key missing.
- Files under ~300 lines; big files (`frame_ui/camp.rs`, `camp_ui/draw.rs`, `test_flags/mod.rs`, `rotland/src/app/minimap.rs`) get one line or a new file.
- Lead-only shared lines: `*/src/lib.rs`, `rotland/src/main.rs`, the `game/src/lib.rs` facade, `game/tests/all/main.rs`, any `Cargo.toml`. Add them only to run the gate, revert, and write them in Worker notes; the lead adds them at merge. A `mod` / `pub use` line inside a `mod.rs` that is in YOUR `Files:` list is yours.
- No sounds, no light sources. Terrain and grass stay green. Do not edit `docs/` (only 09 does).
