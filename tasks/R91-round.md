# R91: Smart companions + context lines (S7 + S8)

Implement S7 (utility scoring + `bonsai-bt` 0.14 for cover, heal, reload, retreat, protect) and S8 (Elan Ruskin dynamic dialog context text lines + speech bubbles).

Files: Cargo.toml, Cargo.lock, LICENSES.txt, data/companion_ai.json, data/companion_lines.json, docs/CODEMAP.md, docs/DECISIONS.md, docs/STATUS.md, game_camp/Cargo.toml, game_camp/src/guild/companion/ai_config.rs, game_camp/src/guild/companion/bt.rs, game_camp/src/guild/companion/cover.rs, game_camp/src/guild/companion/lines.rs, game_camp/src/guild/companion/mod.rs, game_camp/src/guild/companion/smart_step.rs, game_camp/src/guild/companion/squad.rs, game_camp/src/guild/companion/tick.rs, game_camp/src/guild/companion/types.rs, game_camp/src/guild/companion/utility.rs, game/tests/all/main.rs, game/tests/all/smart_companions_tests.rs, rotland/src/app/frame_sim.rs, rotland/src/app/frame_team.rs, rotland/src/app/frame_ui.rs, rotland/src/app/frame_ui/hud.rs, tasks/R91-round.md

Test: smart_companions_tests

## Worker notes
- Added `bonsai-bt 0.14.0` (`features = ["f32"]`, MIT, zero Bevy dependencies) to `Cargo.toml`, `game_camp/Cargo.toml`, and `LICENSES.txt`.
- Added `data/companion_ai.json` and `data/companion_lines.json`.
- Implemented S7 (`ai_config.rs`, `utility.rs`, `cover.rs`, `bt.rs`, `smart_step.rs`) and S8 (`lines.rs`) in `game_camp/src/guild/companion/`.
- Wired `CompanionContext` (player HP, night, storm/rain, nearby Brute) and companion speech bubbles into `rotland/src/app/frame_sim.rs`, `frame_team.rs`, `frame_ui.rs`, and `frame_ui/hud.rs`.
- Added 8 tests in `game/tests/all/smart_companions_tests.rs`.

## Gate report
- date: 2026-12-06
- base: main
- files changed (27): Cargo.lock, Cargo.toml, .commandcode/taste/taste.md, .commandcode/taste/taste/taste.md, data/companion_ai.json, data/companion_lines.json, docs/CODEMAP.md, game_camp/Cargo.toml, game_camp/src/guild/companion/ai_config.rs, game_camp/src/guild/companion/bt.rs, game_camp/src/guild/companion/cover.rs, game_camp/src/guild/companion/lines.rs, game_camp/src/guild/companion/mod.rs, game_camp/src/guild/companion/smart_step.rs, game_camp/src/guild/companion/squad.rs, game_camp/src/guild/companion/tick.rs, game_camp/src/guild/companion/types.rs, game_camp/src/guild/companion/utility.rs, game/tests/all/main.rs, game/tests/all/smart_companions_tests.rs, LICENSES.txt, model, rotland/src/app/frame_sim.rs, rotland/src/app/frame_team.rs, rotland/src/app/frame_ui/hud.rs, rotland/src/app/frame_ui.rs, tasks/R91-round.md
- tests passed: 3221
- clippy: PASS
- test: PASS
- checks: FAIL
- gate: FAIL (checks)
