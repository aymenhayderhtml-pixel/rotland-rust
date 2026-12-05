# R60-01: Radio Distress offers, accept, save (pure, wave 1)

Wave 1. Read first: `tasks/R60-common.md`, `game_camp/src/rescue_place.rs:36-46` (RescueSpot), `game_camp/src/rescue.rs:116-160`, `game_camp/src/bounties/manager.rs` (only `accept`, `to_save`, `from_save`, shape), `game_camp/src/bounties/config.rs` (how a config is loaded with `from_repo`/`from_json`), `game_camp/src/guild/roller.rs` (how a seeded pick is made, reuse its RNG style), `game_camp/src/lib.rs`, `data/rescue.json`.

Test: distress

Files: game_camp/src/distress/mod.rs, game_camp/src/distress/config.rs, game_camp/src/distress/state.rs, game_camp/src/distress/pick.rs, game_camp/src/distress/save.rs, data/jobs.json, game/tests/all/distress_tests.rs, tasks/R60-01-distress-jobs.md

## Goal
A pure "Radio Distress" layer: which rescue calls are on offer, which the player accepted, and how they are saved. No UI, no game loop. Every file under 200 lines.

## Do
1. `data/jobs.json` (NEW): `{ "offerCount": 3, "maxAccepted": 3, "trackerMaxRows": 4, "_why": "R60 one job board; Claude defaults, owner tunes after the play test" }`.
2. `config.rs`: `DistressConfig { offer_count, max_accepted }` (serde camelCase, `#[serde(default)]` per field, defaults 3 and 3 with `// data: jobs.json offerCount` / `maxAccepted` tags). `from_json(&str)` and `from_repo()` (same pattern as the bounty config). Also `TrackerConfig { max_rows }` for key `trackerMaxRows` (default 4, tag `// data: jobs.json trackerMaxRows`), same pattern. Test JSON without keys loads defaults.
3. `pick.rs`: `pub fn pick_offers(spots: &[(String, String, [f32; 3])], count: usize, seed: i32, day: i32) -> Vec<usize>`: sort candidate indices by spot id, then start at a position from a simple deterministic hash of `(seed, day)` and take `count` in a rotated order (no repeats; fewer if fewer spots). Pure, no RNG crate.
4. `state.rs`: `DistressCall { id, name, position: [f32; 3] }` (Clone, Debug, PartialEq, serde). `DistressState` with the methods in `tasks/R60-common.md` (section 01). Rules:
   - `refresh_offers(spots, seed, day)`: offers = `pick_offers(...)` over spots whose id is NOT in `accepted` (an accepted call is never offered again until it is rescued or abandoned). Replaces the old offers.
   - `accept(id)`: the id must be in `offers`; if `accepted.len() >= max_accepted` return `Err(DistressAcceptError::Full)`; if already accepted `Err(AlreadyAccepted)`; if not offered `Err(NotOffered)`. On success move the call to `accepted` and return it.
   - `abandon(id)`: remove from `accepted`; the call goes back to the offers only at the next refresh. Returns true when removed.
   - `prune_rescued(is_rescued)`: drop every accepted call whose id is rescued; return the removed calls (the caller shows a notice). Also drop offers that are rescued.
   - `DistressAcceptError` derives Debug, PartialEq, Eq.
5. `save.rs`: `to_save` writes `{ "offers": [...], "accepted": [...] }`; `from_save` reads it (missing keys = empty; a damaged value returns `Err(String)` and leaves the state empty). Never panics.
6. `mod.rs`: `pub use` the public names. Lead adds `pub mod distress;` in `game_camp/src/lib.rs` and the test `mod` line.

## Tests (`game/tests/all/distress_tests.rs`, NEW; each name starts with `distress_`)
- `distress_offers_are_capped_by_offer_count` (5 spots, count 3 gives 3).
- `distress_offers_skip_rescued_and_accepted` (accepted id never offered on refresh).
- `distress_pick_is_stable_for_same_seed_and_day` (same input, same output; another day changes the order when spots > count).
- `distress_accept_respects_max_accepted` (3 accepted; the 4th gives `Full`).
- `distress_accept_rejects_unoffered_and_duplicate` (`NotOffered`, `AlreadyAccepted`).
- `distress_abandon_returns_call_to_offers_at_refresh` (not offered right after abandon; offered again after refresh once it is back in the pool).
- `distress_prune_rescued_removes_accepted_and_offers`.
- `distress_save_round_trips` and `distress_old_save_without_key_loads_empty` (`from_save` on `json!({})` gives empty, Ok).
- `distress_damaged_save_is_reset_not_panic`.
- `distress_config_defaults_without_keys` (`from_json("{}")` gives 3, 3, 4 for tracker).

## Do not
- No Rust file outside `game_camp/src/distress/`, `data/jobs.json`, your test file. No UI, no rescue loop change, no save wiring (R60-06 does that).
- Do not run the game. No logging in `game_camp` (return errors).

## Worker notes
(fill in: files, the exact JSON keys, lead-only lines `pub mod distress;` and the test `mod` line, open questions)

## Gate report
(the gate writes this)
