//! Motor boat repair with items from the bag. The caller removes the items `try_repair` returns.

use super::motor_config::MotorConfig;
use super::motor_state::MotorState;

/// What the prompt should show. A wreck needs all of `repairStart`. A repaired but damaged boat
/// needs one item from `repairItems` (each listed with count 1). Otherwise nothing.
pub fn repair_cost(state: &MotorState, cfg: &MotorConfig) -> Vec<(String, u32)> {
    if state.is_wrecked() {
        cfg.repair_start
            .iter()
            .map(|(item, n)| (item.clone(), *n))
            .collect()
    } else if state.health < cfg.max_health {
        cfg.repair_items
            .iter()
            .map(|r| (r.item.clone(), 1))
            .collect()
    } else {
        Vec::new()
    }
}

/// Repairs the boat if the bag (`have` gives the count of an item) holds what is needed.
/// Returns the items to remove from the bag, or `None` with nothing changed.
/// A wreck takes all of `repairStart` and gets `startRepairHealth`. A damaged boat takes one
/// item: the first of `repairItems` the bag holds (scrap metal first, then car parts).
pub fn try_repair(
    state: &mut MotorState,
    have: &dyn Fn(&str) -> u32,
    cfg: &MotorConfig,
) -> Option<Vec<(String, u32)>> {
    if state.is_wrecked() {
        let all_there = cfg
            .repair_start
            .iter()
            .all(|(item, n)| have(item) >= *n);
        if !all_there {
            return None;
        }
        state.repaired = true;
        state.health = cfg.start_repair_health.min(cfg.max_health);
        return Some(cfg.repair_start.iter().map(|(i, n)| (i.clone(), *n)).collect());
    }
    if state.health >= cfg.max_health {
        return None;
    }
    let item = cfg.repair_items.iter().find(|r| have(&r.item) >= 1)?;
    state.health = (state.health + item.health).min(cfg.max_health);
    Some(vec![(item.item.clone(), 1)])
}
