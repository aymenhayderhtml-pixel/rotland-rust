# ANIMALS-2: rebuild every animal except horse_bay to horse quality

Owner QA failed the first pass: models look like boxes on straight vertical sticks. `horse_bay` is the bar.
Blender only (no cargo/game). Never git add/commit. Builds: `flock /tmp/rotland-heavy.lock blender -b --python <script>`.

## How the horse does it (copy this method)
Read first, in this order: `tools/blender/animals/horse_mesh_loft.py` (`_loft`, `_symmetric_loft`),
`horse_mesh_legs.py` (`_make_leg_parts`, `_make_hoof`), `horse_mesh_torso.py` (`_torso_profile`, `_station`,
`_make_torso_and_tail`), `horse_mesh_head.py`, `horse_mesh.py` (`build_mesh`, skinning). Import and reuse
`horse_mesh_loft` helpers directly; do not copy-paste them. Flat shading, faceted low-poly, horse-like density.

## Mandatory geometry rules (all quadrupeds)
1. No straight stilt legs. Never one vertical cylinder/box per leg. Each leg = angled lofted segments:
   front: angled shoulder/upper arm -> knee -> tapered lower leg -> paw/hoof;
   hind: sloped thigh/haunch -> backward-angled hock -> tapered lower leg -> paw/hoof.
   Legs bend at rest; the leg bones in the rig must follow the same bent line (move bone heads/tails, keep names).
2. Torso = one lofted mesh with many stations: chest/ribcage, tucked waist/flank, sloped croup, shoulder blades.
   No stacked ellipsoids/boxes.
3. Neck lofts smoothly out of the withers into a sculpted head that tapers to the muzzle/snout. No floating boxes.
4. Same flat-shaded faceted look and scale sense as horse_bay.
Keep bone NAMES and clip names per `docs/ANIMAL_CONTRACT.md` so game animation still works.
Check each rest preview with Read (side AND 3/4). Max 4 fix rounds per animal.

### ANIMALS-2-W
Files: tools/blender/animals/wild_*.py, build_wild.py (new wild_*.py files ok, ~300 lines each).
Animals: deer, deer_buck, boar, bear, wolf, fox, cougar. Build: `build_wild.py -- deer deer_buck boar bear wolf fox cougar`.
Never build rabbit with this script.
- deer/deer_buck: slender bent cervid legs, distinct hocks and fetlocks; narrow chest, tucked belly; wedge head,
  big ears; buck antlers branch naturally out of the skull top.
- boar: NO spine spikes; a low subtle dorsal bristle ridge. Heavy hunched front shoulder sloping to narrower
  hindquarters, long distinct snout with small curved tusks, short angled legs.
- bear: massive shoulder hump, thick angled legs, big paws, short snout, round ears.
- wolf/fox: canine build (deep chest, tucked waist, angled hocks, pointed muzzle, bushy curved tail); fox small,
  orange, white chest + tail tip, black socks.
- cougar: long low cat body, thick long curved tail, small round head, padded paws.

### ANIMALS-2-D
Files: tools/blender/animals/build_dog.py, dog_*.py, new tools/blender/animals/contact_sheet.py.
Animals: dog_tan, dog_dark: deep chest, tucked waist, angled hind hocks, defined muzzle and ears, naturally curved tail.
Also write contact_sheet.py (FIRST, before the dogs): args `-- <out.png> <name> <name> ...`; imports
assets/models/animals/<name>.glb at rest pose; renders a two-row close-up sheet: row 1 side profile, row 2 3/4 view,
one column per animal, each cell framed tight on that animal (own camera per cell, orthographic, rendered then
pasted into one image), name label under each column, light grey background, sun + fill light, Eevee (Workbench
fallback). Cell ~600x450. Test it on horse_bay deer.

### ANIMALS-2-L
Files: tools/blender/hq/livestock*.py, tools/blender/life/crows.py (+ new tools/blender/life/crow_*.py).
- goat: rebuild from scratch (lofted like the horse): lean torso, sloped rump, distinct neck, swept-back curved
  horns, small beard, articulated bent hooved legs.
- rabbit: distinct haunches, crouched front paws, long angled ears; not a blob.
- chicken and crow_perched (+ the crow peck/fly frames, same style): clear wing folds, tail feathers, beaks,
  proper perched feet and legs (thigh, shank, toes).
Origin at feet, +Y forward, as now (the game animates them).

## Final check (Claude)
`contact_sheet.py -- assets/models/_previews/animals_sheet_<group>.png ...` in groups of ~5.
