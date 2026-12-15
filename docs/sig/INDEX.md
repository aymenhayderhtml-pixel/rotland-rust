# Engine map index

One line per public item, made by `tools/sigmap.sh`; details in `docs/sig/<crate>.sig`.

- audio: Rotland's sound (port of scripts/Audio): one-shot sounds at a point or in the ears, the day and night (3 files, 20 items)
- baker: Model asset baker library for Rotland. (8 files, 22 items)
- crash_report: Crash folder: writes one folder of evidence after a panic (pure logic, no game types). (5 files, 15 items)
- engine: Rotland's own engine: window, input, GPU (wgpu on Vulkan), frame image, screenshots and stats. (45 files, 301 items)
- game: Facade crate re-exporting `game_core`, `game_zombie`, `game_camp`, `game_player`, `game_world`, (6 files, 69 items)
- game_camp: Camp, settlement, economy, crafting, farming, guild, and map systems. (234 files, 1780 items)
- game_core: (94 files, 795 items)
- game_player: (161 files, 1215 items)
- game_world: World entities and combat simulations: animals, dogs, guns firing, melee, melee guard, and projectiles. (107 files, 743 items)
- game_zombie: Zombie AI, hordes, flowfields, spawners, director, POI zombies, and zombie voices. (104 files, 731 items)
- humanoid: Humanoid animation logic and weapon attachment for Rotland. (56 files, 452 items)
- pack: Rotland 3D model pack binary format. (6 files, 20 items)
- paths: Finds the project folder (the one with `Cargo.lock` and `data/`) while the program runs. (1 files, 6 items)
- physics: Rapier3D-based collision and character mover for Rotland. (11 files, 42 items)
- rotland: Rotland (Rust). R0: the real world with real trees and 25 zombies, for the go/no-go speed test. (631 files, 2451 items)
- rotland_ui: (162 files, 819 items)
- save: (18 files, 93 items)
- world: (240 files, 1364 items)
