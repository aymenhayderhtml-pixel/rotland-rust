# R100 notes - twinblade spear

## What was made
A new rare melee weapon, `double_spear` ("Twinblade Spear"): our own ~2.5 m
double-bladed spear. A pale silver-grey shaft wrapped in three thin gold spirals
running end to end, open gold vine-work (four curling tendrils per end) cradling
each blade, and a pale blue gem in a gold diamond setting at each blade base.
Each end has a wide silver-white crescent with a lighter honed cutting bevel, a
raised spine, a few grey wear nicks and a small back spur hook. The two blades
curve opposite ways (S-shape). The middle grip is wrapped leather with fine gold
wire and gold end rings. Two-handed, grip at the middle.

## Files
- `tools/blender/weapons/double_spear.py` - the model script (new).
- `tools/blender/weapons/build_weapons.py` - added `double_spear` to the build list.
- `assets/models/weapons/double_spear.glb` - built model, 6708 triangles (budget 8000).
- `assets/icons/double_spear.png` - inventory/hotbar icon (made by `render_icons.py -- --only=double_spear`).
- `game/tests/all/twinblade_spear_tests.rs` - new tests.
- `game/tests/all/main.rs` - `mod twinblade_spear_tests;`.
- `docs/screenshots/r100/` - 800px previews (whole weapon, each blade) + an in-game close-up.

## Data (all numbers are in one DECISIONS row, 2026-12-07)
- `data/weapons.json` `double_spear`: damage 42, range 2.8 m, arc 160 deg,
  windup 0.24 s, cooldown 0.95 s, stamina 18, knockback 3.0, stagger 0.4,
  max targets 3, noise 4. Long reach and a wide sweep that can catch several
  zombies; slower than a knife, less raw damage than the fire axe.
- `data/items.json`: weight 3.2, value 140, `weaponId` double_spear.
- `data/melee_moves.json`: class `twinblade` (three steps, reuses the existing
  baked `melee_2h`, `melee_2h_b`, `melee_2h_c` sweep clips).
- `data/stances.json`: `double_spear` uses the existing `spear` stance/grip.
- `data/sounds.json`: reuses `swing_heavy` (no new sound).
- `data/weapon_wear.json`: 0.0018 wear a hit (rare, well made).
- `data/gunsmith.json`: price 130 scrap.
- `data/loot_tables.json`: rare drops in `ruin` (weight 2) and `cabin` (weight 1).
- `data/budgets.json`: the weapons folder cap went 3000 -> 8000 so the baker accepts this hero weapon
  (owner asked for 5000+ triangles, not a low-poly weapon).
- `docs/DECISIONS.md`: one R100 row covering the numbers above.

## Poses
No new pose was needed: `melee_2h`, `melee_2h_b` and `melee_2h_c` already give the
two-handed sweeping swings this weapon uses, and the spear stance already supplies
the two-handed grip and `grip_L` IK. `humanoid*.py` and the rig were not touched.

## Shared-file edits (small)
- `game/tests/all/main.rs`: one `mod` line.
- `tools/blender/weapons/build_weapons.py`: one weapon name.
- `humanoid/src/weapon.rs`: `double_spear` added to the two-handed list.
- `humanoid/tests/two_hand_swing_tests.rs`: the expected two-handed count 15 -> 16.
- `data/stances.json`: one weapon line, plus an off-hand grip override (0.28 m).
- `data/budgets.json`: the weapons folder cap 3000 -> 8000.
- The data files listed above.

## Baking
`assets/models.pack` was baked in this worktree (710 models) so the new glb is in the pack.
It is not committed (gitignored).

## Pictures
- `docs/screenshots/r100/double_spear_800.jpg` - whole weapon on mid-grey.
- `docs/screenshots/r100/double_spear_blade_top.jpg` and `..._blade_bottom.jpg` -
  a close-up of each blade, filigree, gem and shaft end.
- `docs/screenshots/r100/hold_close.jpg` - in-game close-up (hidden screen,
  `--save-dir=/tmp/r100-saves`, `--weapon=double_spear --pose=melee_2h_b@0.35
  --cam-yaw=70 --cam-dist=2.8`), plus `hold_close_center.jpg` (centre crop).
- `assets/icons/double_spear.png` - icon re-rendered from the silver/gold model.

## Questions
None. The owner can tune every number in the data files.
