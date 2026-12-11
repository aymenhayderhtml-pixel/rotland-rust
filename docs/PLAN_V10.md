# PLAN v10: "double everything" marathon (owner, 2026-12-09)

Owner: we treat the game as "v5"; grow it to "v10" by doubling content and systems. Research (browser AI) is in
`docs/research/V10_RESEARCH.md` (feature IDs W/S/C/Z/B/N/V/P come from there; read the row for your ID).
**Marathon rule:** make each feature WORK in the game first (a playable minimum version), even rough. Bugs, polish and
speed are fixed in later passes. Do not gold-plate. No sounds (owner removed all sounds). The 20 FPS floor still holds.

## How a wave runs (few builds)
1. Claude starts ~8 helpers at once in the shared main checkout (no worktrees). Code/models: OpenCode SubQ Savant.
   UI-heavy jobs: Gemini Hydrogen. Each helper owns ONE job below.
2. Helpers **write code without building** (no cargo, no gate, no game runs) — other helpers' half-done code would break
   their build anyway. Put new code in NEW files/folders named after the job; edits to shared files are only short wiring
   lines (mod lines, one call in the frame loop, one field in state, save/load key). Write unit tests for pure logic.
   Blender jobs run Blender only (never the baker).
3. When all helpers report, ONE "wave fixer" helper runs `tools/gate.sh --task tasks/V10-W<n>-FIX.md --quick` in a loop
   and fixes every compile error / clippy warning / failing test anywhere until it passes.
4. Claude: one bake, `tools/merge_wave.sh check`, a quick look, DECISIONS row, STATUS row, commit + push. Owner plays.

Every job's helper fills a short note at the bottom of `tasks/V10-W<n>.md` under its job ID: files touched, keys/flags
to try it, what is rough. Numbers go in `data/*.json` (new files fine) or carry `// new: DECISIONS 2026-12-09 (v10)`.

## Waves (MVP scope = the minimum that must work in game)

### Wave 1: foundations + first content
| Job | Who | MVP scope |
|---|---|---|
| W3 inside-world framework | SubQ | Generalize the mine "inside mode" (rotland/src/mine, world/src/mine) into a reusable `inside_world` description in JSON (portal position, layout, lamps), so a 2nd interior can be added by data. Mine keeps working. |
| S1 medical | SubQ | Conditions bleeding, fracture, infection, food poisoning on the player (pure logic in game_player/src/medical/), caused by zombie hits/falls/raw food, cured by new items (bandage exists; add splint, antibiotics, disinfectant, charcoal). HUD icons. |
| C1 stealth | SubQ | Crouch already exists: add a visibility value (darkness, crouch, moving, flashlight) that scales zombie notice range; HUD eye icon; noise ring on the ground when shooting. |
| N1 factions | SubQ | 4 factions in data/factions.json, reputation per faction saved, traders get a faction, prices/refusal depend on rep, kills/jobs change rep. Rep list on the hub screen. |
| B1 build tiers | SubQ | Building pieces get tiers (scrap wood, plank, stone, concrete, steel) with HP; upgrade in place with materials; zombies damage the weakest. |
| P4 map pins | Hydrogen | Custom colored pins on the big map, "looted" check marks on buildings, layer toggles, pins on the compass bar. |
| D1 melee x5 | SubQ | Models + data: machete, sledgehammer, trench shovel, combat knife, pipe wrench (Blender HQ kit, icons, weapons.json, items.json, stances, wear, loot tables). |
| D2 items x22 | SubQ | Data + simple icons: 8 medical items, 14 preserved foods/meals (jerky, smoked fish, canned stew, jam, tea, soup, hardtack...) with recipes. |

### Wave 2: pillar upgrades
| W1 seasons | SubQ | 4 seasons of 7 days, temperature offset per season, snow tint on terrain/foliage in winter (shader uniform), crops don't grow in winter. |
| S4 comfort/rested | SubQ | Comfort score from camp furniture/fire/roof near the player; Rested buff (stamina regen, XP). |
| C2 melee depth | SubQ | Heavy charged swing, shove, block, leg hits make crawlers, headshot crit. |
| Z1 special zombies x6 | SubQ | Spitter, bloater, howler, crawler, armored, stalker: data + behaviour flags + models (reuse rig, new outfits). |
| B2 power grid | SubQ | Generator, solar panel, battery, floodlight, wire range; powered things on/off. Models + logic. |
| V1 motorbike riding | SubQ | Ride the existing motorbike like the car (lean, fuel, get on/off). |
| P1 10 skills + perks | Hydrogen | Medicine, engineering, stealth, mechanics, leadership; perk choice every 5 levels; skill tree screen; skill books loot. |
| D3 ranged x5 | SubQ | Revolver, sawed-off, lever carbine, bolt sniper, flare gun (models, data, icons). |

### Wave 3: world and danger
| W2 biomes x4 | SubQ | Swamp, taiga (snow), badlands, coastal cliffs: biome rules, colours, scatter props, loot. |
| S2 clothing layers | SubQ | Clothing slots with warmth/waterproof/armor; wetness from rain/swimming; dry by fire. |
| C6 vault/mantle | SubQ | Vault low obstacles, mantle 2 m ledges, ladders exist. |
| Z2 blood moon siege | SubQ | Every 7 days a siege night on the camp: waves, cap 40 awake, warning at dusk. |
| B5 smelting chain | SubQ | Furnace (ore -> ingots), chemistry bench, reloading bench: models + recipes using the mine ores. |
| N2 raiders | SubQ | Armed human enemies at road checkpoints: shoot, take cover (simple), fight zombies. |
| P6 journal/codex | Hydrogen | Auto journal: zombies seen, ores, recipes, notes, factions. |
| D4 animals x4 | SubQ | Wolf pack, bear, cougar, moose (models + behaviour from existing animals). |

### Wave 4: dungeons and depth
| W4a hospital | SubQ | 2nd inside world with W3 framework: 2-floor hospital, props, loot, zombies. |
| W4b military bunker | SubQ | 3rd inside world: bunker/silo. |
| S3 food buffs + spoilage | SubQ | 3 meal buff slots; raw food spoils unless salted/smoked/jarred. |
| C3 ammo types | SubQ | Hollow point, AP, slug, fire arrows; casings; reloading bench recipes. |
| Z3 plague hearts | SubQ | Nests in cities raise town threat; destroy for loot; defensive waves. |
| B4 claim safehouse | SubQ | Claim flag in any cleared building: board windows, it becomes a save/rest point. |
| N4 companion orders | Hydrogen | Radial menu: follow, hold, attack, loot, retreat; dog specialties. |
| V3 vehicle parts | SubQ | Engine/battery/tires/tank/chassis health; salvage parts from wrecks. |

### Wave 5: living sandbox
| W7 radio towers | SubQ | Climbable towers that reveal map area. |
| S6 water/hygiene | SubQ | Dirty water sickness unless boiled/filtered; gas mask + filters in badlands. |
| C5 weapon mods | SubQ | Red dot, 4x scope, bayonet, ext mag, weapon light; melee mods. |
| Z5 predators vs zombies | SubQ | Animals and zombies fight; crows circle corpses. |
| B3 traps | SubQ | Spikes, barbed wire, blade trap, tripwire flare, turret (needs power). |
| B6 camp jobs | SubQ | Camp members follow a job list (guard, farm, smelt, repair, haul). |
| V4 trailers/cart | SubQ | Hand cart on foot and a car trailer for ore/wood. |
| W4c sewers | SubQ | 4th inside world: flooded sewers under New Halden. |

### Wave 6: tactics and replay
| W5 world events | SubQ | Curveball mutators (acid rain, fuel drought, mega herd, trader boom, aggressive night). |
| S5 weight + pouches | Hydrogen | Weight limits, rigs/packs, quick slots UI. |
| C4 gadgets | SubQ | Molotov, smoke, flare, decoy, bear trap, C4. |
| Z6 night chase | SubQ | Night 2x XP + chase meter levels. |
| B7 furniture + storage link | SubQ | 25 furniture pieces; craft from nearby chests. |
| V2 vehicle armor | SubQ | Vehicle bay: bullbar, cages, roof rack, extra tank. |
| P2 professions + sandbox | Hydrogen | New-game screen: profession, traits, sandbox sliders. |
| W4d mall | SubQ | 5th inside world: mall ruins. |

### Wave 7: story and apex
| W6 world aging | SubQ | Lights die, food spoils, vines on ruins over days. |
| C7 armor + shields | SubQ | 4 armor tiers, wooden/riot shield. |
| Z4 bosses | SubQ | 4 bosses (stadium, mine L3, hospital, bunker). |
| Z7 livestock + trapping | SubQ | Chickens, goats, rabbits pens; snares. |
| N3 NPC traits/morale | SubQ | Professions, traits, morale, permadeath for camp members. |
| N5 main quest | SubQ | 5-act note/radio questline across the inside worlds. |
| V5 handcar + armored train | SubQ | Rail handcar; train upgrades. |
| D5 POIs x6 | SubQ | Highway pileup, sawmill, dam, airstrip, prison, radio ridge. |

### Wave 8: endgame and polish
| S7 sleep/fatigue | SubQ | Fatigue bar, sleep, watch shifts. |
| N6 town reclaim | SubQ | Liberate overrun towns, outposts, supply drops. |
| N7 road encounters | SubQ | 25 small roadside events. |
| V6 rafts/docks | SubQ | Cargo raft, skiff, docks. |
| V7 horse depth | SubQ | Breeds, saddlebags, barding, mounted attacks. |
| P3 endgame paths | SubQ | 3 victory paths + legacy boons. |
| P5 inventory UX | Hydrogen | Quick-stack, sort, search, loadouts. |
| P7 benchmark | SubQ | 60 s flythrough benchmark across forest/city/horde/mine. |

## Results
- Mine finished before wave 1 (2026-12-09): mine_inside 40.7 FPS avg with 1.6M triangles (release); headroom for a later cave detail push (voxelM 0.25 -> 0.2) and brighter halls.
(one row per wave: what landed, what is rough, test count)
- Wave 1 (2026-12-09): W3, S1, C1, N1, B1, P4, D1, D2 landed; 3515 tests, 0 clippy. Rough: bushes not in stealth, only camp trader uses faction prices, tiers only change HP (no looks), sledgehammer head too small, item icons are flat drawings.
- Wave 2 (2026-12-09): W1, S4, C2, Z1, B2, V1, P1, D3 landed; 3589 tests, 0 clippy. Rough: winter rain stays rain, bike has no physics body (crosses water, no run-over), flare light hangs where fired, comfort only inside settlement ring, shove = guard quick-tap.
- Wave 3 (2026-12-10): W2, S2, C6, Z2, B5, N2, P6, D4 landed; 3677 tests, 0 clippy. Rough: world layout changed (mine now in a snowy rocky area), --biome flag didn't move the test camera, new animals reuse other animals' models, raiders ignore walls, Blood Moon state not saved mid-night, coastal cliffs not by the lake, journal Notes empty.
- Wave 4 (2026-12-10): W4A, W4B, S3, C3, Z3, B4, N4, V3 landed; 3792 tests, 0 clippy. Rough: hospital/bunker look plain (box rooms) and a zombie spawns next to you; bunker only via --bunker (no hatch E prompt); hospital kills not saved; vehicle parts not wired to E; magazines don't remember ammo type; fire arrows don't burn; spoilage skips sleep hours; dog specialty auto-picked; new icons are tinted copies.
- Wave 5 (2026-12-10): W7, S6, C5, Z5, B3, B6, V4, W4C landed; 3866 tests, 0 clippy. Rough: sewers very dark + zombie at spawn, no manhole E prompt (--sewers only); camp jobs not saved and farm/guard effects only shown; carts have no collider; bleed is instant extra damage; no wild dog packs; rain not drinkable.
- Wave 6 (2026-12-11): W5, S5, C4, Z6, B7, V2, P2, W4D landed; 3969 tests, 0 clippy. Rough: mall looks like an empty grey floor; camp debug FPS fell ~25 -> ~17 over waves 4-6 (check release, speed pass); vehicle bay has no key and armor no recipes; traits not applied; mega herd is a lure not a route; weight stacks with old heavy-carry slow; armor icons are copies.
- Polish 1 (2026-12-11): spawn safety, bunker/sewer E entry, sewer light, hospital save, vehicle bay (Y), traits applied, camp jobs saved + real, weight merge, cart colliders; 3985 tests. Release FPS fine (camp 92, city 67). Still rough: mall is one bare 40x32 m grey hall (needs balcony ring, shop fronts, props, colour); heavy items have no weights in items.json; no ingot recipe.
- Wave 7 (2026-12-11): W6, C7, Z4, Z7, N3, N5, V5, D5 landed (Haiku; some only half wired); 4059 tests, 0 clippy. Rough / TODO for Polish 2: bosses not spawned (no BossRuntime), livestock no pens/lure/snare input, world aging lamps/loot/vines not hooked, shield no stamina/bullet block/arm model, story notes not placed, train armored/turret effects not live, morale food/permadeath not hooked, camp cart + trailer missing from the camp picture (check), 31 new icons are copies; mall still bare.
- Polish 2 (2026-12-11): mine boss live, train upgrades live, carts fixed, mall dressed, lamps die, shield stamina; 4064 tests. Still TODO: 3 bosses (stadium/hospital/bunker) + abilities + scale/tint, wild livestock drawing + snares, vines, riot bullet block + shield on arm, story notes placement + ending UI, camp permadeath, job payouts by morale.
- Wave 8 (2026-12-11): S7, N6, N7, V6, V7, P3, P5, P7 landed; 4108 tests, 0 clippy; benchmark avg 41.6 FPS (PASS). All 8 waves done. TODO: rafts not drawn + no dock/recipes/hold; horse gear not wired; reclaim has no outpost trader/bed/crate; road events dog/survivor only messages; fatigue melee/mining + ground sleep; bag search; boon picker; plus the Polish 2 TODO list.
