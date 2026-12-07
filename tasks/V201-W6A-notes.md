# V201 W6A: split long game test files (pure move)

Branch worktree: `tools/gate.sh` (no task file). Every test was moved verbatim:
same names, same bodies. Only module files changed (`game/tests/all/`).

## Test count
- before: 3288 passed (baseline full gate)
- after: 3288 passed (full gate)

## New files (line counts)

- `game/tests/all/camp_config_tests.rs` (42)
- `game/tests/all/camp_guard_tests.rs` (40)
- `game/tests/all/camp_interact_tests.rs` (153)
- `game/tests/all/camp_resident_tests.rs` (157)
- `game/tests/all/camp_save_tests.rs` (51)
- `game/tests/all/camp_tests_common.rs` (45)
- `game/tests/all/camp_upgrades_config_tests.rs` (139)
- `game/tests/all/camp_upgrades_effects_tests.rs` (136)
- `game/tests/all/camp_upgrades_progress_tests.rs` (78)
- `game/tests/all/camp_upgrades_tests_common.rs` (6)
- `game/tests/all/companion_combat_tests.rs` (98)
- `game/tests/all/companion_follow_tests.rs` (148)
- `game/tests/all/companion_guard_tests.rs` (82)
- `game/tests/all/companion_recovery_tests.rs` (144)
- `game/tests/all/companion_tests_common.rs` (31)
- `game/tests/all/dogs_breeder_tests.rs` (64)
- `game/tests/all/dogs_care_tests.rs` (69)
- `game/tests/all/dogs_data_tests.rs` (87)
- `game/tests/all/dogs_follow_tests.rs` (64)
- `game/tests/all/dogs_home_tests.rs` (59)
- `game/tests/all/dogs_save_tests.rs` (106)
- `game/tests/all/dogs_tests_common.rs` (11)
- `game/tests/all/economy_config_tests.rs` (75)
- `game/tests/all/economy_tests_common.rs` (5)
- `game/tests/all/economy_trade_tests.rs` (155)
- `game/tests/all/economy_wallet_tests.rs` (111)
- `game/tests/all/fishing_catch_tests.rs` (191)
- `game/tests/all/fishing_data_tests.rs` (96)
- `game/tests/all/fishing_state_tests.rs` (153)
- `game/tests/all/fishing_tests_common.rs` (21)
- `game/tests/all/fishing_world_tests.rs` (35)
- `game/tests/all/guild_board_tests.rs` (76)
- `game/tests/all/guild_rank_tests.rs` (83)
- `game/tests/all/guild_recruit_tests.rs` (69)
- `game/tests/all/guild_shop_tests.rs` (80)
- `game/tests/all/guild_state_tests.rs` (43)
- `game/tests/all/guild_task_tests.rs` (148)
- `game/tests/all/guild_tests_common.rs` (3)
- `game/tests/all/motor_boat_save_tests.rs` (74)
- `game/tests/all/motor_boat_tests_common.rs` (106)
- `game/tests/all/motor_motion_tests.rs` (112)
- `game/tests/all/motor_noise_damage_tests.rs` (53)
- `game/tests/all/motor_paddle_tests.rs` (88)
- `game/tests/all/motor_repair_tests.rs` (65)
- `game/tests/all/owner_choice_tests.rs` (51)
- `game/tests/all/ride_clip_legs_tests.rs` (71)
- `game/tests/all/ride_clip_mount_tests.rs` (26)
- `game/tests/all/ride_clip_shape_tests.rs` (37)
- `game/tests/all/ride_clip_tests_common.rs` (271)
- `game/tests/all/ride_clip_upper_tests.rs` (31)
- `game/tests/all/trader_perks_camp_tests.rs` (79)
- `game/tests/all/trader_perks_economy_tests.rs` (40)
- `game/tests/all/zombie_brain_chase_tests.rs` (91)
- `game/tests/all/zombie_brain_combat_tests.rs` (150)
- `game/tests/all/zombie_brain_sense_tests.rs` (84)
- `game/tests/all/zombie_brain_tests_common.rs` (98)

## Removed files

- `game/tests/all/camp_tests.rs`
- `game/tests/all/camp_upgrades_tests.rs`
- `game/tests/all/companion_tests.rs`
- `game/tests/all/dogs_tests.rs`
- `game/tests/all/economy_tests.rs`
- `game/tests/all/fishing_tests.rs`
- `game/tests/all/guild_tests.rs`
- `game/tests/all/motor_boat_tests.rs`
- `game/tests/all/ride_clip_tests.rs`
- `game/tests/all/zombie_brain_tests.rs`

## Gate
```
GATE: PASS
```
