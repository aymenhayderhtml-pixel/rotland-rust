# Plan v2.0: the big update

Agreed with the owner 2026-12-05 (Week 4 review): everything in `docs/LOCKED_AFTER_R61.md` goes in. That file holds the details, links, licences and facts found in the code; this file is only the round split. Rounds use the `round` skill; Haiku helpers write the code. About 27 rounds. The owner plays between rounds as usual. **OK'd by the owner 2026-12-05.** Start with R70.

## Rules for every round in v2.0
- Owner issues (`docs/ISSUES.md`) go first in each round.
- From R71 on: pictures come from scene files. Any old test flag a round touches is moved into a scene file and its old code deleted.
- Every round that changes `engine` runs the speed benchmark (from R71): average FPS >= 20 at 1080p in the changed scene.
- From R71 on: golden picture checks must pass (ground stays green); a planned look change updates the golden pictures in the same round, with a before/after sheet.
- Every copied piece of outside code or art gets a line in `LICENSES.txt` (started in R73). Only MIT, Apache 2.0, BSD, zlib, Unlicense, CC0.
- Never: switch to Bevy, Bevy ECS/animation/render graph, `naga_oil`, MSAA, SSAO, clustered lighting, point-light shadows. No sounds.
- Old save (a copy) must load every round.

## Owner choices (answered 2026-12-05)
| Choice | Answer |
|---|---|
| Plan and phase order | OK as written |
| Colour look (R74) | Owner: "choose what you recommend". Rule for the R74 lead: pick **AgX** (maths-only version, licence checked) unless the ground stops looking green or the licence is not OK; then **ACES fitted**; keep today's filmic only if both fail. Show the owner the before/after sheet. |
| Horde size (R79-R83) | **About 100 zombies** (a scary mob, not an endless sea). Lead defaults (owner can change): the big horde comes in the camp siege every 5th night (`data/` value) and as rare wandering mega-herds outside; it can be beaten with walls, guards and guns, but hiding or running is also fine. |
| Gore level (R87) | Owner: "you choose". **Medium**: dark wound marks where hits land; only strong hits (shotgun, heavy melee, explosions) knock off an arm or the head, with a short blood puff; no insides, no flying gibs; loose limbs vanish with the body. A setting "Gore: Normal / Low" (Low = marks only). Fits "action over horror". |

## Phase 1: safety net and dev tools (R70-R72)
| Round | What it does | Done when |
|---|---|---|
| **R70 Safety net** | Save backups (keep last 3); crash catcher (CPU only, never reads the screen; saves message, backtrace, git hash, last 100 log lines, latest autosave); WGSL shader check test (`naga` matching wgpu 30); data + model link check test (unknown ids, missing models, bad prices, duplicate keys, recipes you can't make); automatic code map (max ~300 lines). | A test for each; a forced crash writes a crash folder; a broken save (scratch folder) falls back to a backup |
| **R71 Scene files + picture checks** | Scene files in `data/scenes/` (place, time, weather, fixed seed, zombies/items, camera poses, tick count, pictures) run with one command; golden pictures of 5 spots (camp, forest, city, night, zombie fight) with a difference check and a green-ground check; speed benchmark on scene files writes avg FPS, p99 ms and draw calls to JSON; move the perf scenes and these spots' old flags. | Same scene twice gives the same picture; a broken colour makes the check fail; benchmark JSON for 4 stress scenes |
| **R72 Old flags out + bug snapshot + model sheets** | Move the remaining test flags into scene files in 4 batches and delete the old flag code; bug snapshot key (picture, game state, save copy, last 5-10 s of events, FPS, position in one folder; `report-issue` skill reads it); model picture sheets (4 angles, triangle count, height in metres, dot at the origin). | `rotland/src/app/test_flags/` mostly gone; one snapshot folder made; sheets for every model group |

## Phase 2: graphics (R73-R77)
| Round | What it does | Done when |
|---|---|---|
| **R73 Speed meter + HDR base** | `wgpu-profiler` + `tracy` (dev builds only); HDR frame target; tonemap and night vision moved out of 4 shaders into one post pass with today's filmic curve; `LICENSES.txt`; free-fly camera in F1 with "copy camera to scene file"; hot reload of `data/*.json` and shaders (one key). | Golden pictures match before and after (no look change yet); GPU time per pass visible; avg FPS >= 20 |
| **R74 Colour look + glow + smooth edges** | ACES and AgX next to filmic; glow (bloom, strength in data, off on Low); FXAA (licence checked first) with on/off in graphics settings. | Side-by-side sheet shown to the owner, owner picks the look; avg FPS >= 20 |
| **R75 Sharp upscale, stars, wind** | FSR 1 (EASU + RCAS) for Low/Medium; stars at night; wind sway for grass, bushes, leaves. | Low preset picture sharper (before/after); night sky picture; FPS |
| **R76 Small lights** | Nearest 16-32 point/spot lights; new lights: campfires, torches, street lamps, burning cars, muzzle flash; F1 view of light radii. | Night camp scene with 16 lights, avg FPS >= 20 |
| **R77 Many copies + free props** | Instancing for grass, bushes, debris; denser clutter with the time saved; first CC0 prop pack (Kenney/KayKit) through the baker, checked on model sheets. | Fewer draw calls in the benchmark; denser forest/city pictures; FPS |

## Phase 3: smart horde (R78-R84)
| Round | What it does | Done when |
|---|---|---|
| **R78 Horde basics** | S2 zombies out of step; S1 better director (kills, noise, nearby zombies, time); crowd spread (`dodgy_2d`); F1 debug views (colliders, flow lines, LOD colours); then S5 smooth steering. | Tests; picture of zombies spread out, not stacked |
| **R79 Smell + heat maps + 200-zombie test** | S3 influence maps (scent trail, noise heat, kill zones, weak camp wall); 100/200-zombie scenes that split CPU cost (AI, animation) from drawing cost. | Benchmark table in `docs/PERFORMANCE.md` decides the far-zombie design; if 100 real zombies already run at avg FPS >= 20, R81 and R82 shrink to one round |
| **R80 Wandering mega-herds** | S4: far herds are cheap group data walking map routes (`pathfinding` crate), real zombies only near; noise lures them. | Tests: herd moves while far, saves and loads |
| **R81 Far zombies A (VAT)** | Blender script that bakes zombie clips into a texture; first GPU texture path in the engine; decode maths from `bevy_open_vat`. | Picture: a VAT zombie next to a real one, same pose |
| **R82 Far zombies B** | Switch real <-> VAT zombies by distance with a fade; about 100 zombies in a siege, far ones cheap. | 100-zombie siege scene avg FPS >= 20 |
| **R83 Horde tactics + learning** | S15 runners flank, brutes hit the weakest wall, crawlers stay low, zombies pile up to climb walls; S16 next siege comes from the side defended least. | Tests; short siege scene pictures |
| **R84 Breaking and blocking** | S18 zombies push through doors, windows and barricades together; player boards up windows. | Tests; pictures |

## Phase 4: fight feel (R85-R89)
| Round | What it does | Done when |
|---|---|---|
| **R85 Springs, marks, sparks** | S9 springs for hits, recoil and animation blends; bullet holes and more marks; fire, sparks, smoke, dust on the GPU particle system. | Pictures; FPS in a zombie fight |
| **R86 Ragdolls** | S10 active ragdolls for nearby zombies (limited count, in data); bodies stay longer. | Cap test; picture; 20-zombie fight avg FPS >= 20 |
| **R87 Visible wounds** | Hit marks; strong hits knock off limbs, at medium gore, with a Gore: Normal / Low setting. | Pictures |
| **R88 Weather over days** | S11 storm fronts (wind carries smell and sound); S6 wet world: wetness, puddles, footprints in snow and mud. | Tests; rain pictures |
| **R89 Fire spread** | S12 grass fires, molotovs, wind pushes fire, rain puts it out. | Tests; picture; FPS with a big fire |

## Phase 5: smart people and world (R90-R96)
| Round | What it does | Done when |
|---|---|---|
| **R90 Path finding** | `rerecast` + `landmass` (check no Bevy is pulled in) for dog, companions, survivors through towns, doors, bridges; flow fields stay for hordes; F1 path lines. | Test: dog walks through a town door |
| **R91 Smart companions + lines** | S7 cover, heal, reload, retreat, protect (scoring + `bonsai-bt`); S8 context text lines ("Low on ammo!"). | Tests |
| **R92 Furnished houses A** | CC0 furniture through the baker (model sheets); inside layouts for 2-3 house types; enter and loot. | Pictures inside; loot test |
| **R93 Furnished houses B + animals** | More house types placed in towns; S17 birds and deer flee from zombies, wolf packs. | Pictures; tests |
| **R94 Changing prices + day simulator** | S13 supply and demand per town; 30-day headless seeded simulator test (money leaks, starvation, rare crashes). | Simulator test passes |
| **R95 Living world** | S14 caravans between towns, towns overrun over time, world remembers. | Simulator covers it; tests |
| **R96 Polish + tag v2.0** | Owner play-test fixes, long-file splits, owner FPS check, tag v2.0. | Owner says it's good |

Later (not in v2.0): record and replay.

## Model per round
Sonnet, medium thinking, leads each round. Opus, high thinking, recommended for R73 (HDR base) and R81 (VAT), which change the renderer core.
