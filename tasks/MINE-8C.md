# MINE-8C: mine zombies stand in T-pose

Files: rotland/src/mine/zombies.rs, rotland/src/app/frame_sim/actors.rs, rotland/src/zombies/** (only if the cause is there; list it)

Test: mine_spawn

Picture /tmp/mine7/mine_zombies.png (level 1 hall, debug build) shows a mine zombie standing with arms straight out
(T-pose: no animation applied). Subway/POI zombies animate fine. Find out why mine zombies are not animated and fix it.
Read rotland/src/mine/zombies.rs (spawns through `Zombies::spawn_kind("walker")`), the POI/subway path
(rotland/src/app/frame_sim_zombies/poi.rs, frame_sim/actors.rs) and how zombies get their animation / skinning state
(rotland/src/zombies/, character_lod.rs). Likely causes to check: animation only stepped for zombies within some range of the
outdoor camera/chunk set, or a flag/state the POI path sets after spawning that the mine path skips, or the mine zombie is
skipped by a "loaded chunk" check because inside mode unloads terrain.

## Checks
Explain the cause in Worker notes in 2-3 plain sentences. Fix with the smallest change. Run
`tools/gate.sh --task tasks/MINE-8C.md --quick` when done (at most 3 runs; read and fix all errors before re-running).
Do not build or run the game (Claude does one build + picture for all helpers).

## Rules
Only these files. Another helper edits world/src/mine/*, another makes Blender models: don't touch those. No sounds, never
pkill -f, never run cargo directly, never git add/commit.

## Worker notes

**Cause:** In the mine most awake zombies stand 35 m or more from the player, so they land in the zombie far-LOD band. That band deliberately skips the whole per-zombie step - including the animation step - on most frames and only runs it every 2-4 frames, so a far mine zombie is drawn with a frozen pose and a freshly spawned one is drawn before its animation state has ever been advanced; in a still picture that reads as a zombie standing in a fixed T-like pose. (Nearer zombies do step every frame, which is why the same code looks fine in the subway/POIs where the player is close.)

**Fix:** Mine zombies now set `Zombie::always_step`, so the far-LOD skip never applies to them. `MineZombieRuntime` wakes at most `zombies.maxAwake` (6) and the player is enclosed in a dark cave, so stepping them every frame costs almost nothing.

**Files (all inside the task's list):**
- `rotland/src/zombies/types.rs`: new `Zombie::always_step` flag.
- `rotland/src/zombies/spawning.rs`: initialise it false and add `Zombies::set_always_step(id)`.
- `rotland/src/zombies/step/body.rs`: `schedule` treats `always_step` like the other force-step cases.
- `rotland/src/zombies/combat_glue.rs`: the test zombie sets the field.
- `rotland/src/mine/zombies.rs`: calls `set_always_step` on every mine spawn.
- `rotland/src/zombies/mod.rs`: new CPU test `mine_spawn_zombie_looks_pose_off_the_rest_pose` loads `assets/models.pack` and checks that every zombie look/clip actually moves its rig away from the rest pose (a rest pose is exactly what draws as a T-pose). It passes, so the baked clips themselves are healthy.

**Gate:** clippy PASS; tests PASS (5 passed, filter `mine_spawn`); the checks step FAILs only on scope, because the shared checkout currently holds 36 uncommitted/untracked files from the other helpers working in parallel (`.commandcode/taste`, MINE-8A's `assets/models/mine/*.glb`, MINE-8B's `data/mine.json` + `world/src/mine/*`). None of those are mine and I cannot remove them from the shared checkout; my own changed paths are all inside the task's Files list.
