# R53 round: danger (zombies hurt the horse) and saddle fighting (helpers + lead)

Rules: `tasks/LEAD.md`, `tasks/R53-common.md`. Decisions: `docs/DECISIONS.md` (2026-12-03 R53 row). Plan: `docs/PLAN_1.2.md` (R53 row, traps 5 and 6).

## Waves (no two tasks in the same wave share a file)
| Wave | Task | What | Files (short) | Parallel with |
|---|---|---|---|---|
| 1 | R53-01 | Test flags `--horse=danger|hurt|dead|fight`, `--horse-hp`, `--horse-weapon` (parse only), F1 rows | `rotland/src/app/test_flags/{horse,horse_tests,mod,apply}.rs`, `rotland/src/dev_panel/horse_spots.rs` | 02, 03, 04, 05 |
| 1 | R53-02 | Pure horse health: hit, badly hurt, flee, throw, death, body, heal, saved state | `game_world/src/horses/danger.rs`, `data/horse_danger.json`, `game/tests/all/horse_danger_tests.rs` | 01, 03, 04, 05 |
| 1 | R53-03 | ONE two-handed list (pose = JSON), saddle weapon rule (pure) | `humanoid/src/weapon.rs`, `humanoid/tests/two_hand_swing_tests.rs`, `game_player/src/riding_weapon.rs`, `data/riding_weapons.json`, `game/tests/all/riding_weapon_tests.rs` | 01, 02, 04, 05 |
| 1 | R53-04 | Upper-body clips `ride_aim_pistol` (1.0 s loop), `ride_swing_1h` (0.6 s), 60 fps; names | `tools/blender/characters/{poses_ride_weapon,preview_ride_weapon,build_characters}.py`, `humanoid/src/ride_anim.rs`, `game/tests/all/ride_weapon_clip_tests.rs` | 01, 02, 03, 05 |
| 1 | R53-05 | Pure zombie targeting for the horse (aggro 15 m, hit 2 m, outside camp, wild ignored) | `game_zombie/src/horse_target.rs`, `data/horse_targeting.json`, `game/tests/all/horse_target_tests.rs` | 01, 02, 03, 04 |
| 2 | R53-06 | Zombies go for the owned horse and hurt it (outside camp) | `rotland/src/horse_danger/{zombie_pass,zombie_pass_tests}.rs`, `rotland/src/app/frame_sim_zombies.rs` | 07, 08 |
| 2 | R53-07 | Flee, throw the rider (10 hp, 1 s get-up), die, body gone, mount refused when fleeing or dead | `rotland/src/horse_danger/{react,react_tests}.rs`, `rotland/src/horse_ride/mount.rs`, `rotland/src/horse_tame_play/follow.rs`, `rotland/src/horse_view/{clips,tamed}.rs`, `rotland/src/app/frame_horses.rs` | 06, 08 |
| 2 | R53-08 | Saddle fighting: pistol and one-hand melee allowed, two-handed refused with notice, upper-body layer, get-up input gate | `rotland/src/horse_ride/{weapon,weapon_tests}.rs`, `rotland/src/app/frame_world/gun.rs`, `rotland/src/app/frame_actors.rs`, `rotland/src/app/render_frame/ride_pose.rs` | 06, 07 |
| 3 | R53-09 | Heal (feed, bandage), horse health on the prompt, notices, save/load of hp, dead, flee; old saves load; dealer `has_horse` | `rotland/src/horse_care_play.rs` (+tests), `game_world/src/horses/save.rs`, `rotland/src/horse_save.rs`, `rotland/src/horse_tame_play/prompt.rs`, `rotland/src/horse_danger/{notice,notice_tests}.rs`, `data/horse_danger.json` (notices), `game/tests/all/horse_danger_save_tests.rs`, one caller line for `has_horse` | alone |
| 4 | R53-10 | Picture hooks (danger, hurt, dead, fight), round pictures, FPS `danger` set, CODEMAP, README_TOOLS, all round checks | `rotland/src/app/test_flags/apply.rs`, `tools/perf_scenes.sh`, `tools/README_TOOLS.md`, `docs/CODEMAP.md` | alone |

Note on 06-08: they are the wiring of wave 2. If the lead thinks 07 or 08 is too big for one Haiku, split it (07a: flee + clips; 07b: throw + death + mount refusal), since the file lists are already disjoint.

## Overlap proof
- Wave 1: 01 owns `test_flags/*` and `horse_spots.rs`. 02 owns `game_world/src/horses/danger.rs` and its data and test file (the `horses/mod.rs` line is lead-only). 03 owns `humanoid/src/weapon.rs`, its test, `game_player/src/riding_weapon.rs` (new), `data/riding_weapons.json` (new). 04 owns `tools/blender/characters/*` new files, `build_characters.py` (registration lines only), `humanoid/src/ride_anim.rs`. 05 owns `game_zombie/src/horse_target.rs` (new) and `data/horse_targeting.json` (new). Every test file is its own name in `game/tests/all/`. Disjoint.
- Wave 2: 06 owns `horse_danger/zombie_pass*.rs` and `frame_sim_zombies.rs`. 07 owns `horse_danger/react*.rs`, `horse_ride/mount.rs`, `horse_tame_play/follow.rs`, `horse_view/{clips,tamed}.rs`, `frame_horses.rs`. 08 owns `horse_ride/weapon*.rs`, `frame_world/gun.rs`, `frame_actors.rs`, `render_frame/ride_pose.rs`. `horse_view/sim.rs` is lead-only in wave 2 (fields added before). Disjoint.
- Wave 3: one task. Wave 4: one task.

## Lead-only shared lines (exact text from each Worker notes; the lead adds them)
- **Wave 1 lines (lead, added at the wave 1 merge)**: `game_world/src/horses/mod.rs` `pub mod danger;` (02); `game_zombie/src/lib.rs` `pub mod horse_target;` (05); `game_player/src/lib.rs` `pub mod riding_weapon;` (03); `humanoid/src/lib.rs`: none (ride_anim exists); `game/tests/all/main.rs`: `mod horse_danger_tests;`, `mod riding_weapon_tests;`, `mod ride_weapon_clip_tests;`, `mod horse_target_tests;`.
- **Pre-wave-2 step (lead writes it, before 06-08 start)**:
  1. `rotland/src/horse_danger.rs` (new module root): `pub mod zombie_pass;` and `pub mod react;`.
  2. `rotland/src/main.rs`: `mod horse_danger;` (and check `mod horse_ride;` is there).
  3. `rotland/src/horse_view/sim.rs`: add to `HorseSim` the fields `pub danger: HorseHealth`, `pub danger_cfg: DangerConfig`, `pub danger_events: Vec<HorseEvent>`, `pub throw_pending: bool`, `pub zombie_clear: bool`, `pub getup_s: f32`; initialise them (`danger` from `HorseHealth::new(&danger_cfg)`, `DangerConfig::from_repo()` with the default as fallback, like the other R52 configs in that struct). Run `tools/merge_wave.sh check` after this.
- **Pre-wave-3 step**: `rotland/src/horse_danger.rs` add `pub mod notice;`; `game/tests/all/main.rs` add `mod horse_danger_save_tests;`.
- **Wave 4**: no lead line (R53-10 edits `apply.rs` itself; `horse_tests.rs` only if it needs a test).

## Merge order and bakes
1. Merge wave 1 (01-05) + lines (before wave 1 merge). `tools/merge_wave.sh check`.
2. **Bake #1** (after wave 1): `flock /tmp/rotland-heavy.lock cargo run --release -p baker`. Puts `ride_aim_pistol` and `ride_swing_1h` into `assets/models.pack`. Check the baked clip lengths (R53-04 test). The horse clips (`rear`, `hurt`, `die`) already exist from R51: no bake needed for them.
3. Pre-wave-2 step (lead). Then merge wave 2 (06-08) + lines. `tools/merge_wave.sh check`.
4. Merge wave 3 (09) + lines. `tools/merge_wave.sh check`. The lead then copies an OLD R52 save into a scratch folder and loads it (`--save-dir=/tmp/r53-saves`); the real save folders are never opened.
5. Merge wave 4 (10). `tools/merge_wave.sh check`.
6. **Bake #2** only if a helper changed a clip or a model after bake #1 (check Worker notes). Otherwise skip.

## Lead checks at the end
- `tools/merge_wave.sh check`; `flock /tmp/rotland-heavy.lock cargo build --profile play`.
- Round pictures on one sheet (`tools/pic_sheet.py`): danger (outside and in camp), hurt, dead body, the fight pictures (pistol, knife, bat, spear refusal), the seven two-handed holds, the two upper-body clips. Look at each rider picture yourself (seat, arm, elbow, shoulder, the rifle hold).
- Logic check by reading the code paths: zombies outside camp only (`frame_sim_zombies.rs` call from R53-06), a wild horse never a target, a dead horse never mounted, a fleeing horse never mounted, `has_horse` false when dead.
- Save: a copy of an old R52 save loads (full hp, alive). A save with a dead horse loads with no horse and the id still in `tamed_wild_ids`.
- FPS: `tools/perf_scenes.sh --set danger`, average at least 20 FPS (owner's rule). Report it.
- `docs/STATUS.md` (R53 row, what is open for the owner's play test); `docs/DECISIONS.md` row 2026-12-03 R53 (below); `docs/PLAN_1.2.md` R53 row is already written. Run `tools/merge_wave.sh clean` after the round.

## Defaults the owner may want to change after the play test (feel)
1. Zombies go for the horse within 15 m (`horse_targeting.json` `aggroRangeM`).
2. Badly hurt at 30 of 100 (`horse_danger.json` `badlyHurtBelow`).
3. A fleeing horse gallops (9 m/s) with no stamina rule, and runs until no zombie is within 40 m and 6 s have passed.
4. The dead body stays 60 s, then is gone. A new horse can be bought after that.
5. Feeding heals 10, a bandage heals 60. Feeding works while fed < 100 OR hp < 100.
6. Revolver counts as a one-handed gun (allowed from the saddle). Grenades and bows are refused.
7. Zombies ignore wild horses (only the owned horse is a target).

## Known risks (for the final report)
- UNPROVEN: whether `alert_chase` makes a zombie walk to the horse (R53-06 reads `brain_actions.rs` first). If not, R53-06 adds a small target override in the brain (lead decision).
- The two-handed pose change for 7 weapons (army_rifle, bow, crossbow, fire_axe, hammer, hunting_rifle, spear) is new in R53-03; check the pictures.
- The get-up gate (R53-08) is the only thing that stops walking for 1 s after a throw; check it in a run.
- `humanoid/src/weapon.rs` and the 300-line rule: `frame_actors.rs` may already be over 300 lines (R53-08 keeps its change small).
- Old player clips are still 1.25x long (R50 note, not fixed here unless R53-04 measures it).
- `horse_view/config.rs:46` has a test default of 101.0 (test only). Not touched.

## Done when
- Owner plays: a zombie walk near the horse outside camp hurts it; a badly hurt horse throws a rider off and runs; a dead horse lies, then goes; the bandage and feeding heal; a pistol fires from the saddle and a rifle is refused with the notice; a save and load keep the health.
- Gate PASS on every task; `tools/merge_wave.sh check` clean; `cargo build --profile play` clean; danger FPS average >= 20; `docs/STATUS.md` updated.
