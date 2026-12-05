# Plan v1.3: Make it all count + Signal Fire

**R62-R69 removed by the owner on 2026-12-05.** v1.3 ends at R61. The rows below stay as history only. Next: `docs/PLAN_2.0.md`.

Agreed with the owner 2026-12-03 (Week 3 review). Ideas came from two Neon design reviews, checked by Claude against an 18-feature Haiku code audit (2026-12-03). Choices are in `docs/DECISIONS.md` (2026-12-03 rows). Rounds use the `round` skill; Haiku helpers write the code. One big version (owner's choice), about 15 rounds. The owner plays between rounds as usual.

## Why
The game is wide but hollow: many systems are half switched on (camp upgrades are only text, camp walls never break, deliver bounties can't finish, boiling water can't be reached), fights feel light, the 4 towns are only shops, and there's no long goal. v1.3 first makes what exists **count**, then ties it together with one long goal that has an ending.

## What the player gets (owner's choices)
- **Hits you can feel:** hit pause, white flash, camera shake on melee, blood marks.
- **Camp nights:** most nights a small group probes the gate and the guards handle it. **Every 5th night a big siege** (a data value), warned a day ahead with red smoke, a countdown and a map warning. Walls really break and get repaired. If they're breached, traders close until the yard is cleared; the bank is never lost.
- **Camp upgrades that work:** more guards, better guard guns, more trader stock, gunsmith tiers, doctor and mechanic, all visible as new camp parts.
- **Safe companions:** a stable and kennel at camp keep the horse and dog safe and heal them during sieges. Outside camp they can still die for good.
- **One job board, three tabs:** Quick Bounties, Field Contracts (guild tasks plus new tool jobs) and Radio Distress (rescues). Ranks unlock field tools (intel maps, saddlebags, bigger squad, master keys), not camp items.
- **Harsher biomes:** snow cold lowers stamina unless you're warm, sandstorms double thirst, swamp mud slows you on foot, and each biome has one special material.
- **Towns become outposts:** a 3-step chain stabilizes each town. You get respawn, a bank chest, local jobs, lights, and trade bonuses between towns.
- **Long goal "Signal Fire" (10-20 h) with an ending:** wake the radio mast, stabilize the 4 towns, take the subway power cores and the stadium transponder, survive the Signal Surge siege (needs level 3 camp), then light the island beacon and hold out until dawn. Victory screen with your stats, then endless play.

## Rounds
| Round | What it does | Done when |
|---|---|---|
| **R55 Hit feel** | Hit pause (data, ~45 ms), white flash on hit zombies, melee camera shake, pooled ground blood marks (cap in data), dog "go home" (Shift+G). | Pictures of flash + blood; FPS in a 20-zombie fight >= 20 |
| **R56 Broken loops** | Deliver bounties progress; fill dirty water at rivers/lake (then boil); cars at gas stations and houses (existing rules); restore the loaded magazine; death-spot and parked-car map pins. | A test for each; old save loads |
| **R57 Camp upgrades for real** | Guard count and gun tier, trader slots and stock tier, gunsmith tier, doctor and mechanic perks, all applied; visible parts per level (watchtower, floodlights, wall tiers). | Tests per upgrade line; camp pictures per level |
| **R58 Camp nights** | Night rhythm (probes / siege every Nth night, 24 h warning: red smoke, HUD countdown, map), wall HP with 3 looks, repair with wood/scrap, breach rules (traders shut, bank safe), rescued survivors fill guard posts. | Scripted siege under 3 min: walls lose HP, repair works; pictures of the 3 wall looks |
| **R59 Stable, kennel, squad** | Stable + kennel models at camp (safe and healing during sieges); squad orders Follow / Hold / Stay back; recruits revive a downed player, the player revives recruits. | Tests: horse/dog not targeted inside; revive both ways |
| **R60 One job board** | One board, 3 tabs (bounties, guild tasks, rescues; separate save data underneath), one HUD tracker, map pins for active jobs. | Old save keeps all jobs; pictures of the 3 tabs |
| **R61 Storage, heavy loot, noise** | Saddlebags (on the horse model) and boat holds reuse the trunk UI; heavy salvage slows walking; minimap noise rings (guns, car, screamer); night stalker eye glow. | Tests; pictures of bags and rings |
| **R62 Field contracts (removed)** | Tier table (pay, distance, enemies in data); 6 tool jobs: subway haul (car), island crate (boat), horse dispatch before dusk, dog scent trail, rations (fish + boiled water), park stalker hunt. | Each job's steps covered by a test |
| **R63 Ranks, chains, world effects (removed)** | Guild ranks 1-5 rewards (intel maps, saddlebags/holds, squad cap 2-3, radio scanner, master keys, town militia); 3-step chains that unlock at dawn; a cleared road stays quieter for 3 days. | Tests for each unlock and effect |
| **R64 Harsh biomes (removed)** | Snow stamina cap unless warm, sandstorm thirst x2, swamp mud slows you on foot (not on horse/boat), one biome material each, used in high-tier upgrades. | Tests; numbers in data |
| **R65 Town outposts A (removed)** | Stabilize chain (clear, haul, relay) for 2 towns: respawn point, bank chest, local job board, lights/banner models. | Chain test; respawn in a town |
| **R66 Town outposts B (removed)** | The other 2 towns; fast travel between stabilized towns; clear trade bonuses between towns (no hidden price math). | Chain tests; trade bonus test |
| **R67 Signal Fire A (removed)** | Radio mast wakes the Signal board in camp; progress board; subway power cores (heavy, car trunk); stadium transponder raid. | Steps 1-3 in tests |
| **R68 Signal Fire B (removed)** | Signal Surge siege (needs walls, guards and workshop/gunsmith at level 3); island beacon, dusk-to-dawn final stand; victory screen (days, towns, kills, companions); endless mode. | Full goal in a test (scripted, short); victory screen picture |
| **R69 Difficulty + polish (removed)** | Difficulty at New Game (zombie damage, needs, siege frequency); owner play-test fixes; long-file splits; tag v1.3. | Owner says it's good |

## Known traps (from the 2026-12-03 audit, read by Haiku, not run)
1. **Only one settlement exists**: `world/src/generator_world.rs:398` (`settlements = vec![site]`). Towns (`world/src/towns/`, `data/towns.json`) aren't settlements. R65 must decide whether a stabilized town becomes a settlement or gets its own small "outpost" record (respawn via `game_camp/src/camp/watcher.rs`).
2. **Wall damage logic exists but is never called**: `damage_walls`, `repair_walls`, `walls_breached` in `game_camp/src/camp_upgrades/logic.rs`. Upgrade effects that are only text: `rotland/src/camp/upgrades.rs:104-120`.
3. **Night horde**: `game_zombie/src/director/system.rs:118-137` (CampAttack every night after 30 s, size 20, targets the camp gate via `rotland/src/play/spawn.rs:113-150`). R58 changes this into probes plus sieges; keep it data-driven (`data/director.json`).
4. **Uncalled hooks**: deliver bounties `game_camp/src/bounties/progress.rs:35`; dirty water `game_player/src/swimming.rs:232`; POI cars `game_player/src/vehicles/spawn_rules.rs:33-40`; dog go home `game_world/src/dogs/manager.rs:90`; death spot never set (`game_camp/src/map/state.rs:149`); magazine saved but not restored (`rotland/src/app/save_load.rs:73-82`).
5. **Saves**: every new system gets its own save section; an old save (a copy of the owner's) must load in every round. Bounties, guild and rescue keep their own save data under the one board.
6. **No scripted run over ~3 minutes** (owner rule). Sieges and the final stand need short test modes (fewer waves, fast clock).
7. **Detail first, 20 FPS average floor.** Blood marks, rings and lights are pooled and capped in data. Sieges are the heaviest scene: measure them.
