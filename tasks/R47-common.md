# R47 common: polish before tagging v1.1

Setup and lead loop: `tasks/LEAD.md`. Round plan: `tasks/R47-round.md`. Style: `tasks/R46b-common.md`.

## Goal
R47 is a polish round before the v1.1 tag. The owner play-tested v1.1 and is happy. No new content, no new systems. Fix three play-test problems (pillars walked through, camera inside the head against a wall) and split three oversized Rust files so later rounds are easier. Behaviour stays the same everywhere else. Owner rule: detail first, minimum 20 FPS average at 1080p on the changed scene (`AGENTS.md`).

## Rules every R47 worker follows
- Read `AGENTS.md`, `tasks/LEAD.md`, this file and your task file. Open only the files your task names (`docs/CODEMAP.md` for layout; find code with grep, not old line numbers).
- Check `git log --oneline -1` shows `0131a49` or later. If not, `git merge --ff-only origin/main` on your branch.
- Edit ONLY the files in your task's `Files:` line. Shared files (`*/src/lib.rs`, `world/src/metro/mod.rs`, `rotland/src/main.rs`, `rotland/src/app/mod.rs`, `rotland/src/app/state.rs`, `game/tests/all/main.rs`, any `Cargo.toml`, `docs/*`) belong to the lead. Add a line there only to run the gate, revert it, and write it exactly in `## Worker notes`.
- Gate: `tools/gate.sh --task tasks/<your task>.md --quick` while fixing (ends `QUICK: PASS`). Full `tools/gate.sh --task tasks/<your task>.md` before committing (last line `GATE: PASS`). Never run `cargo` or the game outside the gate, except the picture runs your task names. Every cargo or game command runs under `flock /tmp/rotland-heavy.lock`.
- Do NOT set `CARGO_TARGET_DIR`. Run `tools/seed_target.sh` once in a new worktree first.
- No new numbers without a source. Data numbers go in `data/*.json` with a `_why` line. Rust numbers get `// data: <file> <key>` or `// new: DECISIONS 2026-11-29 (why)`. Put the DECISIONS row text in your Worker notes; the lead adds it.
- Files under about 300 lines. Pure logic in library crates, with unit tests.
- No sounds. The owner removed all sounds on 2026-11-22. Never add one.
- Game runs (pictures or stats): copy `/home/aymen/Documents/rotland-rust/assets/models.pack` into your worktree's `assets/` first, run with `ROTLAND_REPO=$PWD`, and ALWAYS pass `--save-dir=/tmp/r47-saves`. Never write to the owner's real save folders.
- Pictures: build the play binary with `flock /tmp/rotland-heavy.lock cargo build --profile play`, then
  `flock /tmp/rotland-heavy.lock target/play/rotland --save-dir=/tmp/r47-saves --metro=<spot> --shot=<dir>/<name>.png`.
  Pack the shots with `python3 tools/pic_sheet.py <dir>/sheet.jpg <dir>`. LOOK at every picture and the sheet before you report.
- Never `pkill -f`. Never `git add -A` or `commit -a`: `git add <your files>` only.
- When done: commit once on your own task branch (never push, never touch `main`). Fill `## Worker notes` (what changed, shared lines, how to see it, open questions, DECISIONS row text if any). Do not write your own claim of PASS; the gate writes `## Gate report`.
- Ambiguous? Write the question under `## Worker notes` and choose the simplest option that matches the existing code.

## Checks the lead runs at the end
`tools/merge_wave.sh check`, one `cargo build --profile play`, the round pictures as one sheet (`tools/pic_sheet.py`), FPS of the changed scene: `tools/perf_scenes.sh --set metro --seconds 20 --bin target/play/rotland --out /tmp/r47/perf_after.txt`. Pass = average FPS at least 20. The 1% low is information only. The owner's real check is `tools/owner_fps.sh`.

## Save and safety rules
- Scratch saves only: `--save-dir=/tmp/r47-saves`.
- One game window at a time (flock). Never `pkill -f`.
- Clippy clean: `cargo clippy --all-targets` must show 0 warnings (the gate checks this).
- The ground stays green: no terrain or grass palette changes in R47.

## Shared names (every task uses these exactly)
- `--metro=subway_platform` (platform view), `--metro=subway` (street kiosk), `--metro=tunnel` (existing spots, do not rename).
- New spot for R47-03: `--metro=wallback` (a hall pose with the player's back to the far hall wall). Only 03 adds it.
- No other shared names. Pillar data key: `subway.json` `pillar` (R47-02 only).

## Worker notes
