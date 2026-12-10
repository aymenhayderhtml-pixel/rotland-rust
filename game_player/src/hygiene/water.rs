//! Drinking dirty water: boil it, filter it, or risk getting sick.

/// Item id of the dirty water from rivers and lakes.
pub const DIRTY_WATER_ITEM: &str = "dirty_water";
/// Item id of clean water after boiling or filtering.
pub const BOILED_WATER_ITEM: &str = "boiled_water";

/// What drinking a water item does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrinkOutcome {
    /// Not dirty water: the normal drink rules apply.
    NotWater,
    /// A fire is near: turn it into clean water instead of drinking it.
    Boil,
    /// A water filter is carried: turn it into clean water instead of drinking it.
    Filtered,
    /// Drink it and roll the sickness chance.
    Risky,
}

/// Decides what happens when `item_id` is drunk: dirty water is clean near a fire or with a
/// filter, otherwise it may make the player sick.
pub fn drink_outcome(item_id: &str, near_fire: bool, has_filter: bool) -> DrinkOutcome {
    if item_id != DIRTY_WATER_ITEM {
        return DrinkOutcome::NotWater;
    }
    if near_fire {
        DrinkOutcome::Boil
    } else if has_filter {
        DrinkOutcome::Filtered
    } else {
        DrinkOutcome::Risky
    }
}
