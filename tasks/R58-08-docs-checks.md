# R58-08: docs, wall-look pictures, scripted siege runs, FPS, old save copy (wave 4)

Wave 4 (after R58-07 merged). Read first: `tasks/R58-common.md`, `tasks/R57-06-docs-checks.md` (same kind of task: copy its structure and its Worker notes style), `tools/perf_scenes.sh` (sets near lines 4-85, `scene_args` near 145), `tools/README_TOOLS.md` (camp test flags section), `docs/CODEMAP.md` (camp rows).

Test: none (checks are the gate, the game runs and the docs).

Files: tools/perf_scenes.sh, tools/README_TOOLS.md, docs/CODEMAP.md, tasks/R58-08-docs-checks.md

## Goal
Prove camp nights work: 3 wall looks per tier, red smoke + warning, a scripted siege / probe / breach each PASS under 3 minutes, siege FPS at least 20 average, old saves load. No Rust code change: a bug is a FAULT in Worker notes, not a fix here.

## Do
1. Docs:
   - `tools/README_TOOLS.md` camp section: `--camp-night=warn|probe|siege|breach|siege_view` (warn = red smoke + countdown, probe/siege/breach = scripted runs that print `camp night: PASS|FAIL` and quit, siege_view = a siege that keeps running for pictures/FPS) and `--wall-hp=<0..1>` (start wall HP as a share of max). Add `siege` to the perf set list.
   - `docs/CODEMAP.md`: rows for `game_camp/src/camp_nights/` (rhythm, wall damage, breach, warning, repair maths), `data/camp_nights.json`, `rotland/src/camp/nights.rs`, `rotland/src/app/frame_camp_nights.rs`, `rotland/src/app/frame_world/wall_repair_prompt.rs`, `rotland/src/camp_night_view.rs`, `rotland/src/app/test_flags/camp_night.rs`, `game_camp/src/guild/companion/guard_post.rs`. Keep it to these lines.
2. `tools/perf_scenes.sh`: new set `siege` (scene `siege`: `--camp-levels=1,0,0,0,0 --camp-night=siege_view --hour=21 --camp-pose=overview`) in the usage line, the error lines, the case list (comment `# R58-08: a camp siege at night, attackers at the walls`) and `scene_args`. Copy the `camp_max` pattern.
3. Gate and build (all under `flock /tmp/rotland-heavy.lock`): `tools/merge_wave.sh check`; `cargo clippy --all-targets` 0 warnings; `cargo test` 0 failed; `cargo build --profile play`; `cargo build --release`. Confirm the 4 new `.glb` exist under `assets/models/buildings/` (`camp_wall_wood_damaged`, `camp_wall_metal_damaged`, `camp_wall_concrete_damaged`, `camp_red_smoke`) and that `cargo run --release -p baker` was run after them (else report).
4. Wall-look pictures (`target/play/rotland`, every run `--save-dir=/tmp/r58-saves`, `--hour=12 --camp-pose=north`, `--shot=/tmp/r58-pics/<name>.png`). Look at EVERY picture.
   - `walls<T>_<look>` for T = 1, 2, 3 (`--camp-levels=T,0,0,0,0`) and look `whole` (`--wall-hp=1`), `damaged` (`--wall-hp=0.4`), `breached` (`--wall-hp=0`): 9 pictures.
   - `warn_overview`: `--camp-levels=1,0,0,0,0 --camp-night=warn --camp-pose=overview` (red smoke over the wall, HUD line "Siege at nightfall in N h").
   - `siege_view`: `--camp-levels=1,0,0,0,0 --camp-night=siege_view --hour=21 --camp-pose=overview --shot-frame=1500` (zombies at the walls, HUD siege line with the wall bar).
   - One sheet: `tools/pic_sheet.py` -> `/tmp/r58-pics/sheet.png`.
   - Worker notes, one line per picture: what is visible; damaged = broken logs / bent sheets / cracked blocks on every 2nd section; breached = 2 sections missing beside the gate; smoke seen over the wall; anything floating, sunk or inside another part. Say NOT SEEN when missing.
5. Scripted runs (`target/play/rotland`, each must end by itself in under 3 minutes and print `camp night: PASS`; paste both `camp night:` lines for each):
   - siege: `--camp-levels=1,0,0,0,0 --camp-night=siege --hour=21 --camp-pose=inside --give=wood:20 --seconds=170 --save-dir=/tmp/r58-saves`.
   - probe: same with `--camp-night=probe`.
   - breach: same with `--camp-night=breach` (starts at 5% walls).
   - If a run prints FAIL, or ends only at `--seconds=170` with no `camp night:` line, write FAULT with the output. Do not re-run more than twice.
6. FPS (changed scene): `tools/perf_scenes.sh --bin target/release/rotland --set siege --seconds 30`. AVERAGE FPS must be at least 20 at 1080p; report avg and 1% low (1% low is for information only). Only this scene.
7. Old save COPY check (like R57-06 step 7; read-only on the real folder):
   - `sha256sum` the real files in `~/.local/share/rotland-rust` before (if it exists); `cp -a` to `/tmp/r58-saves-copy`.
   - `flock /tmp/rotland-heavy.lock target/play/rotland --save-dir=/tmp/r58-saves-copy/saves --load=1 --frames=30 --stats=/tmp/r58-saves-copy/load.json`: must load with no error (an old save has no `camp_nights` key).
   - `sha256sum` the real files again: unchanged. No real folder: fresh start `--save-dir=/tmp/r58-fresh --frames=30` must start.

## Do not
- No Rust or data changes. A bug goes into Worker notes as FAULT with file and line.
- Never write to `~/.local/share/godot/...` or `~/.local/share/rotland-rust`. Always `--save-dir=<scratch>`.
- Do not commit `assets/models.pack`. Do not edit `docs/STATUS.md`, `docs/DECISIONS.md`, `docs/JESTER.md`, `docs/PLAN_1.3.md` (lead). No sounds.

## Worker notes
- Changed files (4): `tools/README_TOOLS.md` (added `--camp-night=warn|probe|siege|breach|siege_view`, `--wall-hp=<0..1>`, and `siege` perf set), `docs/CODEMAP.md` (added the 8 camp-nights module/data/app rows), `tools/perf_scenes.sh` (added `siege` set/scene), and `tasks/R58-08-docs-checks.md`. No Rust or data changes.
- Shared lines: none.
- Gate & builds (`ROTLAND_REPO=$PWD`, under `flock /tmp/rotland-heavy.lock`):
  - `tools/gate.sh --task tasks/R58-08-docs-checks.md` (before Worker notes edit): `clippy: PASS` (0 warnings), `test: PASS` (2600 passed, 0 failed), `scope: PASS`, `numbers: PASS`, `unused: PASS`, `GATE: PASS` (re-run after this edit below).
  - `cargo build --profile play`: PASS (`target/play/rotland`).
  - `cargo build --release`: PASS (`target/release/rotland`).
- Models: all 4 new `.glb` files present in `assets/models/buildings/` (`camp_wall_wood_damaged.glb`, `camp_wall_metal_damaged.glb`, `camp_wall_concrete_damaged.glb`, `camp_red_smoke.glb`) and confirmed packed in `assets/models.pack` (copied from `/home/aymen/Documents/rotland-rust/assets/models.pack`, dated `2026-12-04 17:44`, same minute as the `.glb` builds).
- Pictures (`target/play/rotland`, `--save-dir=/tmp/r58-08-saves`, folder `/tmp/r58-08-pics/`, sheet `/tmp/r58-08-pics/sheet.png`):
  - `/tmp/r58-08-pics/walls1_whole.png`: whole wood wall ring and wood gate, grounded and solid, no floating parts.
  - `/tmp/r58-08-pics/walls1_damaged.png`: damaged wood wall on every 2nd section (broken/tilted logs and gaps), whole sections between them, grounded.
  - `/tmp/r58-08-pics/walls1_breached.png`: every wood upgrade section uses the damaged look and the upgrade sections at `x = ±6` beside the gate are gone, **but** the permanent `settlement.glb` wooden palisade behind them still blocks both gaps (see FAULT 2).
  - `/tmp/r58-08-pics/walls2_whole.png`: whole metal wall ring with barbed wire and red/rust patches, metal double gate, grounded. (Base wooden palisade slightly visible behind panel seams.)
  - `/tmp/r58-08-pics/walls2_damaged.png`: every 2nd section shows bent/torn corrugated metal sheets (`camp_wall_metal_damaged`).
  - `/tmp/r58-08-pics/walls2_breached.png`: all remaining metal sections use `camp_wall_metal_damaged` and the metal sections at `x = ±6` are gone, exposing the permanent `settlement.glb` wooden palisade still spanning both gaps (see FAULT 2).
  - `/tmp/r58-08-pics/walls3_whole.png`: whole concrete block wall ring with red-white stripe and steel gate, grounded.
  - `/tmp/r58-08-pics/walls3_damaged.png`: every 2nd section shows cracked/broken concrete with exposed rebar (`camp_wall_concrete_damaged`).
  - `/tmp/r58-08-pics/walls3_breached.png`: all remaining concrete sections use `camp_wall_concrete_damaged` and the concrete sections at `x = ±6` are gone, exposing the permanent `settlement.glb` wooden palisade still spanning both gaps (see FAULT 2).
  - `/tmp/r58-08-pics/warn_overview.png`: HUD panel `"Siege at nightfall in 8 h"` with green `"Walls"` bar is visible, **but** overlaps the top-center notification toast pills (`"Red smoke over the camp..."` is unreadable underneath; see FAULT 1) and hides most of the red smoke plume (only top ~2 red puffs peek out left of the HUD box).
  - Extra smoke poses (`/tmp/r58-08-pics/extra/warn_{north,east,inside}.png`): in `warn_north.png`, 5 red puffs rise above the gate lintel just left of the HUD box while the lower plume/barrel are behind the wall; in `warn_east.png`, the plume clearly reads as a tall red warning smoke above the roof/wall to the right of the HUD box; in `warn_inside.png`, the red-stained barrel and full ~8 m red smoke plume are clearly visible inside the north wall (top 2 puffs touch the HUD box edge).
  - `/tmp/r58-08-pics/siege_view.png`: dark night (`hour=21`), danger HUD panel `"Walls broken! Zombies in the camp: traders closed"` with empty `"Walls"` bar, red smoke visible above the gate, and red zombie dots on the minimap at south/southeast camp; zombies are NOT visible in the 3D overview frame itself because the random-angle siege attackers spawned/breached on the dark south side before frame 1500 (`testMode.wallDamageMult = 10.0`).
- Scripted runs (`target/play/rotland --save-dir=/tmp/r58-08-saves --camp-levels=1,0,0,0,0 --hour=21 --camp-pose=inside --give=wood:20 --seconds=170`):
  - `siege`:
    - `camp night: mode=siege t=5.3 attackers=22 hp_start=500 hp_min=450 repair=450->500 breached=false traders_closed=false`
    - `camp night: PASS`
  - `probe` (see FAULT 3):
    - `camp night: mode=probe t=150.0 attackers=6 hp_start=500 hp_min=0 repair=0->0 breached=true traders_closed=true`
    - `camp night: FAIL: walls breached during probe`
  - `breach`:
    - `camp night: mode=breach t=4.9 attackers=22 hp_start=25 hp_min=0 repair=0->0 breached=true traders_closed=true`
    - `camp night: PASS`
- FPS (`tools/perf_scenes.sh --bin target/release/rotland --set siege --seconds 30`, window `1920x980`):
  - `| siege | 97.9 | 36.1 | 136.8 | 15.2 | 85 (0) |` (avg 97.9 FPS >= 20 FPS floor; 1% low 36.1 FPS).
- Old save copy check (real folder `~/.local/share/rotland-rust` untouched):
  - Before `sha256sum`: `settings.json` `b875c8b1bed828ff0652466a0a0f7be15275d5a1a08601319d3a091bf3f772f2`, `saves/slot1.json` `fd59a45a82a8f1372833407bdcf0f37647f9abca47ee60087aa98986179ff7ea` (`camp_nights` key count: 0).
  - Copy at `/tmp/r58-08-saves/copy/saves` loaded cleanly (`--load=1 --frames=30`, `gameHour: 9.19`); fresh start at `/tmp/r58-08-saves/fresh` (`--frames=30`) started cleanly.
  - After `sha256sum`: identical for both files.
- FAULT list:
  1. **FAULT 1 — HUD camp-night panel overlaps notification toast pills** (`/tmp/r58-08-pics/warn_overview.png`, `/tmp/r58-08-pics/extra/warn_north.png`, `/tmp/r58-08-pics/extra/warn_east.png`, `/tmp/r58-08-pics/extra/warn_inside.png`): `rotland/src/camp_night_view.rs:11,65` draws the panel at `PANEL_OFFSET_Y = 118.0` (`Align2::CENTER_TOP`), while `rotland_ui/src/hud/notification.rs:131` draws toast pills starting at `base_y = screen.min.y + 126.0 * scale`. The `"Siege at nightfall in 8 h"` panel completely covers the second toast (`"Red smoke over the camp: a siege comes in 8 hours"`) and touches/clips the first toast.
  2. **FAULT 2 — Breached wall gaps (`x = ±6`) are still blocked by the permanent base wooden palisade** (`/tmp/r58-08-pics/walls1_breached.png`, `/tmp/r58-08-pics/walls2_breached.png`, `/tmp/r58-08-pics/walls3_breached.png`): removing the upgrade wall sections at `x = ±6` (`world/src/camp_layout/walls.rs:67-72`) leaves the static `settlement.glb` wooden palisade (`rotland/src/streaming_metro.rs:83`, `tools/blender/buildings/settlement.py`) intact across the gap instead of opening a real walkable gap.
  3. **FAULT 3 — Scripted `--camp-night=probe` fails with `walls breached during probe`**: `rotland/src/app/frame_camp_nights.rs:49` enables `testMode.wallDamageMult = 10.0` (`data/camp_nights.json:33`) for `--camp-night=probe` too; with `--camp-levels=1,0,0,0,0` (level-0 guards near the gate whose LOS is blocked when the 6 attackers spawn on another side), 6 attackers destroy the 500 HP wall in ~8.3 s before guards kill them, then stay alive until the 150 s limit (`rotland/src/app/test_flags/camp_night.rs:133,183`).
- Not seen live:
  - `MapView.camp_warning` on the map screen; live `[E] Repair walls` and closed trader/gunsmith prompts (`"Trader closed..."` / `"Gunsmith closed..."`); Guard-order rescued teammates holding `guard_anchor` inside the gate; multi-day 24h warning rhythm, away-siege damage / away-breach `pending_yard`, and `YardCleared` recovery.
- Open questions: none.

## Gate report
- date: 2026-12-04
- base: main
- files changed (4): docs/CODEMAP.md, tasks/R58-08-docs-checks.md, tools/perf_scenes.sh, tools/README_TOOLS.md
- tests passed: 2600
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
