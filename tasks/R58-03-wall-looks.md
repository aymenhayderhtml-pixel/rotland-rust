# R58-03: wall looks (whole, damaged, breached) and the red smoke prop

Wave 1. Read first: `tasks/R58-common.md` (design 5 and 6), `world/src/camp_layout/walls.rs` (whole), `world/src/camp_layout/mod.rs` (whole), `world/src/camp_layout/types.rs` (struct, defaults, serde pattern), `world/src/camp_layout/tests.rs:1-40` and `:143-230` (`camp_layout_nothing_overlaps`, the `existing` boxes), `data/camp_layout.json`, `world/src/lib.rs:38-42`, `tools/blender/buildings/camp_wall_wood.py`, `camp_wall_metal.py`, `camp_wall_concrete.py`, `tools/blender/towers/rooftop_camp.py:60-95` (barrel + green plume), `tools/blender/kit.py`, `tools/blender/palette.py` (reds: `car_red`, `red_paint`, `leaf_red`, `shirt_red`, `rust_dark`).

Test: wall_look

Files: world/src/camp_layout/types.rs, world/src/camp_layout/walls.rs, world/src/camp_layout/mod.rs, world/src/camp_layout/night_tests.rs, data/camp_layout.json, tools/blender/buildings/camp_wall_wood_damaged.py, tools/blender/buildings/camp_wall_metal_damaged.py, tools/blender/buildings/camp_wall_concrete_damaged.py, tools/blender/buildings/camp_red_smoke.py, assets/models/buildings/camp_wall_wood_damaged.glb, assets/models/buildings/camp_wall_metal_damaged.glb, assets/models/buildings/camp_wall_concrete_damaged.glb, assets/models/buildings/camp_red_smoke.glb, tasks/R58-03-wall-looks.md

## Goal
The prop list shows the wall's health (3 looks) and the siege warning smoke. Same prop list = same colliders (a missing section has no collider, so the breach is a real gap).

## Do
1. Blender (copy the matching whole-wall script, keep `CATEGORY` "buildings", the SAME `BUDGET`, the SAME `k.collider` boxes; run each with `flock /tmp/rotland-blender.lock blender -b --python tools/blender/buildings/<name>.py`; look at every preview in `assets/models/_previews/`):
   - `camp_wall_wood_damaged`: 3 logs missing (a gap, not at the ends), 4 logs snapped short with splintered tops, 2 fallen logs lying at the outside foot, one rail hanging loose at an angle, dark scorch patches (`rock_dark`), claw-mark scratches.
   - `camp_wall_metal_damaged`: 2 sheets bent outward or torn half off, a hole with jagged edges, one post leaning, barbed wire hanging down, more rust (`rust_dark`), a dropped sheet on the ground.
   - `camp_wall_concrete_damaged`: cracked blocks, 2 blocks knocked out (hole at mid height), rubble chunks at the foot, more exposed bent rebar, scorch.
   - Damaged = still standing and solid (same colliders as the whole wall). Detailed, dirty, many small parts, never plain boxes.
   - `camp_red_smoke` (budget 1200, NO collider): rusty barrel like `build_green_smoke_barrel` with a red stain, plus a tall plume of about 10 lumpy puffs rising to about 8 m and drifting a little to one side (`common.make_icosphere`, colours `car_red`, `red_paint`, `leaf_red`, `shirt_red`). Origin at the barrel base centre. Must be seen over a 3.2 m wall.
2. `types.rs`:
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub enum WallLook { #[default] Whole, Damaged, Breached }` with `pub fn from_hp(hp: f32, max: f32, damaged_below: f32) -> Self`: max <= 0 -> Whole; hp <= 0 -> Breached; hp / max < damaged_below -> Damaged; else Whole.
   - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub struct CampNightLook { pub wall: WallLook, pub red_smoke: bool }`.
   - New `CampLayoutConfigData` fields with serde defaults (pattern of `floodlight_corners`): `damaged_section_every: usize` = 2 (key `damagedSectionEvery`), `breach_gap_coords: Vec<f32>` = [-6.0, 6.0] (`breachGapCoords`), `red_smoke_offset: [f32; 2]` = [4.5, -13.0] (`redSmokeOffset`). Add to `Default` and to `data/camp_layout.json`; each default const tagged `// data: camp_layout.json <key>`.
3. `walls.rs`: `place_wall_ring(site, wall_level, cfg, out)` becomes a thin call to new `pub(crate) fn place_wall_ring_look(site, wall_level, look: WallLook, cfg, out)`. Count every wall section in ring order with `k` from 0. Damaged: section uses `format!("{wall_model}_damaged")` when `k % damaged_section_every.max(1) == 1`. Breached: every section damaged, and on the NORTH side a section is skipped when its `coord` is within 0.01 of a value in `breach_gap_coords`. The gate is always placed (unchanged).
4. `mod.rs`: `pub use types::{CampNightLook, WallLook};` and new `pub fn camp_upgrade_props_night(site: &SettlementSite, levels: CampLevels, look: CampNightLook, cfg: &CampLayoutConfigData) -> Vec<PropInstance>`: walls with `look.wall`, buildings as today, then when `look.red_smoke` one `PropInstance::new("camp_red_smoke", site.center + site.local(off[0], 0.0, off[1]), site.yaw, 1.0)` (also at walls level 0). `camp_upgrade_props_with_config` = `camp_upgrade_props_night(.., CampNightLook::default(), cfg)` (same output as today). Add `#[cfg(test)] mod night_tests;`.

## Tests (`world/src/camp_layout/night_tests.rs`, all `wall_look_*`)
`from_hp` cases (500/500 Whole, 240/500 Damaged, 0/500 Breached, 0/0 Whole); default look gives exactly today's props (compare with a ring built by `camp_upgrade_props_with_config`); Damaged at each tier 1-3: half the sections (by the `k % 2 == 1` rule) use `<tier>_damaged`, the gate stays; Breached: no whole section left, north side has 2 fewer sections, none at x = -6 or +6, gate still there; walls level 0 + Breached gives no wall props; red smoke placed once at the offset (local) when on, never when off; red smoke box (half 0.6 m) does not overlap the `existing` boxes of `camp_layout_nothing_overlaps` (copy the list) nor any prop at max levels; old JSON without the 3 new keys loads the defaults; the model name list at max level + Damaged includes the 3 damaged names and `camp_red_smoke`.

## Bake and check (you do this)
After the 4 Blender runs: `flock /tmp/rotland-heavy.lock cargo run --release -p baker` (pack is gitignored, do not commit it). Commit the 4 scripts AND the 4 `.glb` files.

## Do not
- Shared line (lead adds at merge; add for the gate, revert, list in Worker notes): `world/src/lib.rs` add `camp_upgrade_props_night, CampNightLook, WallLook` to the `pub use camp_layout::{...}` list.
- Do not change the whole-wall scripts, `buildings.rs`, `rotland/`, `game_camp/`. No light sources, no sounds.

## Worker notes
(fill: model budgets/tris, preview paths looked at, new keys, shared line, test names, open questions)
