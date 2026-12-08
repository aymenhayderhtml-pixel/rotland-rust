# PLAN_MINE: the mineral mine (owner request 2026-12-08)

Owner: one new place, a **mineral mine** inside a mountain. Medium size (~15 min to explore). You mine minerals
inside and sell them at a **shop at the entrance** when you come out. It is a "subspace": while inside, nothing
outside is drawn and the whole budget goes to the mine. **Max detail; the limit is average FPS above 20**
(target ~25 on a cool machine, measured with `tools/fps5.sh --scenes mine`).

## How it works
- The mine is real geometry under a real mountain (no teleport). The entrance is a building + shop on a flat pad
  at the mountain foot; a ramp goes down through a hole in the ground (same hole system as the subway).
- The ramp **bends** (~100 degrees). Past the bend you cannot see outside, so the game switches to **inside mode**:
  no terrain, grass, trees, sky, clouds, water, skyline or sun shadows are drawn; dark underground lighting (like
  the subway), mine lamps and the flashlight. The outside stays loaded in memory, so walking out is instant.
- Outside, the mine costs nothing (only the entrance part is drawn).
- **Cave rock** is made by the game from a 3D shape (tunnels = swept boxes/capsules, halls = ellipsoids, plus rock
  noise), turned into triangles with **surface nets** (`fast-surface-nets` 0.2.1, MIT OR Apache-2.0), then
  optionally subdivided and chiselled. Real overhangs, ledges, faceted low-poly look, baked shading in crevices
  (ambient occlusion in the vertex colours), rock layers by depth, ore-coloured veins.
- Inside mode draws only the cave blocks of nearby, connected parts of the mine that are in view (graph of halls
  and tunnels), so the whole mine can hold far more triangles than one view.
- Mine furniture is a very detailed Blender kit: timber supports, rails and carts, lamps on cables, ladders,
  crates, drill rig, conveyor, ore crystals.

## Layout (medium, ~700 m of passages)
- Entrance ramp: 12% slope, ~60 m, then the bend (switch point), continues down.
- Level 1 (~-25 m): timbered main hall with rails and carts; 3 drifts (4 m wide, 3.5 m high) to ore rooms
  (coal, copper, iron).
- Spiral ramp to level 2 (~-50 m): natural caves, a big crystal cavern (~40 m dome), an underground pool,
  narrow passages (silver, quartz).
- Level 3 (~-75 m): old flooded workings, richest ore (gold, gems).

## Steps (one Haiku helper each, Claude reviews, check + commit + push per step)
- **M1** cave rock generator (pure `world/src/mine/`, `data/mine.json`): layout, 3D shape, surface nets in 16 m
  blocks, colours + baked shading, collider mesh, ore spots, block-to-part graph. Tests.
- **M2** place it: site at a mountain foot, flat pad, ramp + ground holes, entrance building, cave meshes drawn
  and solid (colliders), `--tp=mine` / scenes `mine_entrance`, `mine_inside`.
- **M3** inside mode: switch at the bend, outside not drawn, dark lighting, graph + view culling of cave blocks.
  First FPS numbers.
- **M4** Blender mine kit (high detail) + placement along the layout.
- **M5** mining: pickaxe, ore nodes with hit points, ore items, respawn after days, saved.
- **M6** shop at the entrance: buyer for ores, sells pickaxe + helmet lamp; map marker.
- **M7** zombies in the mine (reuse tunnel zombies). No sounds (owner removed all sounds).
- **M8** detail push to the 20 FPS limit, pictures, play build, owner play-test.

## Results
(filled in per step)
