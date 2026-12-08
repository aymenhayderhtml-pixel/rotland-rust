# AGENTS.md — Rules for every AI working on Rotland

Read this file first. Every AI agent working on this repo follows it.

**File map:** Read `docs/STATUS.md` for where the project is. Read `docs/CODEMAP.md` once to understand the layout and modules. After that, open **only** the files your task needs. Don't browse unrelated parts of the repo.

## The project in one line
**Rotland** is a solo, offline, 3D open-world zombie survival game built with a custom wgpu engine in Rust.

## The owner
The owner is not a programmer and does not want to learn to code. All code is written by AI.
- Explain results in short, simple English with no technical jargon.
- Never ask the owner to edit code by hand. Give exact commands or simple instructions.

## Tech stack
| Component | Details |
|---|---|
| Language & Edition | **Rust 2024** cargo workspace (`Cargo.toml`, resolver = "3") |
| Crates | `engine` (wgpu, winit, egui), `physics` (rapier3d), `game` (facade re-exporting `game_core`, `game_zombie`, `game_camp`, `game_player`, `game_world`), `world` (terrain, biomes, chunks, POIs), `pack` (binary asset formats), `baker` (.glb -> pack), `save` (save format & Godot import), `audio` (kira), `humanoid` (rigging & animation state machine), `paths` (runtime repo paths), `rotland_ui` (HUD, menus, camp/hub/map UI), `rotland` (main executable wiring everything together) |
| 3D models | `.glb` files made by Blender 5.3 Python scripts in `tools/blender/`, then baked into `assets/models.pack` via `cargo run --release -p baker` |
| Game data | Data files in `data/*.json` (items, recipes, zombies, loot tables, hints, etc.) |
| Toolchain & Linker | `mold` linker, `target-cpu=native` configured in `.cargo/config.toml` |
| Version control | git |

## Target hardware (always design for this)
The owner's laptop: Intel i5-10310U, **integrated Intel UHD graphics**, 14 GB RAM.
- **Detail first. Minimum 20 FPS at 1080p, judged by the AVERAGE FPS** of the scene the round changed (owner, 2026-11-26; was 30). The 1% low is noted for information only: on this laptop it is mostly spikes from other programs (the AI tools, builds). Don't trim detail to chase high FPS; speed work happens only when the owner asks.
- Low-poly stylized look, but dense and detailed close up: many small parts, rich clutter. Keep shaders simple and post-processing light.
- Keep zombies cheap: flow fields, pooling/reuse, throttled updates when distant.

## Code rules
1. **Small files (~300 lines).** One topic per module.
2. **Data-driven.** Numbers and stats belong in `data/*.json`, not hardcoded in Rust source.
3. **Pure, testable logic.** Put core logic in `game/` and `world/` crates; `rotland/` wires them into the game loop.
4. **Unit tests for every feature.** Pure logic crates must have thorough unit/golden tests.
5. **Clean clippy.** Code must be clean with no warnings under `cargo clippy --all-targets`.
6. **Path discovery.** Always find files using `paths::repo_path("data/...")`, never `env!("CARGO_MANIFEST_DIR")` (which bakes the build-time directory into the binary).
7. **Godot coordinate conventions.** Maintain parity with Godot conventions: yaw forward = `(-sin(yaw), -cos(yaw))` (in 3D: `(-sin yaw, 0, -cos yaw)`). Facing east (+X) is yaw `-PI/2`.
8. **Every number has a source.** Port numbers from the Godot C# file when a task names one; new numbers go in `data/*.json` or carry `// new: DECISIONS <date> (why)` with a row in `docs/DECISIONS.md`.

## Safety rules
- **Save directory protection:** NEVER write to the owner's Godot saves (`~/.local/share/godot/app_userdata/Rotland/saves`) or real Rust saves (`~/.local/share/rotland-rust`) in tests or automated runs. Always pass `--save-dir=<scratch folder>`.
- **Never `pkill -f`:** Never kill processes blindly.
- **Single window & flock lock:** Only one game window at a time. Run heavy commands through `flock /tmp/rotland-heavy.lock <cmd>`.
- **Muted runs:** Scripted/automated runs (`--shot`, `--seconds`, `--frames`, `--stats`) are muted.
- **Hidden game windows:** Every scripted/automated game run goes through `tools/hidden.sh` (an invisible screen on the real graphics card), so test windows never pop up over the owner's work. Example: `flock /tmp/rotland-heavy.lock tools/hidden.sh target/debug/rotland --save-dir=/tmp/x --shot=/tmp/x/a.png`. Only the owner's own runs (`tools/owner_fps.sh`, `tools/play_test.sh`) show a window.
- **The ground must stay green:** Terrain rendering and grass palette must stay green and intact across changes.

## Worker task rules
- You get one task file from `tasks/`. Work **only** on that task. Do not edit unrelated files.
- **Workers run only `tools/gate.sh --task tasks/<your task>.md`** (it queues on the lock, uses the shared build folder, runs clippy + tests + scope/number/unused checks). Fix and re-run until the last line is `GATE: PASS`. Never run `cargo` directly or the game. Every new number in game code needs a source tag (`// godot: File.cs:line`, `// data: file.json key`, `// new: DECISIONS <date>`); see `tools/README_TOOLS.md`.
- Fill in `## Worker notes` in your task file: wiring notes for Claude and known issues. The gate writes the `## Gate report` itself; don't write your own claims of passing.
- **In a git worktree:** Commit once to your own task branch when done. Never push to remote, never touch `main`.
- **In the shared main checkout:** Never run `git commit`.
- Do not edit `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, or `docs/` files unless your task specifically instructs you to.
- If something is ambiguous or unclear, write the question under `## Worker notes` instead of guessing.

## Fast builds (keep it this way)
The owner's PC is slow; build time is the bottleneck.
- Keep `[profile.dev]` `debug = "line-tables-only"` (full debug info made test builds ~4 min).
- One test program per crate: `game` integration tests live in `game/tests/all/` (add `mod <name>;` to `game/tests/all/main.rs`); never add files directly under `game/tests/`.
- Every checkout (main and each worktree) builds into its OWN `target/`. A new worktree runs `tools/seed_target.sh` first (main's third-party crates as hard links; first build ~2 min, then ~7 s per edit). Never set `CARGO_TARGET_DIR` to another checkout's folder. Run plain `cargo test` (filter by name), never `cargo test -p <crate>`.
- Workers: `tools/gate.sh --task <file> --quick` while fixing, the full gate once before committing.
- If `du -sh target` passes ~30 GB, run `cargo clean` once.

## Useful commands
Run heavy commands under the shared lock (`flock /tmp/rotland-heavy.lock`):
Builds go through `tools/cargo.sh` (flint, a faster Rust build tool, when installed; plain cargo otherwise). Below, `cargo` means `tools/cargo.sh`.
```bash
cargo build                         # fast dev build (target/debug/rotland)
cargo build --release               # the release build the owner plays and benchmarks use
cargo run --release -p baker        # bake all models into assets/models.pack
cargo test                          # run all unit and golden tests (headless, no window)
cargo clippy --all-targets          # lint all targets (must have 0 warnings)

# Screenshot and verification run (always pass --save-dir)
flock /tmp/rotland-heavy.lock tools/hidden.sh target/debug/rotland --save-dir=/tmp/scratch_saves --shot=/tmp/x/forest.png
```
