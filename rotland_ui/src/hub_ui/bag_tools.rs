//! Bag quality-of-life (V10 P5): sort, search filter, quick-stack into a chest,
//! and three loadout slots (hotbar + worn items, re-equipped from the bag in one click).
//! Pure logic on `Inventory`; the hub only emits `HubAction::BagTool` and the caller applies it.

use serde::{Deserialize, Serialize};

use game::clothing::ClothingSlot;
use game::{Inventory, ItemStack, HOTBAR_SIZE};

/// How many loadout slots the bag screen shows.
pub const LOADOUT_SLOTS: usize = 3;

/// A button press on the bag toolbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BagTool {
    /// Sort the bag by item type, then name.
    Sort,
    /// Move bag stacks whose item is already in the open chest into it.
    QuickStack,
    /// Save the current hotbar and worn items into loadout slot `n` (0-based).
    SaveLoadout(usize),
    /// Re-equip loadout slot `n` (0-based) from the bag.
    ApplyLoadout(usize),
}

/// One saved loadout: item ids for bag slots 0..HOTBAR_SIZE, and (slot id, item id) worn pairs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Loadout {
    pub hotbar: Vec<Option<String>>,
    pub worn: Vec<(String, String)>,
}

/// The three loadout slots. Save key `loadouts` (see `to_save` / `from_save`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BagLoadouts {
    pub slots: [Option<Loadout>; LOADOUT_SLOTS],
}

impl BagLoadouts {
    /// The loadout in slot `index`, if one is saved.
    pub fn get(&self, index: usize) -> Option<&Loadout> {
        self.slots.get(index).and_then(|s| s.as_ref())
    }

    /// Stores a loadout in slot `index`. Out-of-range indexes are ignored.
    pub fn save(&mut self, index: usize, loadout: Loadout) {
        if let Some(slot) = self.slots.get_mut(index) {
            *slot = Some(loadout);
        }
    }

    /// JSON for the save file. Falls back to null if serializing fails.
    pub fn to_save(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }

    /// Reads loadouts back from the save file; anything broken gives empty slots.
    pub fn from_save(value: &serde_json::Value) -> Self {
        serde_json::from_value(value.clone()).unwrap_or_default()
    }
}

/// Sorts the bag by item category, then by display name, then by id. Empty slots go last.
pub fn sort_bag(inv: &mut Inventory) {
    let mut stacks: Vec<ItemStack> = inv.slots().iter().flatten().cloned().collect();
    let key = |s: &ItemStack| -> (String, String, String) {
        match inv.registry().try_get(&s.item_id) {
            Some(def) => (def.category.as_str().to_string(), def.name.clone(), s.item_id.clone()),
            None => (String::from("zz"), s.item_id.clone(), s.item_id.clone()),
        }
    };
    stacks.sort_by_key(|s| key(s));
    let slots = inv.slots_mut();
    for slot in slots.iter_mut() {
        *slot = None;
    }
    for (i, stack) in stacks.into_iter().enumerate() {
        slots[i] = Some(stack);
    }
    inv.set_changed();
}

/// Moves every bag stack whose item is already in `chest` into the chest, as far as it fits.
/// Returns how many items moved. Anything that does not fit stays in the bag.
pub fn quick_stack(bag: &mut Inventory, chest: &mut Inventory) -> u32 {
    let mut moved = 0;
    for i in 0..bag.slot_count() {
        let Some(stack) = bag.slot(i) else { continue };
        let id = stack.item_id.clone();
        let count = stack.count;
        if chest.count(&id) == 0 {
            continue;
        }
        let left = chest.add(&id, count);
        let took = count - left;
        if took > 0 {
            bag.remove_from_slot(i, took);
            moved += took;
        }
    }
    moved
}

/// True when the item matches the search text (case ignored, matches name or id).
/// An empty search matches everything.
pub fn matches_search(query: &str, name: &str, item_id: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    name.to_lowercase().contains(&q) || item_id.to_lowercase().contains(&q)
}

/// Captures the current hotbar slots (bag slots 0..HOTBAR_SIZE) and the given worn pairs.
pub fn capture(inv: &Inventory, worn: Vec<(String, String)>) -> Loadout {
    let hotbar = (0..HOTBAR_SIZE)
        .map(|i| inv.slot(i).map(|s| s.item_id.clone()))
        .collect();
    Loadout { hotbar, worn }
}

/// Puts the saved hotbar items back into bag slots 0..HOTBAR_SIZE by swapping slots.
/// Returns how many saved hotbar items are no longer in the bag.
pub fn apply_hotbar(loadout: &Loadout, inv: &mut Inventory) -> usize {
    let mut missing = 0;
    for (i, want) in loadout.hotbar.iter().enumerate().take(HOTBAR_SIZE) {
        let Some(id) = want else { continue };
        if inv.slot(i).is_some_and(|s| &s.item_id == id) {
            continue;
        }
        match bag_slot_of(inv, id, i) {
            Some(j) => inv.swap_slots(i, j),
            None => missing += 1,
        }
    }
    missing
}

/// The worn pairs of a loadout that are in the bag right now, as (bag slot, clothing layer).
/// The caller puts each one on with `ClothingState::equip_from_bag`, in the order given.
pub fn worn_plan(loadout: &Loadout, inv: &Inventory) -> Vec<(usize, ClothingSlot)> {
    let mut plan = Vec::new();
    for (slot_id, item_id) in &loadout.worn {
        let Some(layer) = ClothingSlot::from_id(slot_id) else { continue };
        if let Some(j) = bag_slot_of(inv, item_id, usize::MAX) {
            plan.push((j, layer));
        }
    }
    plan
}

/// The first bag slot holding `item_id`, skipping `avoid` (use `usize::MAX` to skip nothing).
fn bag_slot_of(inv: &Inventory, item_id: &str, avoid: usize) -> Option<usize> {
    (0..inv.slot_count())
        .filter(|&j| j != avoid)
        .find(|&j| inv.slot(j).is_some_and(|s| s.item_id == item_id))
}

#[cfg(test)]
mod tests {
    use super::matches_search;

    #[test]
    fn search_matches_name_or_id() {
        assert!(matches_search("", "Medkit", "medkit"), "an empty search matches all");
        assert!(matches_search("med", "Medkit", "medkit"));
        assert!(matches_search("KIT", "Medkit", "medkit"), "case is ignored");
        assert!(matches_search(" med ", "Medkit", "medkit"), "spaces are trimmed");
        assert!(matches_search("mq_hosp", "Admission sheet", "mq_hosp_1"));
        assert!(!matches_search("apple", "Medkit", "medkit"));
    }
}
