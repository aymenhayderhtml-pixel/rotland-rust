# R60 round: one job board

Rules: `tasks/LEAD.md`, `tasks/R60-common.md`. Plan: `docs/PLAN_1.3.md` (R60 row, Known traps). Audit: `docs/AUDIT_R59_R63.md` (R60 section; facts checked in `tasks/R60-common.md`). Decisions: the R60 row in `docs/DECISIONS.md`.

## Waves (no two tasks in one wave share a file; at most 5 helpers at once)
| Wave | Task | What | Files (short) |
|---|---|---|---|
| 1 | R60-01 | Radio Distress layer (pure): offers, accept, prune, save; `data/jobs.json` | `game_camp/src/distress/*` (new), `data/jobs.json` (new), `game/tests/all/distress_tests.rs` |
| 1 | R60-02 | Job board screen, 3 tabs, camp side; Guild screen loses its task column | `rotland_ui/src/camp_ui/jobs/*` (new), `camp_ui/{screen,draw,state,action,view,mod}.rs`, `guild/mod.rs`; stubs in `frame_ui/camp.rs`, `camp/actions.rs` |
| 1 | R60-03 | One tracker: `JobRow` from bounties, guild, distress; cap in data | `game_camp/src/jobs/*` (new), `rotland/src/guild_task_view.rs`, `rotland/src/app/frame_guild.rs` |
| 1 | R60-04 | Map pins: `MapMarkerKind::Job` for explore, clear (nearest known), distress | `game_camp/src/map/{job_pins.rs (new), markers, mod}.rs`, `rotland_ui/src/map_ui/draw.rs`, `rotland/src/app/minimap_draw.rs` |
| 1 | R60-05 | Test flags: `--job-tab=`, `--job-demo` (parse only) | `rotland/src/app/test_flags/{job_flags, job_flags_tests (new), mod}.rs` |
| 2 | R60-06 | Wiring core: save key, dawn refresh, accept action, NPC routes, startup flags, demo apply | `rotland/src/camp.rs`, `camp/{persist,actions}.rs`, `distress_play{,_tests}.rs` (new), `app/frame_camp.rs`, `app/frame_world/npc_prompts.rs`, `app/startup.rs`, `app/frame_ui/job_view.rs` (new), `test_flags/{job_apply (new), mod}.rs` |
| 3 | R60-07 | Camp screen gets real data; one tracker in the HUD; job pins reach the minimap and map | `app/frame_ui/camp.rs`, `app/frame_guild.rs`, `app/frame_ui/job_view.rs`, `app/minimap.rs`, `game_camp/src/map/minimap.rs`, `map_ui/{draw,view}.rs` |
| 3 | R60-08 | Hub tab "Jobs (J)": same 3 tabs; Radio accept | `hub_ui/{screen,draw_bounties,view,action,tests}.rs`, `app/frame_ui/hub.rs` |
| 4 | R60-09 | Docs, old-save test and COPY, 6 pictures + sheet, camp FPS, final checks | `rotland/src/job_save_tests.rs` (new), `tools/README_TOOLS.md`, `docs/CODEMAP.md` |

Why 3 wiring steps, not one: the 10-file rule. The wiring touches 20+ files. Wave 2 creates the shared pieces (`Camp.distress`, `job_view.rs`); waves 3 use them.

## Overlap proof (wave 1)
- 01 owns `game_camp/src/distress/`, `data/jobs.json`, `game/tests/all/distress_tests.rs`. Nothing else.
- 02 owns `rotland_ui/src/camp_ui/**` and the two stub lines in `rotland/src/app/frame_ui/camp.rs` and `rotland/src/camp/actions.rs`. No other wave 1 task touches those.
- 03 owns `game_camp/src/jobs/`, `rotland/src/guild_task_view.rs`, `rotland/src/app/frame_guild.rs`.
- 04 owns `game_camp/src/map/{job_pins,markers,mod}.rs`, `rotland_ui/src/map_ui/draw.rs`, `rotland/src/app/minimap_draw.rs`.
- 05 owns `rotland/src/app/test_flags/{job_flags,job_flags_tests,mod}.rs`.
- Compile independence: 02 uses its own `DistressTabInfo` (no game type); 03 and 04 use only existing game types; 01 and 05 are self-contained. Stubs (02) and the placeholder `&[]` (03) keep each wave-1 branch compiling alone.

## Lead-only shared lines (lead adds at merge; text is in each Worker notes)
- `game_camp/src/lib.rs`: `pub mod distress;` (01), `pub mod jobs;` (03).
- `game/src/lib.rs` facade: `pub use game_camp::distress::*;` and `pub use game_camp::jobs::*;` if the facade needs them.
- `game/tests/all/main.rs`: `mod distress_tests;` (01), `mod job_tracker_tests;` (03), `mod job_pin_tests;` (04).
- `rotland/src/main.rs`: `mod distress_play;`, `mod distress_play_tests;` (06), `mod job_save_tests;` (09).
- `rotland/src/app/frame_ui/mod.rs`: `mod job_view;` (06).
- `rotland_ui/src/camp_ui/mod.rs` (only if 07 deletes `draw_bounty_tracker` and its `pub use`).

## Merge order
1. Wave 1 (01-05) as each finishes; lead lines; `tools/merge_wave.sh check`.
2. Wave 2 (06) + its lead lines; `tools/merge_wave.sh check`.
3. Wave 3 (07, 08) + lead lines; `tools/merge_wave.sh check`.
4. Wave 4 (09): checks, pictures, FPS; then STATUS and DECISIONS by the lead; `tools/merge_wave.sh clean`.

## Lead checks at the end (R60-09 runs them)
- Clippy 0 warnings; `cargo test` 0 failed; `cargo build --profile play`.
- Pictures: camp board Quick / Field / Radio, hub Jobs Radio, tracker, map pins. One sheet. Look at each.
- Camp FPS average at least 20 (`tools/perf_scenes.sh --set camp --seconds 30`).
- Old save COPY loads (real folder untouched); pure test `job_save_` passes.
- Log helper mistakes in `docs/JESTER.md`.

## Owner choices (feel, for the play test; Claude defaults, owner tunes in `data/jobs.json`)
1. Radio calls: 3 offered at each dawn, at most 3 accepted (`offerCount`, `maxAccepted`).
2. Tracker shows up to 4 rows (`trackerMaxRows`). The old bounty tracker is no longer drawn while a camp screen is open; the one tracker follows the guild tracker rule (hidden under camp screens, hub and menus).
3. Hub "Jobs (J)": Quick and Field stay read-only as today; Radio accept and abandon are allowed (lead decision, not in the owner's list; owner may veto).
4. Guild Clear pin = nearest KNOWN building of that type; if none is known, no pin and a note on the map ("No known house on the map yet"). Guessing a spot was rejected.
5. Guild NPC opens the board on Field Contracts; the bounty NPC on Quick Bounties; Guild screen keeps recruits and shop, with a button to the board.

## Known risks
- Pictures cannot start before wave 2: the flags exist in wave 1 but do their work only after 06, 07 and 08 merge. Pictures are a wave 4 job.
- `CampScreen::Bounties` keeps its name on purpose (renaming breaks `npc_prompts.rs`, `startup.rs`, tests). Its title and tab label change only.
- `collect_minimap_markers` has 7 params: 07 groups the three scale numbers into one struct (clippy limit 7).
- `rotland/src/app/test_flags/mod.rs` is 352 lines: new flag code stays in `job_flags.rs`.
- Explore pins need the guild panel's place list (`guild_panel.places`); if it is empty the notice says so.
- Clear pins need the building to be in `map_state.found` (seen). A task for a building you have not seen gives a notice, not a pin: intended.
- Save: new key `extra["distress"]`; `rescued_ids` stays in `"guild"` (`rescue_play.rs:61-69`). Old saves load with no calls offered until the next dawn.
- Dawn refresh uses the guild reset (`camp.rs` tick, `morning`). A new game with no rescue spots shows an empty Radio tab.

## Done when
- Old save keeps bounties, guild tasks and rescued ids (pure test `job_save_` and the COPY run).
- Board has 3 tabs in camp and hub; bounty NPC, guild NPC and `--camp-screen=bounties` open it on the right tab; no existing action lost (accept, abandon, turn in, claim, hand in, hire, shop).
- One tracker shows bounties, guild tasks and accepted calls, max 4.
- Map pins for accepted Explore, Clear (or a note) and Radio calls; no pin for Kill and Fetch.
- Camp FPS average at least 20; clippy clean; all tests pass.
