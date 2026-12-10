//! The carry limit and the speed steps over it (V10 S5).
//!
//! Pure rules only: the limit is a base plus worn rig/pack capacity plus the
//! strength skill, and the walk slows (then crawls) as the bag goes over it.

use game_core::items::Inventory;

use super::config::WeightConfig;
use crate::clothing::{ClothingConfig, ClothingSlot, ClothingState};

/// How loaded the player is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarryLevel {
    /// Under the carry limit: normal walk and sprint.
    Normal,
    /// Over the limit: slower walk, no sprint.
    Heavy,
    /// Far over the limit: crawl speed.
    Crawl,
}

impl CarryLevel {
    /// 0 normal, 1 heavy, 2 crawl (for the HUD and saves).
    pub fn index(self) -> u8 {
        match self {
            Self::Normal => 0,
            Self::Heavy => 1,
            Self::Crawl => 2,
        }
    }

    /// True when the bag is over the carry limit (the HUD weight line shows).
    pub fn is_heavy(self) -> bool {
        !matches!(self, Self::Normal)
    }

    /// Short label for the bag and HUD.
    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Light",
            Self::Heavy => "Heavy",
            Self::Crawl => "Overloaded",
        }
    }
}

/// One frame's carry result: the level, the walk multiplier and whether sprint is allowed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Encumbrance {
    pub level: CarryLevel,
    pub speed_mul: f32,
    pub can_sprint: bool,
}

/// The plain numbers the carry limit needs, so the rule stays free of game state.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CarryInputs {
    /// Kg from worn rigs and carried packs.
    pub gear_kg: f32,
    /// Quick pouch slots from worn rigs and carried packs (already capped).
    pub quick_slots: usize,
    /// Levels of the strength skill.
    pub strength_level: u32,
    /// Extra kg from a meal buff (the nutrition carry bonus).
    pub extra_kg: f32,
}

/// The carry limit in kg: base + gear + strength + extra. Never below 1 kg.
pub fn carry_limit(inputs: &CarryInputs, cfg: &WeightConfig) -> f32 {
    let kg = cfg.base_kg
        + inputs.gear_kg
        + cfg.strength_kg_per_level * inputs.strength_level as f32
        + inputs.extra_kg;
    kg.max(1.0)
}

/// Walk speed and sprint from the carried weight against the limit.
pub fn evaluate(total_kg: f32, limit_kg: f32, cfg: &WeightConfig) -> Encumbrance {
    let limit = limit_kg.max(0.001);
    let ratio = total_kg.max(0.0) / limit;
    let steps = &cfg.steps;
    if ratio >= steps.crawl_at_ratio {
        Encumbrance {
            level: CarryLevel::Crawl,
            speed_mul: steps.crawl_speed_mul,
            can_sprint: false,
        }
    } else if ratio >= steps.slow_at_ratio {
        Encumbrance {
            level: CarryLevel::Heavy,
            speed_mul: steps.slow_speed_mul,
            can_sprint: false,
        }
    } else {
        Encumbrance {
            level: CarryLevel::Normal,
            speed_mul: 1.0,
            can_sprint: true,
        }
    }
}

/// Kg added by the worn clothing rigs and the packs carried in the bag.
pub fn gear_bonus_kg(
    inventory: &Inventory,
    clothing: &ClothingState,
    clothing_cfg: &ClothingConfig,
    cfg: &WeightConfig,
) -> f32 {
    let mut kg = 0.0;
    for slot in ClothingSlot::ALL {
        if let Some(id) = clothing.worn(slot)
            && let Some(def) = clothing_cfg.item(id)
        {
            kg += def.carry_kg;
        }
    }
    for (id, bonus) in &cfg.pack_kg {
        if inventory.has(id, 1) {
            kg += bonus;
        }
    }
    kg.max(0.0)
}

/// Quick pouch slots from the worn clothing rigs and the packs in the bag,
/// capped by `maxQuickSlots`.
pub fn gear_quick_slots(
    inventory: &Inventory,
    clothing: &ClothingState,
    clothing_cfg: &ClothingConfig,
    cfg: &WeightConfig,
) -> usize {
    let mut slots = 0;
    for slot in ClothingSlot::ALL {
        if let Some(id) = clothing.worn(slot)
            && let Some(def) = clothing_cfg.item(id)
        {
            slots += def.quick_slots;
        }
    }
    for (id, extra) in &cfg.pack_quick_slots {
        if inventory.has(id, 1) {
            slots += extra;
        }
    }
    slots.min(cfg.max_quick_slots)
}
