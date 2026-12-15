# Plan v3.0: "The War for the Region"

Agreed with the owner 2026-12-15. Same wave workflow as v10 (`docs/PLAN_V10.md`: write-blind helpers, one fixer,
Claude checks + commits). "Make it work first" still holds; 20 FPS average floor still holds; no sounds; ground green.

## The jump
- 0 -> v1: the game exists (Rust engine, world, camp, guns, zombies). "Can I survive?"
- v1 -> v2 (+ v10): the world is deep (horde, light, economy, companions, inside worlds, ~60 systems). "Is there lots to do?"
- **v2 -> v3: the world moves without you, and you rise to rule it. "Does the world matter, and do I matter in it?"**

## Owner choices (2026-12-15)
| Choice | Answer |
|---|---|
| Player role | **Leader.** You grow from one survivor to the head of a faction and give orders on a region map. |
| Can the world beat you | **Yes.** Factions and hordes can take your outposts and even your camp while you are away. |
| Story | **Kept mysterious.** Told only through notes, places and hints; never fully explained. |

## Pillars
1. **Living region.** The map is split into ~20 territories. Each game day a strategy tick runs for every territory:
   factions expand or retreat, towns grow or fall, caravans move, hordes migrate. Off-screen = cheap numbers only; when
   the player arrives, the territory state decides what spawns (damage, owners, walls, bodies). Reuses N1 factions,
   R95 caravans + town threat, mega herds, W6 world aging.
2. **Your faction.** Camp -> outposts (reclaimed towns, N6) -> towns. Region map screen (Hydrogen UI): see territories,
   assign a leader survivor to each holding, set jobs, send caravans, send squads to attack or defend, set taxes/rations.
   Holdings have morale, food, defence; low ones rebel or get overrun. Losing the home camp is not game over: you keep
   your best holding (if none: run ends, legacy boons apply).
3. **Rival factions are players too.** The 4 factions get simple goals (raider: loot, traders: routes, military:
   territory, cult: spread the Rot). They attack holdings, offer deals, demand tribute, break truces. Diplomacy is a
   short menu: truce, trade pact, tribute, war.
4. **The Rot adapts.** Per territory and season, zombies drift toward counters to how the player fights (fire use ->
   burn-resistant, guns -> armoured, stealth -> keen senses). **Horde Lords**: named elite zombies that lead migrating
   hordes; killing one breaks its horde. Late game threat grows with your size.
5. **Mystery spine.** The source of the Rot sits somewhere deep (under the mine/bunker). Notes, symbols, strange sites
   and the cult hint at it; the 3 endings stay, but none explains everything. No cutscenes, no big text dumps.
6. **See the war.** Far zombie stand-ins (left over from v2.2) so marching hordes are visible from far away; burning
   towns and smoke columns on the horizon; storms and blizzards that change fights.

## Phase 0: fix v10 first (Wave 0)
All "Still TODO" items in `docs/PLAN_V10.md` Results go first, because v3 builds on them: 3 bosses + abilities,
wild livestock + snares, vines, riot shield block + arm model, story notes placement + ending UI, camp permadeath,
job payouts by morale, rafts drawn + docks, horse gear, outpost trader/bed/crate, road events, fatigue for
melee/mining + ground sleep, bag search, boon picker. Plus open rows in `docs/ISSUES.md`.

## Waves (rough split; job sections are written per wave in `tasks/V3-W<n>.md`)
| Wave | Theme | Main jobs |
|---|---|---|
| W0 | v10 cleanup | the list above (2 waves if needed) |
| W1 | Region core | territory map data (`data/region.json`), daily strategy tick (pure logic, `game_world/src/region/`), save/load, F1 region debug view, 30-day region simulator test |
| W2 | Region map screen | map UI, territory info, holdings list, owner colours, horde arrows (Hydrogen) |
| W3 | Your faction | holdings, leaders, jobs, caravans between holdings, morale/food/defence per holding, rebellion |
| W4 | Orders + squads | send squads to attack/defend/scout; results resolved off-screen or played live if you are there |
| W5 | Rival factions | goals, attacks on holdings, diplomacy menu, tribute, truce breaking; camp can fall |
| W6 | The Rot adapts | adaptation per territory, 3 new zombie variants, Horde Lords + migrating hordes |
| W7 | See the war | far horde stand-ins, burning towns / smoke on horizon, storms + blizzard fights |
| W8 | Mystery | origin site deep underground (inside world), notes/symbols spread, cult hints, endings tied in |
| W9 | Polish + speed | rough edges from W1-W8, region tick speed check, play build |

## Rules for v3
- Region tick must stay cheap: whole-region daily tick under 5 ms; test in the region simulator.
- The live world reads territory state when a chunk loads; never simulate far zombies one by one.
- Old saves load (region starts fresh from the current world state).
- Each wave: owner plays, short report (what landed, what is rough, what to try).
