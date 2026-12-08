# MINE-5: mining with a pickaxe (ore rocks, ore items, regrowth, saved)

Files: data/items.json, data/weapons.json, data/mine.json, game_player/src/mining/mod.rs, game_player/src/mining/nodes.rs, game_player/src/mining/save.rs, game_player/src/mining/tests.rs, game_player/src/lib.rs, world/src/mine/mod.rs, rotland/src/mine/ore.rs, rotland/src/mine/mod.rs, rotland/src/mine/tests.rs, rotland/src/app/frame_actors/update/combat.rs, rotland/src/app/render_frame/world_props.rs, rotland/src/app/save_load.rs, game/src/lib.rs, rotland/src/app/state/world.rs, rotland/src/app/start_world/restore.rs, rotland/src/app/render_frame.rs, game_player/src/mining/mod.rs

Test: mining

Read `docs/PLAN_MINE.md`. The owner wants: "mine for minerals, and a shop at the entrance so you can mine and sell
when you come out". The shop is MINE-6; this task is the mining itself. Copy the TREE FELLING design: read
`game_player/src/trees/` (hits per tree, wood drop, save) and how `rotland/src/app/frame_actors/update/combat.rs`
calls `strike_trees(swung, ...)` after a melee swing. Mining works the same way with a pickaxe on ore rocks.
(Check where weapons are defined: `weaponId` in data/items.json points into the weapons data file; find it.)

## What to build
1. Items (data/items.json): `pickaxe` (weapon, melee like `axe`: similar weight/damage, slower swing;
   value ~40) and ores, category "material", stack 20: `coal` (value 3, weight 0.6), `copper_ore` (6, 1.0),
   `iron_ore` (5, 1.2), `silver_ore` (14, 1.0), `quartz` (8, 0.5), `gold_ore` (30, 1.2), `raw_gem` (45, 0.2).
   Colours that read as each ore. The weapon entry for `pickaxe` in the weapons data.
2. Pure logic `game_player/src/mining/`: `OreNodes` built from the mine's ore spots
   (`world::mine::ore_spot_positions`), each node: id (stable: mine node + index), ore, position, hits left.
   `strike(swing_pos, swing_dir, weapon_id, now_day) -> Option<MineHit>`: only `pickaxe` mines; a node within
   `mining.reachM` (2.2) in front of the swing takes a hit; after `hitsPerOre[ore]` hits (coal 3 ... raw_gem 6) it
   breaks: yield `yield[ore]` = [min,max] items (seeded per node + day, deterministic), node hidden until
   `respawnDays` (3) game days later. Return what happened (hit, broke + items) so the game shows a toast and plays
   the hit effect. Save/load: broken nodes with the day they regrow (like fallen trees). All numbers in
   data/mine.json `mining` with `_why`.
3. Game wiring: `rotland/src/mine/ore.rs`: keep `OreNodes` in the mine state; after melee swings call strike;
   add the items to the inventory (if the bag is full, drop the rest as a ground pickup the way loot does, or show
   "Bag full"); toast "+2 Copper Ore". Draw each live node as the model `mine_ore_<ore>` (models come from another
   helper; if the model is missing in the pack, draw nothing and log once) through the mine props hook in
   `world_props.rs` (inside mode keeps mine props). A broken node draws `mine_ore_<ore>_broken` if present.
   Save/load through `save_load.rs` with the other world state (old saves load with no broken nodes).
4. Small particle/hit feedback: reuse whatever the tree/axe hit uses (dust or chips); no sounds (owner removed
   all sounds).

## Tests (`game_player/src/mining/tests.rs`, add to the crate's test setup the way other modules do)
- only the pickaxe mines; the bat or axe does nothing to a node.
- a node breaks after exactly hitsPerOre hits and yields within [min,max]; same seed/day -> same yield.
- a broken node regrows after respawnDays, not before.
- save -> load keeps broken nodes and their regrow day; an old save without the key loads fine.
- every ore spot of the mine gets a node; node ids are stable across two builds.

## Rules
Only these files (tiny extra edits allowed if truly needed: list them). Another helper is making Blender models at
the same time (tools/blender, assets/models): do not touch those, and do not run the baker. Numbers in data or
tagged. Run ONLY `tools/gate.sh --task tasks/MINE-5.md --quick` until it passes (Claude runs the full check). No
pictures needed for this task. Do not commit. Fill in Worker notes.

## Worker notes
- Done: pickaxe (weapons.json, melee, `twoHanded`, slower than the axe) and 7 ore items (items.json, `material`, stack 20). Pure logic in `game_player/src/mining/` (mod, nodes, save, tests). Numbers in data/mine.json `mining` (reachM 2.2, frontCos 0.5, respawnDays 3, hits and yield per ore) with `_why` + `new: DECISIONS 2026-12-08 (mine)`. Claude: add the DECISIONS rows (docs/ is not mine to edit).
- Gate quick: clippy PASS, 9 mining tests PASS. Full gate NOT run (quick only, as asked).
- Scope: the extra files are listed on the Files line: game/src/lib.rs (facade re-export), rotland/src/app/state/world.rs (`world.ore` field), rotland/src/app/start_world/restore.rs (builds the rocks from the world and loads the save), rotland/src/app/render_frame.rs (ore props added after the props limit, so inside mode draws them), game_player/src/mining/mod.rs.
- Scope check still fails only on files from the other helper (assets/models/mine/*, data/budgets.json, tools/blender/hq/*) and .commandcode/taste; none of them is from this task.
- Wiring: ore rocks live in `WorldState.ore` (not MineWorld) because `save_now` has no render state. Built in restore (before streaming). Strike: rotland/src/mine/ore.rs `strike_ore`, called in combat.rs right before `strike_trees` with the same swing. Save key `mine_ore` in systems.extra (save_load.rs); old saves load with every rock standing.
- Props: a standing rock draws `mine_ore_<ore>`, a broken one `mine_ore_<ore>_broken`, both if present; a missing model draws nothing (logged once). The hook is in render_frame.rs (not world_props.rs), because the props chain lives there.
- Not done: no hit particles (the tree hit has none either; no sounds). Models: `pickaxe.glb` and the `mine_ore_*` models are not in the pack yet (Blender helper). The pickaxe model path is `res://assets/models/weapons/pickaxe.glb`.
- Ore node ids are `ore_<ore>_<spot index>`; they depend on the order of `world::mine::ore_spot_positions`, which is stable for one seed.
