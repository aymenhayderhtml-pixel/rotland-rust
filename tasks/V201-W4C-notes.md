# V2.0.1 wave 4-C notes (splitting long files/functions)

Entries: B036, B038, B039, B040, B041. All five done, none skipped.

## New files and line counts

B036 `rotland_ui/src/gunsmith_ui/draw_upgrade.rs` (hub, 99):
- `draw_upgrade/layout.rs` 83 (weapon picker)
- `draw_upgrade/cards.rs` 242 (slots panel, mod option row, find_slot)
- `draw_upgrade/footer.rs` 115 (StatBar, stat comparison, stat bar)

B038 `rotland_ui/src/menus/menus_draw/menus_draw_settings.rs` (hub, 178):
- `menus_draw_settings/row.rs` 47 (shared setting_row)
- `menus_draw_settings/video.rs` 138
- `menus_draw_settings/audio.rs` 58
- `menus_draw_settings/controls.rs` 53
- `menus_draw_settings/gameplay.rs` 72

B039 `game_camp/src/gunsmith/actions.rs` (hub, 15):
- `actions/common.rs` 136 (error enum, results, shared helpers)
- `actions/buy.rs` 55
- `actions/sell.rs` 97
- `actions/repair.rs` 80
- `actions/upgrade.rs` 168 (fit/remove mods)

B040 `game_zombie/src/poi_zombies/manager.rs` (hub, 107):
- `manager/spawn.rs` 138 (update/wake/spawn, pick_kind, pick_model)
- `manager/clear.rs` 85 (clear tracking, death/despawn, despawn distance)
- `manager/save.rs` 24
- `manager/tests.rs` 146 (the original 6 tests, unchanged)

B041 `game_camp/src/guild/companion/tick.rs` (hub, 184):
- `tick/phases.rs` 268 (target refresh, smart intent, scavenger flee, combat, regen)
- `tick/movement.rs` 240 (follow teleport, order movement, guard/stay)

## How the long function was split (B041)

`tick_smart` keeps the setup (dt guard, speech cooldown, player axes, follower count,
scratch snapshot) and then loops calling `tick_member` once per teammate. `tick_member`
runs the original phases in the exact original order:

1. `refresh_targets` (target/flee validation + staggered retarget)
2. `follow_teleport`
3. `compute_separation`
4. `smart_phase`
5. `scavenger_phase`
6. `combat_phase`
7. `order_movement`
8. `regen`

Every original `continue` becomes a `true` return (or `return` inside `tick_member`);
the final `positions_scratch[slot].0 = member.position` write stays at the end. The two
target locals travel between phases in a small `Targets` struct; the disjoint squad
borrows (cfg, ai cfg, lines cfg, speech cooldown, positions scratch, guard anchor, player
axes, follower count) travel in a `TickShared` struct. No calls, reads or writes were
reordered, renamed or changed. The borrow checker accepted it without any logic change.

## Test count

Full gate: `test: PASS (3282 passed)`. The 6 POI manager tests moved from `manager.rs`
into `manager/tests.rs`, so the count is unchanged.

## Gate line

`GATE: PASS`
