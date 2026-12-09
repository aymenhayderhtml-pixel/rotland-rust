# Tech stack and hardware (detail)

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

