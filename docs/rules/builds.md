# Builds and commands (detail)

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
