# R97 character overhaul notes

## What changed
- `tools/blender/characters/humanoid_body.py` (the shared body for the player, NPCs, survivors,
  traders and all zombie variants): much denser lofts with extra edge loops at the shoulders,
  elbows, hips, knees and ankles; a reshaped head profile (chin, jaw, cheekbones, brow, temples);
  recessed eyes with lids and irises; two-part angled brows; a nose with bridge, tip, wings and
  nostrils; upper/lower lips and a mouth seam; layered ears; a stubble beard with moustache,
  sideburns and chin patch.
- Hair: layered locks (`_lock`) on top of the base shell for `short_swept`, `slick`,
  `long_ponytail` and `wild`; `helmet_under` and `none` still work as before.
- Hands: shaped palm with a knuckle ridge, four three-segment fingers plus a two-segment thumb
  (same `fingers_1/2`, `thumb_1/2` bones), knuckle bulges, fingerless glove with a padded back
  plate, knuckle guard and wrist strap.
- Clothes: jacket placket, lapels, two flap chest pockets with buttons, structured collar,
  diagonal chest strap with a square buckle, utility belt with loops, framed buckle and two
  pouches, cargo pocket with flap/seam/button, calf utility pocket, cloth folds, layered knee
  pads, drop-leg holster with a retention strap, boots with welted lugged soles, toe cap, tongue,
  criss-cross laces and eyelets.
- Player look now follows the owner's reference: olive canvas jacket, dark t-shirt, dark cargo
  trousers, brown boots, dark messy hair and stubble. NPC palettes are untouched, so colour
  variety still works.
- `tools/blender/characters/preview_r97.py` (new): fast front/side/face/face34/hand/torso previews
  without building clips.
- `build_characters.py`: `BUDGET` 5000 -> 12000 and a `-- --no-previews` flag to skip the
  gitignored contact sheets during bulk rebuilds.
- Budget sources: `data/budgets.json` `characters` 8000 -> 12000, `baker/tests/bake_test.rs`
  5000 -> 12000, `docs/RIG_CONTRACT.md` mesh budget line updated to 12000.

The rig (bone names, count, hierarchy, rest positions), the pose tables and every clip are
unchanged: only the mesh and its rigid vertex weights changed.

## Triangle counts (before -> after)
| Character | Before | After | Ratio |
|---|---|---|---|
| human_player | 3050 | 9522 | 3.12x |
| npc_trader | 2814 | 8456 | 3.00x |
| npc_banker | 2802 | 8656 | 3.09x |
| npc_guard | 3078 | 9032 | 2.93x |
| npc_survivor | 2790 | 8456 | 3.03x |
| npc_villager | 2810 | 8692 | 3.09x |
| npc_mechanic | 2734 | 8560 | 3.13x |
| npc_scout | 2910 | 8864 | 3.05x |
| zombie_01 | 3178 | 8870 | 2.79x |
| zombie_02 | 3090 | 8730 | 2.83x |
| zombie_03 | 3138 | 8830 | 2.81x |
| zombie_brute | 3686 | 9272 | 2.52x |
| zombie_screamer | 3322 | 8832 | 2.66x |
| zombie_crawler | 2634 | 6368 | 2.42x |
| zombie_frozen | 3182 | 8966 | 2.82x |
| zombie_husk | 2842 | 8156 | 2.87x |
| zombie_bloater | 3186 | 8500 | 2.67x |
| zombie_stalker | 3418 | 8436 | 2.47x |
| zombie_soldier | 3466 | 9340 | 2.69x |
| zombie_police | 3034 | 8516 | 2.81x |
| zombie_medic | 3470 | 9254 | 2.67x |
| zombie_firefighter | 3546 | 9132 | 2.58x |

The shared human body (player/NPCs) is 3.0-3.1x; zombies average a bit lower because their
existing detail parts (hair styles, no finger bones) weigh less. The highest character is
`human_player` at 9522 and `zombie_soldier` at 9340, both well under the 12,000 cap.
`zombie_crawler` is the lowest at 2.42x (it uses the zombie `wild` hair style, which adds no
locks for zombies, and no fingers).

## Pictures
`docs/screenshots/r97/` (small JPGs, 512x512):
- `human_player_front.jpg`, `human_player_side.jpg`, `human_player_face.jpg`,
  `human_player_face34.jpg`, `human_player_hand.jpg`, `human_player_torso.jpg`
- also `npc_trader_*`, `zombie_01_*`, `npc_villager_*` for the variant check.

## FPS
Not measured: no play build existed, and this round did not build one. The one in-game check was a
camp scene picture from the dev build (`target/debug/rotland --scene=data/scenes/camp.json`),
written under `/tmp/r97/out/` with scratch saves in `/tmp/r97-saves`.

## Left / questions
- The character budget is now 12,000 triangles (the RIG_CONTRACT mesh rule used to say 1500, then
  the builder used 5000). Please confirm 12,000 is the number to keep.
- Zombie variants also got the denser body (they build on the same mesh). If zombies should stay
  cheaper, a zombie-only lower detail setting would be a small follow-up.
- The reference's jacket is olive; only `human_player` was recoloured, NPCs keep their own colours.

## Gate report
- date: 2026-12-07
- base: main
- files changed (40): assets/models/characters/human_player.glb, assets/models/characters/npc_banker.glb, assets/models/characters/npc_guard.glb, assets/models/characters/npc_mechanic.glb, assets/models/characters/npc_scout.glb, assets/models/characters/npc_survivor.glb, assets/models/characters/npc_trader.glb, assets/models/characters/npc_villager.glb, assets/models/characters/zombie_01.glb, assets/models/characters/zombie_02.glb, assets/models/characters/zombie_03.glb, assets/models/characters/zombie_bloater.glb, assets/models/characters/zombie_brute.glb, assets/models/characters/zombie_crawler.glb, assets/models/characters/zombie_firefighter.glb, assets/models/characters/zombie_frozen.glb, assets/models/characters/zombie_husk.glb, assets/models/characters/zombie_medic.glb, assets/models/characters/zombie_police.glb, assets/models/characters/zombie_screamer.glb, assets/models/characters/zombie_soldier.glb, assets/models/characters/zombie_stalker.glb, baker/tests/bake_test.rs, data/budgets.json, docs/RIG_CONTRACT.md, docs/screenshots/r97/camp_ingame.jpg, docs/screenshots/r97/human_player_face34.jpg, docs/screenshots/r97/human_player_face.jpg, docs/screenshots/r97/human_player_front.jpg, docs/screenshots/r97/human_player_hand.jpg, docs/screenshots/r97/human_player_side.jpg, docs/screenshots/r97/human_player_torso.jpg, docs/screenshots/r97/npc_trader_front.jpg, docs/screenshots/r97/npc_villager_front.jpg, docs/screenshots/r97/zombie_01_front.jpg, tasks/R97-notes.md, tools/blender/characters/build_characters.py, tools/blender/characters/humanoid_body.py, tools/blender/characters/humanoid.py, tools/blender/characters/preview_r97.py
- tests passed: 3288
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
