# R54 round: graphics presets, cabin ground pads, cabin crates, file splits (helpers + lead)

Rules: `tasks/LEAD.md`, `tasks/R54-common.md`. Decisions: `docs/DECISIONS.md` (2026-12-03 R54 row). Plan: `docs/PLAN_1.2.md` (R54 row: owner's play test, then tag v1.2). Owner's model line for this round: see the `round` skill.

## Waves (no two tasks in one wave share a file)
| Wave | Task | What | Files (short) | Parallel with |
|---|---|---|---|---|
| 1 | R54-01 | Graphics Low / Medium / High do something; High = today; default high; `--graphics=` picture flag | `data/graphics_presets.json`, `rotland_ui/src/{graphics_presets,settings,menus/...}`, `rotland/src/{streaming,ground_detail,app/render_frame,app/startup}.rs`, `world/src/ground_detail.rs`, `metro_render/parts.rs`, `test_flags/{mod,graphics}.rs` | 02, 04, 05 |
| 1 | R54-02 | Flat pad under POI cabins, blended edges, placement reads unpadded height, every-corner test | `world/src/{poi_pad,poi,generator,scatter}.rs`, `data/poi_pad.json`, `world/tests/poi_pad_tests.rs` | 01, 04, 05 |
| 1 | R54-04 | Split `horse_mesh.py` and `build_horse.py` (pure move; `.glb` hashes identical) | `tools/blender/animals/horse_mesh*.py`, `build_horse*.py` | 01, 02, 05 |
| 1 | R54-05 | Split `humanoid/src/animator.rs` into a folder of topic modules (pure move) | `humanoid/src/animator.rs`, `humanoid/src/animator/*` | 01, 02, 04 |
| 2 | R54-03 | About half of normal cabins get the island's three crates; deterministic share; door free | `world/src/{poi_loot,lake/island_loot,generator_contents}.rs`, `data/poi_loot.json`, `world/tests/poi_loot_tests.rs` | alone (after 02 merged) |

Note: if R54-01 is too big for one Haiku, split it into 01a (data, settings, menu, pure preset table, tests) and 01b (wiring: streaming, ground density, render_frame, startup, flag) in wave 2 and wave 3. Do not split R54-05 or R54-04 further unless the helper reports a problem.

## Overlap proof
- Wave 1: 01 owns `rotland_ui/*`, `rotland/src/{streaming,ground_detail,metro_render/parts,app/render_frame,app/startup,app/test_flags/*}`, `world/src/ground_detail.rs`, `data/graphics_presets.json`. 02 owns `world/src/{poi_pad,poi,generator,scatter}.rs`, `data/poi_pad.json`, `world/tests/poi_pad_tests.rs`. 04 owns `tools/blender/animals/horse_*` and `build_horse*`. 05 owns `humanoid/src/animator.rs` and `humanoid/src/animator/`. Disjoint.
- Wave 2: 03 owns `world/src/poi_loot.rs` (new), `world/src/lake/island_loot.rs`, `world/src/generator_contents.rs` (one line), `data/poi_loot.json`, `world/tests/poi_loot_tests.rs`. Disjoint from wave 1 as long as 02 does not touch `generator_contents.rs` (it does not).
- 03 depends on 02 for the floor height on the pad: that is why it is wave 2.

## Lead-only shared lines (exact text from each Worker notes; the lead adds them)
- **Wave 1**: `rotland_ui/src/lib.rs`: `pub mod graphics_presets;` (01). `world/src/lib.rs`: `pub mod poi_pad;` (02) and the re-export if a caller outside `world` needs it. `humanoid/src/lib.rs`: none (05 needs none). `game/tests/all/main.rs`: none (01 and 02 test in their own crates).
- **Wave 2**: `world/src/lib.rs`: `pub mod poi_loot;` (03).
- Any `Cargo.toml` change: none expected. If a helper needs one, stop and ask.

## Merge order and bakes
1. Before the wave 1 merge: lead takes BASELINE pictures from `main` (the same scenes as in Pictures below, `--save-dir=/tmp/r54-base-saves`, muted) so High can be compared. Save them under `/tmp/r54-pics/base/`.
2. Merge wave 1 (01, 02, 04, 05) + lines. `tools/merge_wave.sh check`.
3. Merge wave 2 (03) + lines. `tools/merge_wave.sh check`.
4. **Bakes**: none expected. R54-04 must show the horse `.glb` hashes unchanged, so `assets/models.pack` stays. If a hash changed, run `flock /tmp/rotland-heavy.lock cargo run --release -p baker` once and say so in Worker notes.
5. Then `tools/merge_wave.sh clean` (only `main` remains).

## Lead checks at the end
- `tools/merge_wave.sh check`; `flock /tmp/rotland-heavy.lock cargo build --profile play`.
- **Graphics (01)**: pictures of one city or town scene at `--graphics=high` vs the baseline: they must look the same (same pixels or same look; say which). Then `--graphics=medium` and `--graphics=low`: grass still green, city still there. Look at every picture yourself.
- **Cabin pad (02)**: one normal cabin from inside and outside (before = baseline, after). The floor must stand above the grass, the bank outside must not look wrong (not bare rock in a strip; say what you see). A road or water near a cabin: check it kept its height.
- **Old save (02, 03)**: copy an old save into `/tmp/r54-saves` (never the real folders), load it, check the player is on the ground and not inside a cut bank. Look at one picture.
- **Crates (03)**: one cabin with crates: the search prompt in front of a crate. One cabin without crates: nothing extra.
- **Splits (04, 05)**: `wc -l` on every changed file (all under about 300). Horse `.glb` hashes unchanged (from 04's Worker notes). `cargo clippy --all-targets` clean (gate does it).
- **FPS**: one changed scene (the cabin scene from 02/03) at the play profile: average at least 20 FPS at 1080p (owner's rule). Run `tools/perf_scenes.sh` for that scene only, under the flock. Report the number. No big FPS round.
- **Doc updates by the lead** (helpers do not): `docs/STATUS.md` (R54 row: what is open for the owner's play test); `docs/PLAN_1.2.md` R54 row stays; `docs/CODEMAP.md` (new files: `rotland_ui/src/graphics_presets.rs`, `world/src/poi_pad.rs`, `world/src/poi_loot.rs`, `humanoid/src/animator/*`, the horse Python files); `docs/ISSUES.md` row 009 -> `fixed` with the commit once pictures are right (round skill: set `planned` at round start); `docs/JESTER.md` for helper mistakes.
- Gate PASS on every task.

## Pictures to take (lead, scenes chosen by the lead)
Baseline (main) and after: one city/town scene at High (same camera), the same scene at Medium and Low; one normal cabin inside and outside; one cabin with crates; one horse sheet (from 04's preview folder). Show each picture's place in Worker notes or the STATUS row.

## Defaults the owner may want to change after the play test (feel)
1. Medium shadow distance 35 m, Low shadows off; Medium/Low render scale 0.75 / 0.6.
2. Ground clutter density Medium 0.75, Low 0.5 (grass stays green).
3. Cabin pad flat margin 0.5 m and blend 4 m.
4. Half of normal cabins have crates (`cabinCrateShare` 0.5).

## Known risks (for the final report)
- C: a POI placement change would move every POI. The golden test must hold; if it does not, stop.
- C: `sample()` now calls a per-chunk cabin cache; the time added per chunk load must be measured (02 reports it). A cache that grows without limit is not OK.
- C: pad order inside `sample()` (after the town blend, before roads and metro): a road or metro flatten on a cabin is kept, the pad is not. Check one picture.
- A: the JSON High row changes (65 m -> 50 m, radii 4/5 -> 3/4). Nothing read the old values, so nothing changes at High, but the baseline pictures prove it.
- A: streaming radius can change while playing (settings closed). Chunks outside the new radius must unload without a crash.
- D: crates on a cut pad use `poi.position.y + 0.1`; a crate inside a cabin is at floor height, not ground.
- B: `animator/` child modules use parent private fields; a visibility change would be a warning sign. None expected.
- Owner's real `settings.json` already says `"graphics_preset": "high"`: the new default does not change what the owner sees.

## Done when
- Owner plays: Low / Medium / High all change the look; High looks as before; a normal cabin floor stands on the ground; some cabins have a searchable crate.
- Gate PASS on 01-05; `tools/merge_wave.sh check` clean; `cargo build --profile play` clean; the FPS number reported; `docs/STATUS.md` updated; ISSUES 009 fixed or open with a reason.
