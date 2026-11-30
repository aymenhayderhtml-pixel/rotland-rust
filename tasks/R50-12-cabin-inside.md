# R50-12: the inside of the island cabin

Found by the lead in `/tmp/r50-pics/07/cabin_inside.png`. Cabin model: `tools/blender/buildings/cabin.py` (Blender x, y; the game's local z = -Blender y; the floor is raised by `F`).

Test: r50_12

Files: data/island_content.json, world/src/lake/island_content.rs, world/src/lake/island_loot.rs, world/tests/island_content_tests.rs, rotland/src/ground_detail.rs, tasks/R50-12-cabin-inside.md (add the files you need, with the reason)

## A. Loot containers
Checked by reading: `cabinCrates` (-1.9, 1.2) is inside the bed, (1.9, -0.6) touches the table, and all three use the terrain height, not the cabin floor. The model already has `loot_1` (table), `loot_2` (shelf top) and `loot_3` (bed). R50-05 said that the POI makes no containers: NOT proven.
1. Prove it: follow how POI `loot_N` markers become searchable containers for a normal cabin, and test, through the real functions, what the `island_cabin` POI gives. Report the number, the positions and the loot table.
2. If the markers work: remove the three extra cabin crates (2-4 containers is the rule, so the 3 markers are right). If they don't work for `island_cabin` but do for normal cabins, make them work the same way. Only if markers never make containers anywhere, keep crates, but move them to free floor, on the floor's real height, where the player can reach them, with no furniture, wall or doorway overlap (test against the model's furniture boxes).
3. Saves: nothing else changes its id, position or loot. No opened-crate id is reused for something else.
4. Check the cabin's two zombies and the player can walk in through the door (the yard props and the cabin's height above the ground don't block it), and that the raised floor isn't below the ground at any corner.

## B. Grass through the floor
`rotland/src/ground_detail.rs` skips tufts in towns, New Halden, roads and water, but has no check for POI buildings.
1. Prove it with a picture of a NORMAL cabin or house far from the lake, from the inside, before the fix. Say whether it is an old fault everywhere or only on the island.
2. Fix it for every building that has this fault: no tufts inside the building's floor outline (its real outline, rotated with its yaw, not the whole yard: grass outside stays as it is). It must be cheap: do it once per chunk or cell when the tufts are made, never per frame, and reuse the POI list the chunk already has if there is one. Measure the time it adds.
3. Tests: no tuft inside the outline of a rotated building; a tuft just outside it stays; tufts far from buildings are exactly the same as before.

## Pictures (look at all of them)
Inside the island cabin before and after (the same camera; use daytime, or a flashlight if there is a flag), a normal cabin inside before and after, and the island from outside (grass still grows right up to the walls). Show each loot place or its search prompt.

## Done when
`tools/gate.sh --task tasks/R50-12-cabin-inside.md --base r50` ends `GATE: PASS`, the proofs are in Worker notes, and the pictures are right.

## Worker notes
