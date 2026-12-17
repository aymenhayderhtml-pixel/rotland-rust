# Tools

All commands are run from the repo root. Heavy commands use the shared build
folder `/home/aymen/Documents/rotland-rust/target` and `/tmp/rotland-heavy.lock`.

## Index of every tool

Scripts and shell tools:

- `tools/gate.sh` — the one build and check command workers run (see below).
- `tools/sigmap.sh` — writes `docs/sig/<crate>.sig`, a compact map of every crate (one line per public fn/type/const, first doc line kept) plus `docs/sig/INDEX.md`; read a `.sig` before opening `.rs` files. Pure text parsing, about 1 s for the whole workspace.
- `tools/wave_status.sh <wave file> [--build]` — per `### JOB` in a wave file: notes filled yes/no and the changed/untracked files that belong to it (job ID in the path or path named in its notes), then the git status count; `--build` also runs `cargo check --all-targets` under the shared lock and says if it compiled.
- `tools/ai_errors.py` — reads cargo `--message-format=json` lines (or runs a command after `--`) and prints at most 5 short error lines (`file:line:col [CODE] message | source`), warnings only when there are no errors; `tools/gate.sh` uses it for clippy output. Clean run: `OK: 0 errors`.
- `tools/lead_packet.sh [wave file]` — one compact (< 120 lines) review packet after a wave: diff stat, files per crate, sigmap + `docs/sig` diff, risky added lines, `data/*.json` parse, last gate report; plus two cheat detectors: TEST-TAMPER (removed lines in tests or with `#[test]`/`assert`) and SCOPE (changed files not in any job's `Files:` line). No cargo build.
- `tools/shrink_shot.py in.png out.png [maxw]` or `--sheet a.png b.png ... -o sheet.png` — shrinks screenshots to max width 960 (Pillow) or packs up to 6 into one grid picture; PNG/JPEG follows the output name.
- `tools/gate_checks.py` — the scope, number-source and unused-code checks that `gate.sh` runs.
- `python3 -I tools/gen_codemap.py` — writes `docs/CODEMAP.md` from the crates and `tools/codemap/header.md`; `--check` says if the map is stale (exit 0 either way); `--selftest` runs its checks.
- `tools/pic_sheet.py OUT.jpg <pics or folders> [--cols N --width W]` — packs many screenshots into one small sheet (look at one image instead of many).
- `tools/merge_wave.sh merge <round> <branches> | check | clean <branches>` — merges helper branches, runs tests + clippy (retries a stale build once), removes their worktrees.
- `tools/claim_target.sh` — old shared-build-folder wiper, now used only by `build_speed.sh` (the gate no longer needs it: every checkout has its own target/).
- `tools/seed_target.sh` — run in a new worktree: fills its own target/ with main's built third-party crates as hard links (seconds, no extra disk). The gate runs it automatically.
- `tools/owner_fps.sh` — the owner's end-of-round FPS check (close everything, run it): 3 city runs, average, logged in `docs/OWNER_FPS.md`.
- `tools/gate.sh --quick` — fast check while fixing (clippy + the task's `Test:` tests), ends `QUICK: PASS`; the final run must be the full gate.
- `tools/gate.sh --wave` — wave fixer run: like `--quick`, but the scope check is skipped (many helpers share the checkout) and with no test filter it runs the whole suite instead of skipping tests; ends `WAVE: PASS`. Still run the full gate once before committing.
- `tools/rotscript.sh [names...]` — recorded rotctl test scripts (`tests/rot/*.rot`), each on a fresh hidden game; see "Recorded test scripts" at the end.
- `tools/build_speed.sh` — times a small change's incremental build, tests and clippy.
- `tools/perf_scenes.sh` — speed benchmark on scene files (R71): runs `data/scenes/<name>.json` at 1080p for `--seconds` (default 30), prints a table; `--json <file>` also writes avg FPS, p99 ms, draw calls and pass/fail (floor in `data/scene_bench.json`). Sets: `--set stress` (the 4 stress scenes), `--set metro --seconds 20 --bin target/play/rotland` still works (used by `owner_fps.sh`).
- V10 P7: `data/scenes/bench_v10_engine.json` is the 60 s flythrough (forest, city, 100-zombie horde, mine, 15 s each). Its `bench_v10.stats.json` holds avg FPS, 1% low and frame ms per section; the pure logic is `rotland/src/bench_v10.rs`. Run: `tools/hidden.sh target/release/rotland --scene=data/scenes/bench_v10_engine.json --save-dir=<scratch> --out=<folder> --seconds=120 --no-picture` (give 120 s: loading eats time; the run quits itself at 60 s of game time) and read the `BENCH_V10 forest=.. city=.. horde=.. mine=.. avg=.. PASS` line. First result 2026-12-11: 39 / 33 / 33 / 61, avg 41.6.
- Colour look (R74): `data/post_look.json` picks the tone curve (`curve`: `agx`, `aces`, `filmic`), exposures, glow (`glow`) and the edge filter (`fxaa`). Glow is off on the Low preset (`data/graphics_presets.json`); smooth edges is a Video setting. Data changes apply on the next start (the post shader itself is still reloaded by F6). Look sheets: `python3 -I tools/pic_sheet.py OUT.jpg <pictures>`; curves are compared by editing `curve` and rendering the scene again.
- R79 CPU split: every benchmark stats file (`<scene>.stats.json`) has `cpuPhaseMsAvg` (CPU ms per frame for each named phase, e.g. "zombie AI", "zombie moves", "physics", "render submit"). `tools/perf_scenes.sh --set crowds` runs `crowd100` and `crowd200` (standing crowd, `--god-mode`); `--god-mode` is a plain flag for any run that must keep the player alive. GPU times (`gpuPassMs`) are in these files only when built with `--features engine/gpu-profiler` (works on the Intel laptop).
- R79 F1 views from the command line: `--f1-view=influence` (or `flow`, `colliders`, `lod`, `herd_routes`, `tactics`) switches a zombie F1 view on for a picture, e.g. `target/release/rotland --scene=data/scenes/zombies100.json --save-dir=<scratch> --out=<folder> --f1-view=influence --frames=300 --fixed-dt=0.0333333 --shot=<folder>/influence.png --shot-frame=300`.
- R83 horde tactics scene: `data/scenes/siege_tactics.json` (`setup.siege_focus`, `setup.siege_mode: "flank_and_pile"`), `--f1-view=tactics` shows attacker target walls, flanking waypoints, weakest wall, and pile spots; stats JSON includes `siegeAttackersBySide` and prints `SIEGE SPLIT ...`.
- R84 breaching scene: `data/scenes/breach.json` (`setup.breach`: `part` wall_window/wall_door/barricade, `pushers`, `boards` 0-3, `hpFrac`). One window 3 m in front of the player with a crowd pressing on it from outside; `target/release/rotland --scene=data/scenes/breach.json --save-dir=<scratch> --out=<folder>` prints `BREACH <part> broken at N s with M pushers` and writes `breachBroken` in the stats JSON. F1 'Object health' (`ui.dev_panel.object_health`, off by default) lists doors, windows and barricades near the player. Tuning numbers: `data/breaching.json`.
- `tools/golden_check.sh` — renders the 5 golden scenes (camp, forest, city, night, zombie_fight) into `/tmp/r71/golden-new` and compares them with `tests/golden/*.png` (limits in `data/golden_check.json`, includes the green-ground check); exit 0 when all pass. `--update` copies the new pictures over the golden ones (after a planned look change). Uses `target/release/rotland`; build it first. Do not wrap it in flock.
- `tools/model_sheets.sh [--out <folder>] [--group <name>]` — R72: picture sheets of every model group in `assets/models/` (4 angles, triangle count, height in metres, red dot at the origin). Blender runs one group per process under the shared lock (about 0.5 s per model). Default output `/tmp/r72/model-sheets` (not committed). Helpers: `tools/blender/model_sheet.py` (Blender side), `tools/model_sheet.py` (packs the pictures into sheets).
- Bug snapshot (R72): press F10 in the game (listed in the F1 panel). It writes `<save folder>/snapshots/<UTC time>/` with `picture.png`, `state.json` (scene, FPS, position, yaw, hour, sim seconds, slot), `events.txt` (last 10 s of log lines) and `save.json` (copy of the active slot). Headless: `target/release/rotland --scene=data/scenes/bug_snapshot.json --save-dir=<scratch> --out=<folder>` (the scene asks for a snapshot at 2 s). `report-issue` reads the newest folder.
- Scene `setup` (R72): the named fields in a scene file's `setup` object (biome, town, metro, boat, horse, hit_feel, broken_loop, camp_pose, camp_night, spawn_zombie, gunsmith, wear, mods, storage, job_tab, graphics, autowalk, flashlight, start_at, camp_levels, bug_snapshot_after_s, ...). Values are checked when the file is read; the list is in `rotland/src/scene/setup.rs`. Old `--biome=`-style command-line flags are gone (removed in R72).
- R88 weather over days and wet world: storm fronts in `data/weather_fronts.json` (same seed, same days; calm for the first two days); wetness, puddles and footprints in `data/wetness.json` and `data/footprints.json`; wind carry for smell and sound in `data/wind_carry.json`. Scenes: `rain_camp` (rain, puddles), `storm`, `snow_footprints`, `mud_footprints`, `dry_after_rain` (`setup.wetness` 0-1 sets the start wetness; `weather` forces a kind for the picture). Pictures: `target/release/rotland --scene=data/scenes/rain_camp.json --save-dir=<scratch> --out=<folder>`.
- One scene run (R71): `target/release/rotland --scene=data/scenes/forest.json --save-dir=/tmp/r71-saves --out=/tmp/r71/forest` writes `forest.png` (if the scene has a picture) and `forest.stats.json`. Add `--no-picture --seconds=30` for a timed speed run. `--save-dir` must be a scratch folder.
- `rotland --golden-check --new=<folder> [--golden=tests/golden]` and `rotland --bench-summary=<out.json> --inputs=name=stats.json,...` are the checks behind the two tools above (no window).
- `tools/find_coplanar.py` — finds faces that flicker (z-fight) in a `.glb` model.
- `tools/hidden.sh <command>` — runs a test game on an invisible screen (real graphics card), so its window never pops up over the owner's work. `tools/hidden.sh --stop` closes that screen. `ROTLAND_SHOW=1` shows the window instead. Used by `perf_scenes.sh` and `golden_check.sh`.
- `tools/play_test.sh` — the owner's play test on a copy of the saves (build first: `cargo build --profile play`).
- `tools/audio/synth.py` — makes the old computer-generated sound effects again (sounds were removed from the game; see `assets/audio/PREVIEW.md`).
- `tools/audio/play_all.sh` — plays all those generated sounds one after another, to listen.

Blender model scripts (run with `blender -b --python <file>`; output goes to `assets/models/`). Each model script writes one `.glb` named after the script, in the folder named in its `run_model` call. The batch builders run many of them at once; `build_all.py` does NOT run the four batch builders below, so run each one by hand:

- `tools/blender/build_all.py` — main build: the basic props, all characters, weapons, buildings and item icons. Prints `BUILD OK` or `BUILD FAILED`.
- `tools/blender/build_biome_props.py` — batch for desert, snow, mountain and swamp props plus tree LODs.
- `tools/blender/build_detail_props.py` — batch for biome detail props, town clutter and interior props.
- `tools/blender/build_world_props.py` — batch for world props (trees, ground cover, street clutter).
- `tools/blender/build_r37_models.py` — builds the gunsmith bench, gun shop, 9 weapon attachments and their icons.
- `tools/blender/common.py` — shared helpers for every model (export, triangle budgets, previews). Not run on its own.
- `tools/blender/palette.py` — the colour sheets every model uses. Not run on its own.
- `tools/blender/check_palette.py` — checks the colour sheets (plain `python3`, no Blender needed).
- `tools/blender/check_normals.py` — checks a `.glb` for holes and reversed faces.

Folders under `tools/blender/` (one script per model unless noted):

- `animals/` — `build_dog.py` (dog coats), `build_wild.py` (deer, rabbit, boar); other files are their helpers.
- `building_parts/` — one script per player base part; `build_parts.py` builds them all; `base_preview_room.py` makes the test room.
- `buildings/` — one script per building, plus `_lod1` versions; `build_buildings.py` (town and camp buildings, settlement) and `build_town_buildings.py` (outer-biome towns) run them in batches.
- `characters/` — `build_characters.py` builds the player, zombies and NPCs with their animations; `poses*.py` hold the animation clip tables (`poses.py` is the index).
- `farming/` — `build_farming.py` builds the crops, soil plot, hoe and watering can.
- `gear/` — `backpacks.py` builds the two backpacks worn on the back.
- `icons/` — `render_icons.py` renders every item icon into `assets/icons/`; `item_meshes.py` and `warm_clothes_meshes.py` make the icon shapes; `make_sheet.py` makes the labelled icon sheet.
- `props/` — one script per prop, tree and rock (name = model name, `_lod1`/`_lod2` = simpler versions); `build_lods.py` runs all vegetation LOD scripts; `veg.py` holds shared tree builders.
- `vehicles/` — `build_car.py` builds the 4x4 SUV and its doors, tailgate and wheel; `car_parts.py` holds the shapes.
- `weapons/` — one script per weapon; `build_weapons.py` builds them all; `attachments.py` builds the 9 attachments; `parts.py` holds shared gun and blade parts.

The remaining `.py` files in these folders are helpers that the scripts above import.

## Build & performance scripts

- `cargo build --profile play` — fast incremental play build (`target/play/rotland`), recommended for daily playtesting.
- `cargo build --profile dist` — full LTO shipping/benchmark build (`target/dist/rotland`).
- `tools/build_speed.sh [--release] [--out <file>]` — measures 1-line incremental build, test, clippy, and release/play build times.
- `tools/perf_scenes.sh [--bin <path>] [--seconds <n>] [--out <file>] [--scale <f>] [--set <default|biomes|metro|island|river|plains|ride|danger|horde20|cars|camp_max|siege|crowds|all>]` — benchmarks scenes and prints avg FPS, 1% low, worst frame ms, and draw calls. `default` runs the original 5 (`camp`, `forest`, `city`, `night`, `zombies`), `biomes` runs the 4 outer biomes (`desert`, `snow`, `swamp`, `mountains`), and `all` runs all 9. `island` runs `lake` (the island beach looking over the lake, `--boat=motorwreck`) and `island` (the island cabin, `--boat=island`); `river` runs `river` (seated in the river boat, `--boat=riverrow`). `plains` runs `plains` (a real wild horse herd in view, 25 m off, `--horse=herd --hour=12`; R51-07, the owner's FPS check for the horse). `ride` runs `ride` (the player riding the tamed horse, `--horse=ride --hour=12`; R52-09, the same scene as the ride run; the average must be at least 20 FPS). `danger` runs `danger` (`--horse=danger --hour=12`; R53-10, the horse and two zombies on the plains). `horde20` runs `horde20` (`--hit-feel=horde20 --hour=12`; R55-07, 20-zombie melee fight on open plains). `cars` runs `cars` (`--broken-loops=cars --hour=12`; R56-07, the parked car beside the gas station: the changed scene for R56). `camp_max` runs `camp_max` (`--camp-levels=max --hour=12`; R57-06, the camp with every upgrade at max: the changed scene for R57). `siege` runs `siege` (`--camp-levels=1,0,0,0,0 --camp-night=siege_view --hour=21 --camp-pose=overview`; R58-08, a camp siege at night with attackers at the walls).

## World & biome tools

- `cargo run --release -p world --example worldmap -- --seed=42 --size=12000 --px=1200 --out=/tmp/worldmap.png` — renders a top-down biome + hillshade PNG centred on the camp (with the `core_radius` circle, tier rings, and camp dot) and prints each biome's area share to stdout.
- `--biome=<key>` (`plains`, `forest`, `desert`, `snow`, `swamp`, `mountains`) — teleports the player on startup into that biome (outer biomes: `core_radius + blend_band + 300 m` along the sector centre angle, facing outward; `plains`/`forest`: nearest core point):
  `flock /tmp/rotland-heavy.lock target/release/rotland --save-dir=/tmp/scratch --shot=/tmp/desert.png --biome=desert --frames=30`
- `--town=<key>` (`dusthollow`, `frostmere`, `blackwater`, `ridgeback`) — teleports the player 25 m from that town's centre along its street, facing the town.
- `--metro=<spot>` (`edge`, `core`, `highway`, `town_view`, `top`) — teleports into New Halden: `edge` 10 m inside the first avenue entrance looking in, `core` the city centre along the nearest avenue, `highway` beside the jam looking at the skyline, `town_view` 25 m from the highway's town looking at the city, `top` 120 m above the Core looking down 60 degrees (the camera is set on the rig's spring, so it hangs about 70 m off the Core toward the highway).
- `--metro=lobby` — teleports inside the ground-floor lobby of the tower nearest the Core centre, facing its street door.
- `--metro=landmark` — teleports onto the nearest avenue ~60 m from the tallest landmark tower, looking up at its crown.
- `--metro=<fallen|leaning|burnt|carwall|camp>` — teleports to the fallen tower section, leaning tower, burnt-out block, first street-end car wall, or first rooftop camp.
- `--metro=herd` — teleports 25 m ahead of an active street herd at hour 10.
- `--metro=crows` / `--metro=crows_up` — teleports 15 m from a body perch with pecking crows, or 6 m away inside the startle radius.
- `--metro=army` — teleports 2 m in front of a Core army cache crate.
- `--metro=night` — teleports to the Core centre at hour 23 (night runners).
- `--metro=hospital` / `--metro=hospital_in` — 35 m in front of the hospital ER canopy / inside the reception hall looking toward the ward.
- `--metro=police` / `--metro=police_in` — front steps of the police station / inside the open office toward the cells.
- `--metro=fire` / `--metro=fire_in` — fire station forecourt facing the bays / inside the bay hall beside the fire truck.
- `--metro=armyline` / `--metro=armyline_top` — 30 m outside the army line barrier / 60 m up pitched down over the whole line.
- `--metro=climb` / `--metro=climb_stairs` / `--metro=climb_floor` / `--metro=climb_roof` — climbable tower lobby facing the open stair door / mid-tower on flight A / first stop-off floor / tallest non-landmark climb roof looking toward landmarks.
- `--metro=roof_planks` / `--metro=fire_escape` / `--metro=radio` — on a roof 4 m back from a plank bridge / street 14 m from a working brick fire escape / mast platform at the radio console.
- `--metro=safehouse` — safe house roof at the travel point, facing the shack sign (unclaimed, hour 10).
- `--metro=safehouse_claimed` — safe house roof edge by the rope ladder deck, claimed with the ladder down (hour 10).
- `--metro=rooftop_camp` — rooftop camp roof, 6 m from the trader stall, facing the tents (hour 10).
- `--metro=rooftop_trader` — beside the rooftop trader, claimed, with the rooftop Shop screen already open (hour 10).
- `--metro=rescue_floor` — first R44 rescue seed on a stop floor, 3 m in from the shaft door, facing the door (hour 10).
- `--metro=safehouse_street` — on the street below the safe house, looking up the rope ladder face (R44 fix pass).
- `--metro=safehouse_edge` — safe house roof edge facing the rope coil; add `--hold-e` to pull the ladder up once.
- `--metro=park` — the wild park, 10 m from the centre on the side away from the pond, looking down at it (hour 12).
- `--metro=park_pond` — 3 m past the pond edge in the wild park, facing the water (hour 12).
- `--metro=stadium` — on the avenue 25 m out from the stadium north gate, facing the gate (hour 12, horde inside).
- `--metro=stadium_in` — on the stadium pitch 15 m from the centre, facing the relief camp (hour 12, horde inside).
- `--metro=stadium_night` — on the avenue 12 m out from the north gate at night, facing the gate (hour 23, horde outside).
- `--travel=safehouse|camp` — after a short delay, fast-travels once (needs a claimed safe house; moves the game hour by `travelHours`).
- `--metro=subway` — on the street at the centre subway kiosk, stairs down in view, the sign and canopy (hour 12, no flashlight).
- `--metro=subway_hall` — inside the centre ticket hall, turnstiles and booth in view (hour 12, flashlight on).
- `--metro=subway_platform` — on the centre platform, the stopped train and the rubble plug at the end (hour 12, flashlight on).
- `--metro=subway_train` — inside the first car of the centre train, facing the door to the platform (hour 12, flashlight on).
- `--metro=subway_dark` — the centre ticket hall at 23:00 with the flashlight off: pitch dark, the one-time "Too dark" hint.
- `--metro=wallback` — the centre ticket hall with the player's back to the far hall wall, camera pulled close (hour 12, flashlight on; with the body hidden the held weapon and backpack are hidden too).
- `--metro=tunnel` — inside the centre-west tunnel, facing the walkway, the bore and the far mouth (hour 12, flashlight on).
- `--metro=tunnel_door` — the tunnel's service door on the far wall, with the room colliders behind it.
- `--metro=tunnel_wreck` — the derailed car, the walkway-side gap and the rubble, from the walk side.
- `--metro=tunnel_dark` — the tunnel at 23:00 with the flashlight off: pitch dark, the "Too dark" hint.
- `--hold-e` — presses [E] once for world actions (since R44; was every frame).
- `--nvg` — starts with night vision goggles on and 2 batteries in the bag.
- `--tower-style=<brick|stone|glass|slab|deco>` (with `--metro=core`) — teleports to the street in front of the nearest tower of that style, facing its facade.
- `--map` — opens the big map hub screen on startup (unless `--gunsmith` or `--metro` UI already took the screen).
- `--trailhead=<n>` — teleports the player 25 m before trailhead `n`, facing outward along the road.
- `--bridge=<n>` — teleports the player onto the deck of the `n`-th road-river bridge crossing, facing along the road.
- `--river=<n>` — teleports the player to a bank point 25 m from river `n`, facing the water.
- `--weather=<kind>` (`clear`, `rain`, `snow`, `sandstorm`, `fog`) — forces that weather at full intensity (`1.0`) from startup with no changes for the whole run (for screenshots, e.g. `--biome=snow --weather=snow`).
- `--spawn-zombie=<kind>`: spawn one zombie of `<kind>` 5 m in front of the player (idle for 3 s, works with `--biome=`), e.g. `--biome=snow --spawn-zombie=frozen`.

## `tools/gate.sh` — the only build command a worker runs

```bash
tools/gate.sh                                  # full check + whole test suite
tools/gate.sh --task tasks/R<N>-01-....md       # also check scope / numbers / unused
tools/gate.sh --test minimap                   # only tests whose name matches
tools/gate.sh --task tasks/V10-W1.md --wave     # wave fixer: skip scope, run all tests if no Test: filter


```

It runs clippy (fails on any warning), then the tests, then the task checks
(only files the task allows, every new game number has a source tag, no unused
public code). It stops at the first failing step and the last line is exactly
`GATE: PASS` or `GATE: FAIL (<step>)`. The test filter comes from `--test`,
else from a `Test:` line in the task file, else the whole suite. With `--task`
it also rewrites the `## Gate report` section at the end of that task file —
never edit it by hand.

`--wave` (the wave fixer) sets the same fast mode as `--quick` but skips only
the scope check (it runs `gate_checks.py` without `--task`, so the number-source
and unused-code checks still run): in a shared checkout other helpers' files
always look out of scope. With no `--test`/`Test:` filter it runs the whole test
suite (the simplest robust choice; per-crate test runs are not allowed in this
repo). It ends `WAVE: PASS`; run the plain full gate once before committing.

## `tools/gate_checks.py` — the three checks on their own

```bash
python3 -I tools/gate_checks.py --base main --task tasks/R<N>-01-....md
python3 -I tools/gate_checks.py --selftest     # quick self-test, no repo needed


```

Needs a source tag on the same line (or the line above) for each new number in
`game/src`, `world/src`, `humanoid/src`:

* `// godot: <file>.cs:<line>` — the number is really in that Godot file.
* `// data: <file>.json <key>` — the key is really in `data/<file>.json`.
* `// new: DECISIONS <date>` — `docs/DECISIONS.md` has a row with that date.
* `// moved: <path>` — the number was moved from that file and exists in `<base>:<path>`.

## Short output helpers (`ai_errors`, `lead_packet`, `shrink_shot`)

```bash
tools/cargo.sh check --message-format=json 2>&1 | python3 -I tools/ai_errors.py
python3 -I tools/ai_errors.py -- cargo check --message-format=json   # runs it for you
tools/lead_packet.sh tasks/V10-W1.md       # packet + TEST-TAMPER + SCOPE
python3 -I tools/shrink_shot.py shot.png small.png        # max width 960
python3 -I tools/shrink_shot.py shot.png small.png 640    # own max width
python3 -I tools/shrink_shot.py --sheet a.png b.png c.png -o sheet.png
```

- `ai_errors.py` keeps only real JSON diagnostics: max 5 lines, max 3 errors per
  file (cascades are dropped), duplicates removed; warnings show only when there
  are no errors. Add `--` to run a command instead of reading stdin.
- `lead_packet.sh` prints the diff stat tail, changed files per crate,
  `tools/sigmap.sh` + the `docs/sig` diff, added lines with
  `unwrap(`/`expect(`/`panic!`/`todo!`/`unsafe` (max 20), a parse check of every
  `data/*.json`, and the last lines of the newest `## Gate report`. With a wave
  file, SCOPE lists changed/untracked files that match no job's `Files:` line
  (`**`, `*`, `<id>` and `{a,b}` work; `docs/sig/` is ignored).
- `shrink_shot.py` downscales with Pillow (never upscales): `.png` stays PNG,
  `.jpg`/`.jpeg` becomes JPEG. The sheet is a simple grid.

## Animation screenshot flags (used with `--shot=<png>`)

Always pass `--save-dir=/tmp/...` so real saves stay untouched:

* `--pose=<clip>[@<seconds>]` — freezes the player on that clip at `<seconds>` (default: clip midpoint). Upper-body clips layer over idle legs; full-body clips override the whole body:
`flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/scratch --shot=/tmp/pose.png --pose=melee_2h_b@0.35`
* `--weapon=<id>` — equips a weapon in the player's hand at startup (`bat`, `axe`, `pistol`, `rifle`, `none`...):
`flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/scratch --shot=/tmp/bat.png --weapon=bat --pose=block_2h`
* `--cam-yaw=<degrees>` — orbits the third-person camera around the player (`0` = behind, `90` = right side, `180` = front):
`flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/scratch --shot=/tmp/front.png --pose=eat --cam-yaw=180`
* `--block` — holds melee block (right mouse held):
`flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/scratch --shot=/tmp/block.png --weapon=bat --block --cam-yaw=90`
* `--sprint` (with `--autowalk`) — sprints forward:
`flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/scratch --shot=/tmp/sprint.png --autowalk --sprint --cam-yaw=90`

## Downed, revive & rescue screenshot flags (used with `--shot=<png>`)

* `--down-at=<seconds>` — deals a lethal hit through the zombie-bite downed path at `<seconds>` so the player enters the knocked-down crawl state:
`flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/scratch --shot=/tmp/down.png --down-at=1 --frames=120 --cam-yaw=90`
* `--team=<n>` — adds `<n>` free rescued-style teammates (`Follow` order) next to the player at startup (with `--down-at`, one walks over and revives):
`flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/scratch --shot=/tmp/revive.png --team=1 --down-at=1 --frames=180 --cam-yaw=90`
* `--tp-rescue` — teleports the player `6 m` from the nearest unrescued survivor spot, facing it, so the survivor and `[E] Rescue` prompt are visible:
`flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/scratch --shot=/tmp/rescue.png --tp-rescue --frames=30`
* `--hold-e` — holds the interact key (`E`) the whole run (e.g. for self-revive with `--give=bandage`):
`flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/scratch --shot=/tmp/self_revive.png --give=bandage --down-at=1 --hold-e --frames=180 --cam-yaw=90`

## Horse flags (R51, `--horse=<spot>`)

Each spot teleports the player to a plains spot and sets up a picture or a scripted run. Use with `--save-dir=<scratch>`; add `--shot=<png>` for a picture. Names come from `HORSE_FLAG_NAMES` (`rotland/src/app/test_flags/horse.rs`).

- `--horse=herd` — 25 m from the nearest real wild herd (the F1 "Wild herd" button goes to the same place).
- `--horse=coats` — the four coats in a line, side on.
- `--horse=clips` — eight horses in a row, one per clip (`idle`, `graze`, `walk`, `trot`, `gallop`, `rear`, `hurt`, `die`), four coats used twice. The one-shot clips (`rear`, `hurt`, `die`) play once and hold their last frame.
- `--horse=approach` — crouched, 10 m from a real horse (prompts and trust bar).
- `--horse=feed` — crouched 2 m from a real horse, with apples.
- `--horse=follow` / `--horse=stay` — a tamed test horse beside the player, following or staying.
- `--horse=tame` — scripted real-input run: approach crouched, feed 3 times, the horse is tamed, the player walks away and the horse must follow. Prints `horse tame: ...` and `horse tame: PASS` or `FAIL: <reason>`. Pass rule: 60-120 s, 3 feeds, trust 100, the horse follows 15 m.
- `--horse=home --camp-levels=1,0,0,0` — scripted real-input walk through the camp gate with a tamed horse. Prints `horse home: ...` and `horse home: PASS` or `FAIL`.
- `--horse=scare --seconds=200` — scripted real-input sprint at a real herd, then the player stops. Prints one stats line `horse scare: horses=.. reared=.. fled=.. calm_after_stop_s=.. longest_m=.. max_step_m=.. min_spacing_m=.. blocked=..` and `horse scare: PASS` or `horse scare: FAIL: <reason>`. Pass rules: every living horse fled, nobody fleeing 10 s after the stop, no horse further than 100 m, no step over 9 m/s x dt x 1.1, horses at least 2.4 m apart, none in water or a building.
- `--horse=danger` (R53) — a waiting tamed horse on the plains, two zombies 8 m from it on either side, the player 14 m back (outside camp).
- `--horse=hurt` (R53) — the same horse badly hurt (`--horse-hp=<0-100>`, default 25), fleeing. `--horse=dead` — the same horse dead, its body on the ground, the player 2 m away.
- `--horse=fight` (R53) — the player riding the saddled horse with a weapon drawn (`--horse-weapon=pistol|knife|bat|spear`, default pistol; spear shows the two-handed refusal). The `--horse-hp` and `--horse-weapon` flags need `--horse`.
- `--horse=ride|mount|gaits|solid|care` (R52) — `ride` is the scripted real-input ride run (play build, prints `horse ride: ...` and `horse ride: PASS` or `FAIL`); `mount` a saddled horse ready to mount; `gaits` a ridden horse at each gait; `solid` a ridden horse next to a tree, fence and car (the solids check); `care` a horse with its care bar (fed, name, saddle) on show.
- `--horse-gait=idle|walk|trot|gallop` — the gait a `--horse=ride` or `--horse=gaits` picture uses.
- `--horse-cam=side|front|back` — the camera side for a horse picture (default is the chase view behind the horse).


## Camp upgrade test flags (R57, used with `--shot=<png>`)

* `--camp-levels=max` — every camp upgrade at its top level (walls 3, guards 3, workshop 3, traders 4, gunsmith 3, from `data/camp_upgrades.json`). Also accepts `W,G,K,T[,S]` numbers. Parsed in `rotland/src/camp_upgrade_view.rs`.
* `--camp-pose=north|east|south|west|inside|overview` — moves the camera to a fixed spot for the camp pictures (four sides outside the wall, inside the ring, or a high overview). The HUD shows the label `Camp pose <side>, levels W<w> G<g> K<k> T<t> S<s>` (K = workshop, S = gunsmith), so a picture can be checked against its levels. Parsed in `rotland/src/app/test_flags/camp_pose.rs`.
* Close-ups (R57-07): `--camp-pose=stall|stall2|gunsmith|floodlight|tower`. Each stands 7 m from one part, facing it (positions from `data/camp_layout.json`): `stall`, `stall2`, `gunsmith` and `floodlight` on the camp-centre side (inside the wall); `tower` outside the wall, so the buildings inside do not hide it. `stall` = first trader stall, `stall2` = second stall (L4), `gunsmith` = the bench, `floodlight` = the last floodlight mast (corner 2, aims at the lamps; the glass faces the camp centre, so the night glow shows from this spot), `tower` = the first guard tower of the level (aims at a guard's head on its platform; metal at guards L3, wood at L1-2; no tower at L0 gives no spot). Use with `--camp-levels=max` to see every part. The camera tilts up or down to the part.
* `--camp-night=warn|probe|siege|breach|siege_view` (R58) — camp-night test modes: `warn` shows the red warning smoke and HUD countdown; `probe`, `siege`, and `breach` run scripted night tests that print `camp night: PASS|FAIL` and quit; `siege_view` starts a live siege that keeps running for pictures and FPS.
* `--wall-hp=<0..1>` (R58) — sets the starting camp wall HP as a share of max (`0` = breached, `0.4` = damaged, `1` = whole).
* `--horse-hp-frac=<0..1>` (R59) — sets the tamed horse's health as a share of max (`0.4` = hurt). `--dog-hp-frac=<0..1>` does the same for the dog.
* `--downed-recruit` (R59) — starts with one recruit knocked down, for the revive prompt picture.
* `--camp-pose=stable|kennel` (R59) — first-person look into the horse stable or the dog kennel from 7 m (positions from `data/camp_layout.json`).
* `--pen-run=horse|dog` (R59) — scripted check that the animal goes into its pen at a camp night attack, is not bitten and heals. Prints `pen run: PASS|FAIL` and quits. Use with `--camp-night=probe --hour=21`.

## Job board test flags (R60, used with `--shot=<png>`)

* `--camp-screen=jobs` (same as `bounties`) — opens the Job Board (the old bounty board, now with three tabs: Quick Bounties, Field Contracts, Radio Distress).
* `--job-tab=quick|field|radio` — the tab the board opens on. Parsed in `rotland/src/app/test_flags/job_flags.rs`; applied in `rotland/src/app/startup.rs`.
* `--job-demo` — accepts one demo radio call on start, so the Radio tab and the map pin have something to show (test only). Applied in `rotland/src/app/test_flags/job_apply.rs`.

Examples: `flock /tmp/rotland-heavy.lock target/play/rotland --save-dir=/tmp/r60-saves --shot=/tmp/r60-pics/camp_board_radio.png --camp-screen=bounties --job-tab=radio --job-demo`

## Gunsmith, wear & attachment screenshot flags (used with `--shot=<png>`)

* `--gunsmith=<tab>` — opens the camp gunsmith screen at startup (`buy`, `sell`, `repair`, `upgrade`):
`flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/scratch --shot=/tmp/gunsmith.png --gunsmith=buy --give=scrap_metal:60 --frames=10`
* `--gunsmith-town=<key>` — teleports to that outer town (`dusthollow`, `frostmere`, `blackwater`, `ridgeback`) and opens its gun shop screen:
`flock /tmp/rotland-heavy.lock target/debug/rotland --save-dir=/tmp/scratch --shot=/tmp/town_shop.png --gunsmith-town=dusthollow --frames=10`
* `--give=<item>[:count]` — adds items (comma-separated) into the starting inventory (e.g. `--give=scrap_metal:60,rifle_ammo:30`).
* `--wear=<weapon>:<0..1>` — sets starting condition on `<weapon>` in the bag (adding one if missing, e.g. `--wear=pistol:0.25`).
* `--mods=<weapon>:<id,id>` — fits comma-separated attachments onto `<weapon>` (adding one if missing) and refreshes held stats/models (e.g. `--weapon=rifle --mods=rifle:scope_4x,suppressor`).

## Hit-feel combat screenshot & benchmark flags (`--hit-feel=<pose>`)

Teleports the player to open flat plains well outside camp (`120..1200 m`), equips a test weapon, enables `--autoattack`, and spawns clean zombies (`rotland/src/app/test_flags/hit_feel.rs`):

- `--hit-feel=fight` — equips `bat` and spawns 2 idle showcase walkers close ahead (`1.6 m` and `2.1 m`) for melee hit-pause, white-flash, shake, and ground blood shots.
- `--hit-feel=gun` — equips `pistol` with `36` rounds and spawns 2 idle showcase walkers downrange (`8 m` ahead of camera) for gun white-flash and ground blood shots.
- `--hit-feel=horde20` — equips `bat`, enables god mode, and spawns a `20`-zombie walker ring (`6..16 m`) for the 20-zombie fight picture and `perf_scenes.sh --set horde20` benchmark.
- `--broken-loops=bounty|water|cars|ammo|pins` — R56 test poses for the five loops that were switched on but never reached: `bounty` (camp, 4 wood deliver bounty, wood in the bag), `water` (1 m into the first river bank), `cars` (12 m east of the gas station nearest camp, so a parked car can be seen), `ammo` (pistol with 36 rounds on the plains), `pins` (a death spot 40 m east and a car pin 30 m west, map zoomed in). `--broken-loops-wood=<n>` sets the wood in the bag for the `bounty` pose (default 2). Parsed in `rotland/src/app/test_flags/broken_loops.rs`.

## R70 safety net (crash folder, save backups, checks)

- `target/play/rotland --save-dir=<scratch> --crash-test --seconds=5` — forces one panic on the first frame and writes `<scratch>/crashes/<UTC stamp>/` with `crash.txt`, `backtrace.txt`, `log_tail.txt` and a copy of the newest `slot*.json` (if any). Needs `--save-dir`, or it does nothing. Use a scratch folder only.
- `data/save_backup.json` (`keepCount`, 3) — how many backups `slotN.json.bakK` are kept. A backup is rotated only from a main file that parses; `--load=N` and Continue fall back to the newest good backup and log one line.
- `cargo test shader_check_` — parses and validates every `.wgsl` file in the repo with naga (same rules as the game's GPU code).
- `cargo test data_link_` — checks that every model name is in the pack, no key is written twice in `data/*.json`, every recipe can be made, and item prices are sane.
- `python3 -I tools/gen_codemap.py` — see the index above; regenerate `docs/CODEMAP.md` after any crate or module change.

## R73 additions

- GPU time per pass (dev builds only): `flock /tmp/rotland-heavy.lock cargo build --features gpu-profiler` (add `tracy` to view in Tracy). The F1 panel shows "GPU passes" (last frame and average); the benchmark JSON gets `gpuPassMs` (average ms per pass). Without the feature the panel says so and the JSON has `{}`.
- Free-fly camera: F1 panel, tick "Free-fly camera" (WASD, Space/Ctrl up/down, Shift fast, right mouse turns). "Copy camera to scene file" writes `<save folder>/camera_copy.json`; paste its `setup` part into a scene file (`setup.camera`), which then fixes the camera for that scene.
- Hot reload: press F6 in the game. Checks every `data/*.json` (a broken file is logged; its last good copy stays) and rebuilds the post shader from `engine/src/render/post.wgsl` (a broken shader keeps the old one).
- Model sheets (R73 fix): they now show the palette texture colours (Workbench texture mode).

## R75 additions

- Render scale below 1 (Low 0.6, Medium 0.75) draws the 3D frame small and upscales it in two passes (`engine/src/render/upscale.wgsl`); the HUD is drawn on the window-size image. Sharpness: `data/upscale.json` (`sharpness_stops`, 0 = sharpest). A screenshot at Low now comes out at window size (960x540 at the scene size).
- Stars at night: `data/stars.json` (`sun_fade_start`, `sun_fade_end`, `cloud_hide`, `density`, `chance`, `radius`, `brightness`). Pure logic and tests in `rotland_ui/src/stars.rs`.
- Wind sway for grass, bushes and leaves: `data/wind.json` (`sway_m`, `per_wind_mps_m`, `max_sway_m`, `period_s`, `phase_per_m`, `full_height_m`, `swaying_prefixes`). Pure logic and tests in `rotland_ui/src/wind.rs`. Props sway only when their id starts with a listed prefix (`props/model.rs`, `sways`).
- New night-sky scene: `data/scenes/night_sky.json` (looks up at the sky at 23:00, `camera` pose in `setup`). Use with `target/release/rotland --scene=data/scenes/night_sky.json --save-dir=<scratch> --out=<folder>`.

## R76 additions

- Small lights at night: `data/lamps.json` (`night_fade`, `candidate_radius_m`, `campfire`, `street_lamp`, `burning_car`: range, energy, colour, height, flicker, broken or burning share). Pure logic and tests in `world/src/lamps.rs`; the gatherer is `rotland/src/lamp_view.rs`. Counts per graphics preset: `lampCount` in `data/graphics_presets.json`.
- F1 panel tick "Light radii (R76)": rings for the lights in view.
- Scene flag `--campfires=N` lays N lit campfires on a ring around the player (used by `data/scenes/night_camp.json`, 16 fires).
- The night camp is a golden picture (`tests/golden/night_camp.png`) and a stress benchmark scene (`data/scene_bench.json`).

## R77 (many copies + free props)
- Torch model (one script, under the Blender lock): `flock /tmp/rotland-blender.lock blender -b --factory-startup --python tools/blender/props/torch.py` -> `assets/models/props/torch.glb` + preview.
- Kenney pack (CC0): the 14 files are already in `assets/models/kenney/` (`kenney_*.glb`); to see them: `tools/model_sheets.sh --group kenney --out /tmp/r77/model-sheets`.
- Bake after any `.glb` change: `flock /tmp/rotland-heavy.lock cargo run --release -p baker`.
- Torch lights and places: `data/lamps.json` `torch` (`offsets_m` = places around each lit camp fire).
- Horde basics (R78): `data/scenes/horde_chase.json` is the 20-zombie chase picture (`--scene=data/scenes/horde_chase.json --save-dir=<scratch> --out=<folder>`, writes `horde_chase.png`).
- F1 zombie views (R78, off by default): tick "Zombie body circles", "Zombie flow-field arrows" or "Zombie LOD colours" in the F1 panel. Circles = body radius, arrows = flow field, green = near (thought every frame), orange = far (thought on a timer). Range and grid: `rotland/src/zombies/debug_views.rs`.
- Zombie motion numbers (R78): `data/zombies.json` behaviour `speedVariationMin/Max` (seeded speed scale), `maxAccel`, `maxBrake`, `maxTurnRate`, `crowd*` (crowd push). Director pressure: `data/director.json` `pressure`.
- Wandering mega-herds (R80): numbers and warning text in `data/mega_herds.json`. Scene `data/scenes/mega_herd.json` (`setup.mega_herd: "approaching"`) places the player 42 m ahead of a mega-herd on its outer road (`--scene=data/scenes/mega_herd.json --save-dir=<scratch> --out=<folder>`). F1 checkbox "Mega-herd routes & positions (R80)" or `--f1-view=herd_routes` draws the road graph and active/far herd markers.
- Far zombies (R81): kinematic LOD thresholds and tick strides live in `data/far_zombies.json`. Scene `data/scenes/siege100.json` (`setup.siege_count: 100`) benchmarks a 100-zombie camp night siege arriving from 6 sides (`--scene=data/scenes/siege100.json --save-dir=<scratch> --out=<folder>`). Stats JSON adds `zombiesFar`.
- R85 springs, marks, sparks: scene `data/scenes/shoot_marks.json` (autofire pistol, first person, one walker in front on open ground; flags `--autoattack --first-person`). `target/release/rotland --scene=data/scenes/shoot_marks.json --save-dir=<scratch> --out=<folder>` writes the picture and stats keys `shots`, `bulletHoles` (holes on screen) and `particlesLive`. Tuning: `data/springs.json` (recoil and zombie hit shove), `data/impact_marks.json` (bullet holes: count, life, fade, radius, lift), `data/particles.json` (presets, budgets per graphics preset, `groundNormalMinY`).
- R86 ragdolls: scenes `data/scenes/ragdoll_fall.json` (0.75 s in), `ragdoll_tumble.json` (2 s in), `ragdoll_settled.json` (6 s in): same seed, so the three pictures are one fight at three times. Run one: `target/release/rotland --scene=data/scenes/ragdoll_tumble.json --save-dir=/tmp/r86-saves --out=/tmp/r86/tumble`. Tuning and caps: `data/ragdoll.json` (`ragdollCapByPreset`, `corpseSeconds`, `segments`). The cap and lifetime rules are in `game_core/src/ragdoll/pool.rs`; the physics bodies are in `physics/src/ragdoll.rs`.
- R87 visible wounds: `data/gore.json` holds every number (strong-hit rule, wound cap and fade, limb radii, loose-piece physics, puff preset, armless bite multiplier, limb list). Pictures: `target/release/rotland --scene=data/scenes/gore_shotgun.json --save-dir=<scratch> --out=<folder>` (shotgun: marks, stumps and limbs off; `gore_pistol.json`: marks only; `gore_low.json`: `setup.gore` low, marks only). The stats JSON `game` section has `woundMarks`, `limbsLost` and `looseLimbs`. Settings: Video > Gore (Normal / Low), saved as `gore` in `settings.json`.

## Fire (R89)
- `data/fire.json`: every fire number (cell size, spread, wind, wetness, caps, fuel table, damage, molotov, drawing budgets).
- Fire scenes: `data/scenes/fire_spread_field.json` (early), `fire_spread_later.json` (450 frames), `fire_molotov.json`, `fire_rain.json`, `fire_big.json`. Render one: `flock /tmp/rotland-heavy.lock target/release/rotland --scene=data/scenes/fire_spread_later.json --save-dir=/tmp/r89-saves --out=/tmp/r89/pics`. Counters (`burningCells`, `burntCells`, `firePools`) are in the stats JSON under `game`.
- Scene field `setup.fire` (`offsetM`, `radiusM`, `molotov`) starts a fire next to the player; `run_clock: true` (top level, with `hour`) lets game time pass in a picture, since a scene with `hour` otherwise freezes the clock.

## Path finding (R90)
- `data/navigation.json`: navmesh voxel/tile/agent settings (`tileSizeM`, `cellSizeM`, `agentRadiusM`, budgets, follower/repath/door-open tolerances). Built per 24 m tile on a background thread (`nav-builder`) during live play or time-sliced on `--fixed-dt`.
- F1 overlay: checkbox "Navmesh outline & agent paths (R90)" or `--f1-view=nav` (also accepts `nav_paths` / `paths`) draws boundary outlines, tile links, and active dog/companion/survivor polylines.
- Scenes: `data/scenes/nav_dog_door.json` (`setup.nav_view`, `setup.nav_door_demo`: house + closed door demo with dog & companion outside) and `data/scenes/nav_town.json` (`Frostmere` town with navmesh outline). Render one: `flock /tmp/rotland-heavy.lock target/release/rotland --scene=data/scenes/nav_dog_door.json --save-dir=/tmp/r90-saves --out=/tmp/r90/door`.

## rotctl: text control port (V3.1 C1, `tools/rot.sh`)
The running game listens on 127.0.0.1 only when started with `--ctl` (or `--ctl=<port>`, default 47011). Dev and test
only. `tools/rot.sh <command>` sends one line and prints the reply (about 20 tokens instead of a screenshot).
- `tools/rot.sh start`: runs the play build hidden with `--ctl` and a scratch save folder; waits until `state` answers.
- `tools/rot.sh quit` (or `stop`): closes the game.
- Commands: `state`, `log [n]`, `cam`, `tp <x> <z>`, `tp territory <id>`, `tp town <key>`, `time <hour>`,
  `give <item> [n]`, `spawn zombie [n]`, `ride horse` (teleports to the horse ride spot; no mount yet), `equip <item>`,
  `press <key> [frames]`, `move <fwd|back|left|right> <s>`, `shot [name] [small] [crop x y w h]` (path of a picture in the save folder; `small` = 960 wide, `crop` = one box in window pixels, both can combine; plain `shot` = full size), `quit`, `help`.
- Code: `rotland/src/ctl/` (parse, dispatcher, one file per group). Replies start `OK` or `ERR`.

## Recorded test scripts (V3.1 W10, `tools/rotscript.sh`)

`tests/rot/<name>.rot` is one test step per line. `tools/rotscript.sh [names...]` (default: every script)
starts the play build hidden on its own port (47013) with a fresh scratch save for each script, runs the
steps, always quits at the end (also after a failure), and prints one `PASS <name>` or
`FAIL <name> line N: <step> -> <reply>` line per script plus a last `PASS n/n` (exit 1 on any FAIL). The
full replies of a script go to `/tmp/rotland-rotscript/<name>.log` (`--out <folder>` changes the folder).

Steps:
- a rotctl command (`tp 200 289.5`, `spawn zombie 1`, `press lmb 2`, ...): a reply starting with `ERR` fails the script.
- `expect <regex>`: the last reply must match (`grep -E`), else FAIL.
- `expect_not <regex>`: the last reply must NOT match.
- `expect_log <regex>`: `log 50` must contain a match (it looks again for about 4 s, since a toast lands late).
- `wait <seconds>`: sleep, at most 10.
- `wait_until <regex> <max s>`: polls `state` every 0.5 s until it matches, else FAIL.
- `goto_first <kind>`: runs `near 40 <kind>` and `goto`s the nearest id (e.g. the first crate).
- `#` comments and blank lines are skipped.

Scripts so far: `state_basics`, `combat_bat`, `combat_pistol`, `ride_vehicles`, `crate_loot`, `set_get`,
`death_bag`. `tools/bot.sh` runs them after its scenes and counts them in its total.

## Testing cheaply (V3.1 W12: save tokens and time)

- Numbers first: `pose`, `ui`, `get`, `near`, `log`, `checks` answer most questions. Use a picture only when the numbers say something is wrong or the job is about looks.
- Use `shot <name> small` (about 45% of the bytes of a full 1920 shot) or `shot <name> crop x y w h` (window pixels; a 480x270 crop is about 1/13 of the full bytes) instead of a full shot.
- One `tests/rot/*.rot` script per fix, not one per try. A flaky run gets at most 3 retries; then write it down in the job notes.
