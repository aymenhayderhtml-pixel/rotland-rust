# V201-C Implementation Notes

## Wired changes (file:line)

### 1. Selling moves prices
- `rotland/src/camp.rs:98-99`: initialized `Camp::new` trader stock with `trader.set_supply_demand(&economy.supply_demand)`.
- `rotland/src/camp/actions.rs:15`: switched `CampAction::Sell` from `game::sell` to `game::sell_to_trader` so sold items feed back into `self.trader` stock and lower future sell prices (and overrun/closed traders still refuse via `sell_price_now == 0`).
- `rotland_ui/src/camp_ui/draw_shop.rs:3,133,150-191`: imported and displayed `sell_price_now` in `draw_sell_column` (falling back to `sell_price` only if `view.trader_stock` is `None`), and disabled sell controls/stepper when the trader is closed/overrun or price is `<= 0`.

### 2. Skill bonuses (player only)
- `combat.meleeDamage`:
  - `rotland/src/app/frame_actors_combat/melee.rs:44-47`: multiplied `melee_mult` by `1.0 + pl.camp.skills.get_bonus("meleeDamage")`.
  - `rotland/src/combat.rs:154`: changed `.clamp(0.0, 1.0)` to `.max(0.0)` so skill multipliers above `1.0` apply alongside weapon wear.
- `combat.gunDamage`:
  - `rotland/src/play/shoot.rs:13-14`: scaled local `gun.damage` by `1.0 + self.camp.skills.get_bonus("gunDamage")` in `PlayState::shoot_tick`.
- `agility.staminaMax`:
  - `rotland/src/app/frame_actors_move.rs:233-235`: set `p.stamina.max = game::Stamina::default().max * (1.0 + ps.camp.skills.get_bonus("staminaMax"))`.
- `agility.moveSpeed`:
  - `rotland/src/app/frame_actors_move.rs:241`: multiplied on-foot `p.speed_multiplier` by `1.0 + ps.camp.skills.get_bonus("moveSpeed")` inside the `actors.riding.is_none()` block (restored after `p.update`).
- `cooking.foodValue`:
  - `rotland/src/play/items_use.rs:63-68`: passed `1.0 + self.camp.skills.get_bonus("foodValue")` for `ItemCategory::Food` into `game::apply_item_effects` (instead of `1.0`).
- `farming.cropYield`:
  - `game_camp/src/farming/rules.rs:41-49`: added `FarmRules::yield_with_bonus` applying `1.0 + crop_yield_bonus` (rounded) on top of `FarmRules::yield_for`.
  - `game_camp/src/farming/actions.rs:198-204`: read `skills.get_bonus("cropYield")` and passed it to `FarmRules::yield_with_bonus`.

### 3. Skill XP
- `combat_xp_for_kill`:
  - `rotland/src/zombies/combat_glue.rs:105-107`: added `Zombies::xp_for_kind(&self, kind: &str) -> f32` reading `data/zombies.json` `xp`.
  - `rotland/src/camp.rs:185-188`: added `Camp::award_combat_kill_xp(&mut self, base_xp: f32, headshot: bool)` calling `game::combat_xp_for_kill` and `self.skills.add_xp("combat", xp)`.
  - `rotland/src/app/frame_camp.rs:141,145`: awarded combat XP for each player kill in `z.take_kills()` (guards and companions use `hit_unclaimed` and are excluded).
- `AgilityTracker` / `add_sprint_distance`:
  - `rotland/src/play.rs:82,198`: added `agility_tracker: game::skills::AgilityTracker` on `PlayState`.
  - `rotland/src/app/frame_actors_move.rs:245-261`: tracked horizontal displacement during on-foot sprinting (`!dead && !downed && p.is_sprinting && actors.riding.is_none()`) and fed it into `ps.agility_tracker.add_sprint_distance(dist)` to award `"agility"` XP.

## Bonuses skipped
- None. All six listed bonuses (`combat.meleeDamage`, `combat.gunDamage`, `agility.staminaMax`, `agility.moveSpeed`, `cooking.foodValue`, `farming.cropYield`) were wired. Note that `cooking.foodValue` applies to all `ItemCategory::Food` items consumed via `PlayState::use_item` (consistent with `well_fed.rs` and `survival_tests.rs`, as `ItemDef` has no separate cooked-food flag).

## Tests added
- `game/tests/all/v201_wiring_tests.rs` (registered in `game/tests/all/main.rs`):
  - `selling_lowers_price_and_closed_trader_refuses`
  - `combat_melee_bonus_applies_above_base_and_unchanged_at_base`
  - `combat_gun_bonus_applies_above_base_and_unchanged_at_base`
  - `agility_stamina_max_and_move_speed_bonuses`
  - `cooking_food_value_bonus_scales_cooked_food`
  - `farming_crop_yield_bonus_scales_harvest`
  - `combat_kill_and_sprint_distance_award_skill_xp`
  - `old_saves_load_without_format_changes`
- `rotland/src/camp/tests.rs`:
  - `camp_sell_moves_stock_and_price_and_respects_closed`
  - `camp_award_combat_kill_xp_grants_body_and_headshot_xp`

## Verification
- Test count: 3271 passed (full workspace `tools/gate.sh`)
- `GATE: PASS`
