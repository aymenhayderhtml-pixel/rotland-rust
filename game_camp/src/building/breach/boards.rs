//! Boarding up and repairing base parts (R84). Pure logic: the caller takes the wood out of the bag
//! using the `wood_used` / `wood` numbers returned here.

use crate::building::{BaseState, BuildConfig};

use super::config::BreachConfig;

/// Largest health a part can have: its build health plus `board_hp` for each board (boards capped).
pub fn max_hp(def_hp: f32, boards: u32, cfg: &BreachConfig) -> f32 {
    def_hp + boards.min(cfg.max_boards) as f32 * cfg.board_hp.max(0.0)
}

/// Why a boarding or repair step did not happen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BreachError {
    /// The part is missing, or the data does not allow boards / repair on it.
    NotAllowed,
    /// The door is open: close it before boarding it up.
    DoorOpen,
    /// The part already has the most boards.
    Full,
    /// Not enough wood in the bag; `cost` is what is needed.
    NeedWood { cost: u32 },
    /// The part is already at full health.
    NothingToRepair,
}

/// Result of boarding up one layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoardOutcome {
    pub wood_used: u32,
    pub boards: u32,
}

/// Result of a repair with wood.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RepairOutcome {
    pub wood_used: u32,
    pub hp_restored: f32,
}

/// Adds one board to a window or door, if the bag has `board_wood` wood. Each board adds
/// `board_hp` health and raises the maximum by the same amount.
pub fn board_up(
    base: &mut BaseState,
    build: &BuildConfig,
    cfg: &BreachConfig,
    part_id: u32,
    wood: u32,
) -> Result<BoardOutcome, BreachError> {
    let part = base.get_mut(part_id).ok_or(BreachError::NotAllowed)?;
    let def_hp = build.get(&part.part).ok_or(BreachError::NotAllowed)?.hp;
    let def_hp = build.tiers.max_hp(def_hp, part.tier_id());
    if !cfg.is_boardable(&part.part) {
        return Err(BreachError::NotAllowed);
    }
    if part.door_open {
        return Err(BreachError::DoorOpen);
    }
    if part.boards >= cfg.max_boards {
        return Err(BreachError::Full);
    }
    if wood < cfg.board_wood {
        return Err(BreachError::NeedWood { cost: cfg.board_wood });
    }
    part.boards += 1;
    let max = max_hp(def_hp, part.boards, cfg);
    part.hp = (part.hp + cfg.board_hp.max(0.0)).min(max);
    Ok(BoardOutcome { wood_used: cfg.board_wood, boards: part.boards })
}

/// Takes the top board off a part and returns the wood it gives back (`board_wood`), or `None`
/// when the part has no boards. Health is capped at the new, lower maximum.
pub fn remove_board(base: &mut BaseState, build: &BuildConfig, cfg: &BreachConfig, part_id: u32) -> Option<u32> {
    let part = base.get_mut(part_id)?;
    if part.boards == 0 {
        return None;
    }
    let def_hp = build.get(&part.part)?.hp;
    let def_hp = build.tiers.max_hp(def_hp, part.tier_id());
    part.boards -= 1;
    part.hp = part.hp.min(max_hp(def_hp, part.boards, cfg));
    Some(cfg.board_wood)
}

/// Repairs a breakable part (window, door, barricade) with wood: `repair_hp_per_wood` per wood,
/// up to the part's maximum. Uses only as much wood as the repair needs.
pub fn repair_with_wood(
    base: &mut BaseState,
    build: &BuildConfig,
    cfg: &BreachConfig,
    part_id: u32,
    wood: u32,
) -> Result<RepairOutcome, BreachError> {
    let part = base.get_mut(part_id).ok_or(BreachError::NotAllowed)?;
    let def_hp = build.get(&part.part).ok_or(BreachError::NotAllowed)?.hp;
    let def_hp = build.tiers.max_hp(def_hp, part.tier_id());
    if cfg.kind_mult(&part.part).is_none() {
        return Err(BreachError::NotAllowed);
    }
    let missing = (max_hp(def_hp, part.boards, cfg) - part.hp).max(0.0);
    if missing <= 0.0 {
        return Err(BreachError::NothingToRepair);
    }
    let per_wood = cfg.repair_hp_per_wood.max(f32::MIN_POSITIVE);
    let needed = (missing / per_wood).ceil() as u32;
    if wood == 0 {
        return Err(BreachError::NeedWood { cost: 1 });
    }
    let used = needed.min(wood);
    let restored = (used as f32 * per_wood).min(missing);
    part.hp += restored;
    Ok(RepairOutcome { wood_used: used, hp_restored: restored })
}
