# R52-10: fix pass after the owner's R52 play (dealer figure, horse spot, saddling pause, hunger toast, solid and mid-mount pictures, E test)

Wave 5 (after R52-08 and R52-07b are merged). Read first: `AGENTS.md`, `tasks/LEAD.md`, `tasks/R52-common.md`, `tasks/R52-08-care-wiring.md` (Worker notes), `tasks/R52-07b-ride-look.md` (Worker notes).

Test: ride_fix

Files: data/horse_care.json, rotland/src/app/frame_horses.rs, rotland/src/app/frame_world/horse_interact.rs, rotland/src/app/frame_world/npc_prompts.rs, rotland/src/app/render_frame.rs, rotland/src/app/render_frame/ride_pose.rs, rotland/src/app/test_flags/apply.rs, rotland/src/gunsmith_play.rs, rotland/src/gunsmith_play/world.rs, rotland/src/gunsmith_play/scenery.rs, rotland/src/horse_care_play.rs, rotland/src/horse_care_play/tests.rs, rotland/src/horse_ride/drive.rs, rotland/src/horse_ride/mod.rs, rotland/src/horse_ride/motion.rs, rotland/src/horse_ride/picture.rs, rotland/src/horse_ride/solid_scene.rs, rotland/src/horse_ride/fix_tests.rs, rotland/src/horse_tame_play/follow.rs, rotland/src/horse_view/care_tick.rs, rotland/src/horse_view/sim.rs, tasks/R52-10-fix-pass.md

File notes: scenery.rs, solid_scene.rs and fix_tests.rs are new. `rotland/src/horse_ride/mod.rs` gets `mod solid_scene;` and `mod fix_tests;` only. `rotland/src/gunsmith_play.rs` gets `mod scenery;` only.

## Goal
The owner played R52 and found five problems. Fix them all, with pictures.

## The five items (owner's words, then the fix)
1. **The horse dealer is invisible** (only a prompt). Give the dealer a standing figure drawn like the shopkeepers (`gunsmith_play/world.rs` `pose_shopkeepers`, the `npc_trader` / `npc_mechanic` model, idle clip, no new art). Solid like other NPCs: one static collider from the same model (`physics.add_static`, like the bench in `gunsmith_play/world.rs:51`). Around the dealer's spot, existing props: 3 `barn_bale_10` (hay) and 2 `fence_wood_section` (fence), placed by `scenery.rs` with colliders from the same pack models. Positions in `data/horse_care.json` (`dealerProps`, offsets from the dealer spot, metres, in the dealer's frame). Do not stand a prop on the dealer, on the road or in a building (test with the real town data, 4 seeds).
2. **A bought horse can spawn inside a wall.** Before any money is spent, pick the spot with the existing `free_spot` rules (the same 8 ray checks, footprint, water and indoors), but WITHOUT the out-of-view rule (the spot is in front of the player). Add `pub fn purchase_spot(wgen, physics, ground, cand) -> Option<Vec3>` in `horse_tame_play/follow.rs` that uses the same `spot_fits` with the view check off; `free_spot` keeps its rule. No spot: refuse with the toast "No room for a horse here. Step aside and try again." and do not take the money. Test: a wall across the candidate spot moves the horse to another offset; a wall across all offsets refuses and the wallet is unchanged.
3. **Saddling is instant.** Saddling takes `saddleSeconds` (1.0 s, already in `data/horse_care.json`). The saddle item leaves the bag at once; the horse is saddled when the timer ends. `HorseSim.saddling: Option<f32>` counts up in `tick_care` (`care_tick.rs`); `tick_care` sets `care.saddled = true` at the end. While saddling, E says "Saddling the horse..." and mounting is refused (not saddled yet). Also: a gallop refused for hunger shows the toast "Your horse is hungry. It will not gallop until you feed it." once per hungry spell (`ride_step` sets `sim.hungry_gallop_refused`; `horse_interact.rs` `ride_block` shows the toast and clears the flag; `hungry_toasted` resets when the horse is not hungry).
4. **Pictures.** (a) `--horse=solid`: the ridden horse at trot (`--horse-gait` may change it) heads into a fence section 7 m ahead of it (a `fence_wood_section` placed across its path, 1 m thick is fine) and a `tree_pine_01` 12 m ahead, 2 m to the right. The horse must stop at the fence (not pass through it) and the rider stays on it. The scenery is queued in `place_ride_setup` (after the horse exists) and placed by `GunsmithWorld.scenery` in `render_frame` (collider from the pack model, the same as items 1 and 2). Positions: pure `solid_scene.rs` function. (b) `--horse=mount`: stop MID-mount. `finish_picture_setup` starts the mount at half of `mountSeconds`, and `frame_ride` does not advance the mount timer while `RidePicture.mid_mount` is set. Look at the rider's pose during the mount (`app/render_frame/ride_pose.rs`): it must not float or sink; if it does, fix the pose code (the mount pose uses the ride idle clip or the boat-seat rule; say which in Worker notes).
5. **A test through the real E code** (not only the pure rule): move the tamed E press into `horse_care_play.rs` `tamed_press(sim, inventory, dist, feed_range) -> Option<String>` (returns the toast) and call it from `horse_interact.rs` `HorseSlot::Tamed` (the same code path the game runs). Test `ride_fix_e_feed_saddle_mount_in_order`: with an apple and a saddle in the bag and a horse at 1 m: press 1 feeds (apple gone, fed 95); press 2 feeds again (fed 100) or saddles when no food is left (check the real order: feed while food and fed < 100, then saddle, then mount after the pause); press 3 after the 1.0 s pause mounts (`RidePhase::Mounting`). Must be able to FAIL: one assert that a press during the pause does NOT mount.

## Do NOT touch
`docs/`, `tools/perf_scenes.sh`, `game/tests/all/horse_save_ride_tests.rs`, `game/src/keybinds/`, `game_world/src/horses/*` (read only), `humanoid/`, `assets/` (no new art; the pack is copied in only for the pictures), `*/src/lib.rs`, `rotland/src/main.rs`, `rotland/src/app/state.rs`, `rotland/src/app/mod.rs`, `Cargo.toml`, `AGENTS.md`, `CLAUDE.md`, `.commandcode/`, `model`.

## Shared-file lines (lead)
None. Module lines go in `rotland/src/horse_ride/mod.rs` and `rotland/src/gunsmith_play.rs` (both owned by this task).

## Rules
- Gate: `tools/gate.sh --task tasks/R52-10-fix-pass.md --quick` while fixing, then the full gate in the foreground until `GATE: PASS`. A scope failure only because this task file is new is fine (say so in Worker notes).
- Pictures: copy `/home/aymen/Documents/rotland-rust/assets/models.pack` into the worktree `assets/` first. Build with `cargo build --profile play` under `flock /tmp/rotland-heavy.lock`, foreground, short runs. Run `ROTLAND_REPO=$PWD target/play/rotland --save-dir=/tmp/r52f-saves ...` (the owner's build is `target/play/rotland`). Muted, one run per picture.
- Pictures to take (dealer, solid, mid-mount), written to `/tmp/claude-1000/-home-aymen-Documents-rotland-rust/ec9bd06b-927b-4615-bf5b-f3d4671fb510/scratchpad/r52f-pics/`: `dealer.png` (`--horse=care`, `ROTLAND_CARE_SCENE=dealer`), `solid.png` (`--horse=solid --horse-cam=side`), `mount.png` (`--horse=mount --horse-cam=side`). LOOK at every picture. Describe each in one line in Worker notes. A wrong picture is a FAIL: fix it and take it again.
- No CARGO_TARGET_DIR, never `pkill -f`, never the real save folders, no sounds, no subagents, no monitors, no wakeups, no background waits.
- Every new number: `// data: horse_care.json <key>` or `// new: DECISIONS 2026-12-03 (why)`.
- Commit only your files (`git add <files>`), once, on your branch. Never push, never touch `main`.

## Worker notes

## Gate report
- date: 2026-12-03
- base: main
- files changed (22): data/horse_care.json, rotland/src/app/frame_horses.rs, rotland/src/app/frame_world/horse_interact.rs, rotland/src/app/frame_world/npc_prompts.rs, rotland/src/app/render_frame/ride_pose.rs, rotland/src/app/render_frame.rs, rotland/src/app/test_flags/apply.rs, rotland/src/gunsmith_play.rs, rotland/src/gunsmith_play/scenery.rs, rotland/src/gunsmith_play/world.rs, rotland/src/horse_care_play.rs, rotland/src/horse_care_play/tests.rs, rotland/src/horse_ride/drive.rs, rotland/src/horse_ride/fix_tests.rs, rotland/src/horse_ride/mod.rs, rotland/src/horse_ride/motion.rs, rotland/src/horse_ride/picture.rs, rotland/src/horse_ride/solid_scene.rs, rotland/src/horse_tame_play/follow.rs, rotland/src/horse_view/care_tick.rs, rotland/src/horse_view/sim.rs, tasks/R52-10-fix-pass.md
- tests passed: 2266
- clippy: PASS
- test: PASS
- checks: PASS
- gate: PASS
- **Item 1, dealer**: the figure is the `npc_mechanic` model (fallback `npc_trader`), drawn by `pose_shopkeepers`. The npc models have NO colliders in the pack, so the dealer gets a person-sized box (`dealer_figure_shapes`, 0.35 m half width, 1.8 m high, `// new` tags). Props: hay bales do not exist in the pack (only `barn_bale_*-convcolonly` collider children), so `dealerProps` uses `woodpile` x2 and `water_barrel` (existing, with colliders) plus 2 `fence_wood_section`. Test `ride_fix_dealer_props_and_figure_are_solid_in_the_pack`.
- **Item 2, spot**: `purchase_spot` (follow.rs) = `free_spot` rules without the out-of-view rule. `buy_dealer_horse` finds the spot before taking money; refusal text "No room for a horse here. Step aside and try again.". Test `ride_fix_purchase_spot_moves_off_a_wall_and_refuses_when_boxed_in` (one wall: spot moves; two walls: refused, wallet 300).
- **Item 3, pause and hunger**: `tamed_e` (horse_care_play.rs) is the one E press for the game and the test. `start_saddling` takes the saddle from the bag and sets `sim.saddling`; `tick_care` puts the saddle on at `saddleSeconds` 1.0. Mount is refused until then. Hunger: `ride_step` sets `hungry_gallop_refused`; `ride_block` shows `HUNGRY_TOAST` once per hungry spell (`hungry_toasted`). Test `ride_fix_hungry_horse_refuses_a_gallop_and_sets_the_note`.
- **Item 4, pictures**: `--horse=solid` queues 2 fence sections 7 m ahead and `tree_pine_01` 12 m ahead (`solid_scene.rs`), placed by `GunsmithWorld.scenery` (`gunsmith_play/scenery.rs`) with pack colliders. `--horse=mount`: the mount timer is held at half of `mountSeconds`. The rider on the saddle plays `ride_mount` while Mounting (`render_frame/ride_pose.rs`), and the Mount prompt is hidden while climbing.
- **Item 5, E test**: `ride_fix_e_feed_saddle_mount_in_order` presses through `tamed_e`: feed (apple gone, fed 95), saddle (saddle leaves the bag, not saddled), press during the pause does NOT mount and does NOT toggle, after 1.1 s saddled, then mount. Failing case: before this fix saddling was instant, so the "press during the pause" assert fails on the old code.
- **Pictures** (play build, `ROTLAND_REPO=$PWD`, `--save-dir=/tmp/r52f-saves`, muted; folder `scratchpad/r52f-pics/`):
  - `dealer.png`: the dealer figure (red cap, blue overalls) stands in the street with "[E] Horse dealer: horse $250"; fence sections either side, water barrel left, woodpile right. Looks right.
  - `solid.png`: rider seated on the saddled brown horse (Bramble), its head against a wooden fence that runs across the path toward the camera; "[E] Get off the horse". Looks right.
  - `mount.png` (after the pose fix): rider on the saddle, one leg swung over the near side, boot at the barrel. The first take showed the rider standing on foot with the Mount prompt (wrong), which is what the fix changed. `crop-mount.png` is the close-up.
  - Not checked closely: hands and reins; the dealer figure is small in the picture; FPS not measured.
- **Shared lines (lead)**: none (`main.rs`, `lib.rs`, `state.rs`, `mod.rs` untouched). Module lines are in `horse_ride/mod.rs` and `gunsmith_play.rs` (both in Files).
- **Gate**: quick PASS (9 ride_fix tests), full gate PASS (2266 tests, clippy, scope, numbers, unused).
- **Open**: the dealer prop positions and figure size are a first guess (data/horse_care.json `dealerProps`), no art follow-up beyond that.
