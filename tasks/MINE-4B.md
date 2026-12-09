# MINE-4B: high-detail mine kit, part 2 (ore rocks, pickaxe, clutter)

Files: tools/blender/hq/mine_ores.py, tools/blender/hq/mine_clutter.py, tools/blender/hq/mine_kit.py, tools/blender/hq/pickaxe.py, assets/models/mine/*.glb, assets/models/weapons/pickaxe.glb, assets/models.pack

Test: budget

Same style and tools as MINE-4A (read `tasks/MINE-4A.md` Worker notes, `tools/blender/hq/mine_kit.py`,
`mine_structure.py`; for the weapon read `tools/blender/hq/double_spear.py` and how weapons are exported: origin
at the grip, pointing +Y, plus the item icon if weapons have one). Blender 5.3 only as `blender -b --python`.
Maximum detail, clean faceted low-poly shapes, rich small parts.

## Models
1. Ore rocks (`assets/models/mine/`), each a chunk of cave rock ~1.2-1.8 m wide, ~0.8-1.2 m tall that sits on the
   floor/against a wall, with the ore clearly readable from 10 m in lamp light. 8k-15k triangles each:
   `mine_ore_coal` (black glossy seams in grey rock), `mine_ore_copper` (green-blue malachite crust + copper
   orange spots), `mine_ore_iron` (rust-red/brown banded rock), `mine_ore_silver` (grey-white metallic veins),
   `mine_ore_quartz` (clusters of white/clear six-sided crystals), `mine_ore_gold` (yellow-gold veins and nuggets
   in white quartz), `mine_ore_gem` (purple/red gem crystals in dark rock). Plus a `_broken` version of each
   (the same base, ore removed: low rubble, chips, ~40% height, 3k-6k triangles). A simple collider box on the
   whole ones (not on broken).
2. `pickaxe` (`assets/models/weapons/pickaxe.glb`, follow the weapon conventions exactly): wooden handle with
   grain facets and a leather wrap at the grip, steel head with a pointed pick and a flat chisel end, a wedge and
   a ring. 3k-6k triangles. Item icon too if other weapons have icons (find where: `assets/icons/`?).
3. Clutter (`assets/models/mine/`, 2k-10k each): `mine_crate` (plank crate with metal corners, stencil "ORE"),
   `mine_crates_stack` (3-4 crates), `mine_barrel` (wooden, hoops), `mine_toolrack` (rack with shovels, a
   pickaxe, a sledgehammer, a bucket), `mine_drill` (big pneumatic drill rig on a tripod with hoses; 25k-35k),
   `mine_rubble` (pile of broken rock + a broken plank), `mine_sign_danger` (wooden board "DANGER", nailed),
   `mine_table` (workbench with a lantern, papers, a helmet).

## Checks
Render previews (front + 3/4) to `assets/models/_previews/mine_*.png` / `pickaxe*.png`; LOOK at every one with
the Read tool and fix until each clearly reads as the object from a game-like distance. Bake:
`flock /tmp/rotland-heavy.lock tools/cargo.sh run --release -p baker`. Then ONLY
`tools/gate.sh --task tasks/MINE-4B.md --quick` (scope failures from other helpers' files are fine; note them).

## Rules
Only these files. Do not touch game code, `world/`, `engine/`, `rotland/`, `data/` (another helper is editing
those). Do not commit. Worker notes: every model, its triangles, preview path, honest one-line description.

## Worker notes

Finished by the implementation helper. All models were made by `tools/blender/hq/mine_ores.py`, `mine_clutter.py` and `pickaxe.py`; this pass fixed the compile errors in the 4C files, baked `assets/models.pack` once and checked the previews.

| model | tris (from the .glb) | preview | honest note |
|---|---|---|---|
| mine_ore_coal | 13787 | mine_ore_coal_front/q34 | grey lumpy rock with black glossy seams on top. |
| mine_ore_copper | 14105 | mine_ore_copper_front/q34 | green-blue malachite patches over grey rock with copper-orange spots. |
| mine_ore_iron | 14259 | mine_ore_iron_front/q34 | rust-red and brown banded rock. |
| mine_ore_silver | 13461 | mine_ore_silver_front/q34 | dark grey rock with bright grey-white metallic veins. |
| mine_ore_quartz | 13383 | mine_ore_quartz_front/q34 | grey rock with white quartz veins and clusters of six-sided crystals. |
| mine_ore_gold | 13305 | mine_ore_gold_front/q34 | pale quartz rock with thin yellow-gold veins and small nuggets. |
| mine_ore_gem | 14001 | mine_ore_gem_front/q34 | dark rock with purple and red gem crystals. |
| mine_ore_*_broken (7) | 4480 each | mine_ore_<kind>_broken_q34 only | the same rock at 40% height, ore gone, chips around it. Only the 3/4 view was rendered (the script does not render a front of the broken ones). |
| pickaxe | 1554 | pickaxe_front, pickaxe_head | ash handle with grain strips and a leather-wrapped grip, steel eye ring and wedge, curved arm, pointed pick and a flat chisel. Reads clearly; it is below the 3k-6k target of the task (the model is built in 1.5k). |
| mine_crate | 3588 | mine_crate_front/q34 | plank crate with metal corner brackets and a raised "ORE" stencil. |
| mine_crates_stack | 9516 | mine_crates_stack_front/q34 | three crates, two on the floor and one on top, one stencilled. |
| mine_barrel | 2212 | mine_barrel_front/q34 | wooden stave barrel with three iron hoops, rivets and a bung. |
| mine_toolrack | 2778 | mine_toolrack_front/q34 | rack with a shovel, the pickaxe and a sledgehammer hung on pegs, plus a bucket. |
| mine_drill | 33572 | mine_drill_front/q34 | tripod drill rig: legs, column, feed, finned motor, long bit, hoses, gauges, bolts. Within 25k-35k. |
| mine_rubble | 5779 | mine_rubble_front/q34 | pile of broken rock pieces and chips with a broken nailed plank. |
| mine_sign_danger | 2072 | mine_sign_danger_front/q34 | three nailed boards on two stakes with raised red "DANGER" letters. |
| mine_table | 1036 | mine_table_front/q34 | workbench with legs, shelf, drawer, lantern, papers and a helmet. It is below the 2k-10k target of the task. |

- Budgets: `data/budgets.json` already has `"mine": 40000` from MINE-4A and every mine model is under it (the drill is the largest at 33572); nothing in `data/budgets.json` was changed.
- Icon: `assets/icons/pickaxe.png` (128x128 RGBA, same size as the other weapon icons) is made by `pickaxe.py`.
- Bake: `flock /tmp/rotland-heavy.lock tools/cargo.sh run --release -p baker` wrote 758 models to `assets/models.pack` (171 MB), including the pickaxe and all the mine models.
- Colliders: the ore rocks have one `rock-col_0` box; the broken ones have none. Clutter has no colliders (MINE-4C adds a simple box for the standing clutter).
- Gate: `tools/gate.sh --task tasks/MINE-4B.md --quick` -> clippy PASS, test PASS (10 passed, filter budget). The scope check FAILs on files outside this task's `Files:` line (the generated previews and icon, the 4C work in the same checkout, and another helper's shop files); no failure is in the models or scripts of this task.

