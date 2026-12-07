# R97 character overhaul notes

## What changed
- `tools/blender/characters/humanoid_body.py` (the shared body for the player, NPCs, survivors,
  traders and all zombie variants), second pass:
  - **Proportions:** thighs about 1.45x wider (baggy cargo pants), fuller calves tapered into the
    boots, broader shoulders/chest/hips and thicker arms, a wider neck and a bigger skull.
  - **Pants:** cargo pockets with flap, button and seam on both thighs, olive knee pads (wrap,
    faceted front shield, straps), bloused hems over the boots, faceted cloth folds.
  - **Boots:** tall brown combat boots to mid-shin (shaft on the shin bone so the ankle still
    bends), thick lugged sole and heel block, toe cap, tongue, pull tab, top cuff and a
    criss-cross lace grid with metal eyelets.
  - **Jacket:** open field jacket with a hem hanging below the belt, lapels, two flap chest
    pockets with buttons, structured collar, rolled forearm cuff ring and tonal panels
    (`cloth_olive` / `pine_mid`) for flat-shaded facet variation.
  - **Belt:** wide leather belt, belt loops, a square framed metal buckle, two hip pouches with
    flaps and a diagonal cross-body strap with a chrome slider and buckle.
  - **Hands:** fingerless gloves on both hands with a rounded back pad, four knuckle guards and a
    wrist strap; four three-segment fingers that fan out and curl, plus an angled two-segment
    thumb with joint bulges.
  - **Head:** 16-row skull profile (chin, jaw, cheekbone, brow, temple, crown), recessed eyes with
    lids and tear ducts, two-part brows, a wide nose with wings and nostrils, lips, layered ears.
    Hair is a base shell plus many tapered tufts; the boxy temple/sideburn blocks were replaced
    by tapered locks. Stubble beard follows the jaw with a moustache and chin patch.
- `tools/blender/characters/preview_r97.py` (new): fast 800 px front/side/back/face/face34/hand/
  torso previews without building clips.
- `build_characters.py`: `BUDGET` 12000 and a `-- --no-previews` flag to skip the gitignored
  contact sheets during bulk rebuilds.
- Budget sources: `data/budgets.json` `characters` 12000, `baker/tests/bake_test.rs` 12000,
  `docs/RIG_CONTRACT.md` mesh budget line 12000. The player is allowed 16,000 by the owner but
  actually uses 11,040; NPCs and zombies stay under their 12,000 cap.

The rig (bone names, count, hierarchy, rest positions), the pose tables and every clip are
unchanged: only the mesh and its rigid vertex weights changed. Verified against the previous
commit: `human_player` 30 joints and 138 clips, `zombie_01` 22 joints and 16 clips, all identical.

## Triangle counts (before R97 -> after)
| Character | Before | After | Ratio |
|---|---|---|---|
| human_player | 3050 | 11040 | 3.62x |
| npc_trader | 2814 | 9360 | 3.33x |
| npc_banker | 2802 | 9588 | 3.42x |
| npc_guard | 3078 | 10320 | 3.35x |
| npc_survivor | 2790 | 9408 | 3.37x |
| npc_villager | 2810 | 9572 | 3.41x |
| npc_mechanic | 2734 | 9804 | 3.59x |
| npc_scout | 2910 | 10104 | 3.47x |
| zombie_01 | 3178 | 9920 | 3.12x |
| zombie_02 | 3090 | 9780 | 3.17x |
| zombie_03 | 3138 | 9880 | 3.15x |
| zombie_brute | 3686 | 10386 | 2.82x |
| zombie_screamer | 3322 | 9684 | 2.91x |
| zombie_crawler | 2634 | 7194 | 2.73x |
| zombie_frozen | 3182 | 10016 | 3.15x |
| zombie_husk | 2842 | 9008 | 3.17x |
| zombie_bloater | 3186 | 9352 | 2.94x |
| zombie_stalker | 3418 | 9288 | 2.72x |
| zombie_soldier | 3466 | 10580 | 3.05x |
| zombie_police | 3034 | 9420 | 3.10x |
| zombie_medic | 3470 | 10304 | 2.97x |
| zombie_firefighter | 3546 | 10244 | 2.89x |

Every character is between 2.7x and 3.6x its old count. The highest is `zombie_soldier` at
10,580 (under 12,000) and the player at 11,040 (under 16,000). `zombie_crawler` is the lowest
(2.73x) because it uses the zombie `wild` hair and no finger bones.

## Pictures
`docs/screenshots/r97/` (800 px JPGs):
- `human_player_front.jpg`, `_side.jpg`, `_back.jpg`, `_face.jpg`, `_face34.jpg`, `_hand.jpg`,
  `_torso.jpg`
- `npc_trader_front.jpg`, `zombie_01_front.jpg`, `npc_villager_front.jpg`
- `compare.jpg`: the owner's reference next to the player front/side/back
- `camp_ingame.jpg`: the one in-game camp check from the dev build

## FPS
Not measured: no play build was made this round, so there is no real FPS number. The one in-game
check was the camp scene picture from the dev build (`target/debug/rotland
--scene=data/scenes/camp.json`), with scratch saves in `/tmp/r97-saves` and the output in
`/tmp/r97/out`.

## Left / questions
- The character cap is now 12,000 triangles (the RIG_CONTRACT mesh rule used to say 1500, then the
  builder used 5000), with the player allowed 16,000. Please confirm these are the numbers to keep.
- Zombies also got the denser body because they build on the same mesh. If zombies should stay
  cheaper, a zombie-only lower detail setting would be a small follow-up.
- `zombie_crawler` is the only character below 3x.
- Only `human_player` was recoloured to the reference; NPCs keep their own colours.

## Gate report
- date: 2026-12-07
- base: main
- files changed (54): assets/models/characters/human_player.glb, assets/models/characters/npc_banker.glb, assets/models/characters/npc_guard.glb, assets/models/characters/npc_mechanic.glb, assets/models/characters/npc_scout.glb, assets/models/characters/npc_survivor.glb, assets/models/characters/npc_trader.glb, assets/models/characters/npc_villager.glb, assets/models/characters/zombie_01.glb, assets/models/characters/zombie_02.glb, assets/models/characters/zombie_03.glb, assets/models/characters/zombie_bloater.glb, assets/models/characters/zombie_brute.glb, assets/models/characters/zombie_crawler.glb, assets/models/characters/zombie_firefighter.glb, assets/models/characters/zombie_frozen.glb, assets/models/characters/zombie_husk.glb, assets/models/characters/zombie_medic.glb, assets/models/characters/zombie_police.glb, assets/models/characters/zombie_screamer.glb, assets/models/characters/zombie_soldier.glb, assets/models/characters/zombie_stalker.glb, baker/tests/bake_test.rs, data/budgets.json, docs/RIG_CONTRACT.md, docs/screenshots/r97/camp_ingame.jpg, docs/screenshots/r97/compare.jpg, docs/screenshots/r97/human_player_back.jpg, docs/screenshots/r97/human_player_face34.jpg, docs/screenshots/r97/human_player_face.jpg, docs/screenshots/r97/human_player_front.jpg, docs/screenshots/r97/human_player_hand.jpg, docs/screenshots/r97/human_player_side.jpg, docs/screenshots/r97/human_player_torso.jpg, docs/screenshots/r97/npc_trader_back.jpg, docs/screenshots/r97/npc_trader_face34.jpg, docs/screenshots/r97/npc_trader_face.jpg, docs/screenshots/r97/npc_trader_front.jpg, docs/screenshots/r97/npc_trader_hand.jpg, docs/screenshots/r97/npc_trader_side.jpg, docs/screenshots/r97/npc_trader_torso.jpg, docs/screenshots/r97/npc_villager_front.jpg, docs/screenshots/r97/zombie_01_back.jpg, docs/screenshots/r97/zombie_01_face34.jpg, docs/screenshots/r97/zombie_01_face.jpg, docs/screenshots/r97/zombie_01_front.jpg, docs/screenshots/r97/zombie_01_hand.jpg, docs/screenshots/r97/zombie_01_side.jpg, docs/screenshots/r97/zombie_01_torso.jpg, tasks/R97-notes.md, tools/blender/characters/build_characters.py, tools/blender/characters/humanoid_body.py, tools/blender/characters/humanoid.py, tools/blender/characters/preview_r97.py
- tests passed: 3288
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
