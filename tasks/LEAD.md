# LEAD.md: rules for round leads and their helpers (since 2026-11-28)

The round lead is Claude (Sonnet) following the `round` skill (`.claude/skills/round/SKILL.md`). Helpers are Haiku subagents, each in its own git worktree.

## Subagent rules (every helper follows these)
- Read `AGENTS.md`, this section, `tasks/<R>-common.md` and your task file. Open only the files your task needs (`docs/CODEMAP.md` says where things are; find code with grep, don't trust old line numbers).
- First check `git log --oneline -1` shows the commit your brief names (or later). If not: `git merge --ff-only origin/main` on your own branch.
- Edit ONLY the files your task owns. **Shared files** (`*/src/lib.rs`, `rotland/src/main.rs`, `rotland/src/app/{state,mod}.rs`, `world/src/metro/mod.rs`, `game/tests/all/main.rs`, any `Cargo.toml`) belong to the lead: add the lines you need only to run the gate, then revert them and write them exactly in `## Worker notes`.
- Do NOT set `CARGO_TARGET_DIR`: your worktree builds into its own `target/`. Run `tools/seed_target.sh` once first (links main's built third-party crates in, a few seconds; the gate also does it). Every cargo/game command under `flock /tmp/rotland-heavy.lock`.
- While fixing, use the fast check `tools/gate.sh --task tasks/<your task>.md --quick` (clippy + your task's `Test:` tests; ends `QUICK: PASS`). Before committing, run the full `tools/gate.sh --task tasks/<your task>.md` until the last line is `GATE: PASS`.
- Game runs (only if your task says): copy `/home/aymen/Documents/rotland-rust/assets/models.pack` into your worktree first, run with `ROTLAND_REPO=$PWD`, ALWAYS `--save-dir=/tmp/<r>-saves`. Look at every picture you take.
- Blender: only `flock /tmp/rotland-blender.lock blender -b --python <build script>`; look at every preview; detailed, dirty, many small parts, never plain boxes.
- Numbers go in `data/*.json`; every number in Rust gets `// data: <file> <key>` or `// new: DECISIONS <date> (why)`. Files under ~300 lines. Pure logic in library crates with unit tests (`game` tests in `game/tests/all/<name>.rs`).
- When done: fill `## Worker notes` (what changed, shared lines, how to see it, open questions), commit only your files (`git add <files>`, never `-A` / `commit -a`). Never push, never touch `main`.
- Never `pkill -f`. Never write to real save folders. Never add sounds.

## Checks the lead runs at the end (see the round skill)
`tools/merge_wave.sh check`, `cargo build --profile play`, round pictures as one sheet (`tools/pic_sheet.py`), a rough FPS of the changed area (`tools/perf_scenes.sh --set metro`, average at least 20). The real FPS check is the owner's `tools/owner_fps.sh` (logged in `docs/OWNER_FPS.md`).
