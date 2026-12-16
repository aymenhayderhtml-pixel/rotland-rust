# AGENTS.md — rules for every AI on Rotland (keep under ~50 lines)

Rotland: solo offline 3D open-world zombie survival game, Rust 2024 workspace, custom wgpu engine. The owner is not a
programmer: explain results in short simple English, never ask them to edit code.

## Find code cheaply
- `docs/sig/<crate>.sig` = one line per public fn/type (made by `tools/sigmap.sh`). Read it before opening `.rs` files.
- `docs/CODEMAP.md` = where things live. Open only files you change or copy from. Never browse whole crates.
- Topic details only when your job needs them: `docs/rules/stack.md` (crates, hardware), `docs/rules/builds.md`
  (build commands, test layout), `tools/README_TOOLS.md` (gate, number tags).

## Code rules
1. Small files (~300 lines), one topic each. New feature = new files/folder named after the job.
2. Numbers in `data/*.json`, or tagged `// new: DECISIONS <date> (why)` / `// data: file.json key` / `// godot: File.cs:line`.
3. Pure logic in `game_*` / `world` crates with unit tests; `rotland/` only wires it in.
4. Clean clippy. Find files with `paths::repo_path("data/...")`, never `env!("CARGO_MANIFEST_DIR")`.
5. Godot yaw: forward = `(-sin yaw, 0, -cos yaw)`; facing +X is yaw `-PI/2`.
6. Target laptop: i5-10310U, Intel UHD, 14 GB. Detail first, minimum 20 FPS average at 1080p. Keep zombies cheap.
7. Integration tests of `game` live in `game/tests/all/` (add `mod x;` to its main.rs).

## Testing cost
- Check numbers first (`pose`, `ui`, `get`, `near`, `log`); take a picture only if they show a problem or the job is about looks.
- Pictures: `shot <name> small` or `shot <name> crop x y w h`, never a full shot by default. One `tests/rot` script per fix.
- Max 3 retries of a flaky run, then write it down and stop.

## Safety
- Never touch the owner's saves (`~/.local/share/rotland-rust`, Godot saves): game runs always get `--save-dir=<scratch>`.
- Never `pkill -f`. Heavy commands under `flock /tmp/rotland-heavy.lock`. Game runs only via `tools/hidden.sh`.
- No sounds (owner removed them). The ground must stay green.
- Licenses: only MIT, Apache-2.0, BSD, zlib; ask before anything else.

## Your job
- One job only: a task file in `tasks/` or one `### <JOB-ID>` section of a wave file. Don't edit unrelated files.
- **Wave jobs:** write code WITHOUT building (no cargo, gate, baker or game). Shared files get only short wiring lines.
  Blender jobs run Blender only. Edit with small search/replace edits, not whole-file rewrites of big files.
- **Fixer job:** `tools/gate.sh --task <wave file> --wave`, fix all errors/warnings/failing tests, repeat until PASS.
  After ~8 attempts without progress: write what is left and what you tried in the notes and stop.
- **Single task file:** `tools/gate.sh --task <file> --quick` until it passes.
- Shared main checkout: never `git add` / `git commit`. Worktree: one commit on your branch, never push.
- Don't edit AGENTS.md, CLAUDE.md or `docs/` unless the job says so. Unclear? Pick the simplest working option, note it.
- Run long commands in the foreground; don't end your turn while something runs.
- Finish with this 4-line report (also in your `#### Notes` block), nothing else:
  ```
  STATUS: DONE | BLOCKED
  FILES: <paths>
  TRY: <how to see it in game, or "tests only">
  NOTES: <max 2 short bullets: what is rough, or "none">
  ```
