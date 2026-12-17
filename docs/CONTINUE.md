# Coming back to Rotland (paused 2026-12-17)

The owner paused the project and deleted the local folder to free disk space. Everything needed is in this repo.

## Get it running again
Needs: rustup, a C++ compiler, the `mold` linker (Linux), and about 30 GB of free disk. The right Rust version installs itself (`rust-toolchain.toml`).

```
cd ~/Documents
git clone https://github.com/aymenhayderhtml-pixel/rotland-rust.git
cd rotland-rust
cargo run --release -p baker
cargo build --profile play
./target/play/rotland
```

Clone into the same place (`~/Documents/rotland-rust`): Claude's notes about the project belong to that path.
Saves and settings stay in `~/.local/share/rotland-rust` and are picked up again.

## Where we stopped
- v3.2 speed run (goal: 60 FPS average). Phase 1 (graphics) is done: numbers and how to measure in `PERF_3.2.md` section 7.
- **Next: Phase 2** in `PLAN_3.2.md`. Start with why physics takes 6-15 ms per frame. Nothing of Phase 2 is written yet.
- The owner has not play-tested Phase 1 yet (far trees and buildings changing shape, camp at night).
- v4 ideas: `PLAN_4.0.md`.

## Optional
flint (faster builds, see `DECISIONS.md` 2026-12-08) was deleted too. `tools/cargo.sh` uses plain cargo without it.
