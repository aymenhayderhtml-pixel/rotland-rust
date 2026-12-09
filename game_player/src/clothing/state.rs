//! What the player is wearing and how wet each layer is (V10 S2). Pure state.

use game_core::items::Inventory;

use super::{config::ClothingConfig, slots::ClothingSlot};

/// What happened when a bag item was put on.
#[derive(Clone, Debug, PartialEq)]
pub enum EquipOutcome {
    /// Worn now. `replaced` is the item that came off (if any).
    Equipped { item: String, replaced: Option<String> },
    /// The item is not clothing.
    NotClothing,
    /// The bag slot was empty.
    NoItem,
    /// The old layer could not go back into the bag.
    NoRoom(String),
}

/// The seven worn layers and their wetness (0 dry .. 1 soaked).
#[derive(Clone, Debug, PartialEq)]
pub struct ClothingState {
    pub(super) worn: [Option<String>; ClothingSlot::COUNT],
    pub(super) wet: [f32; ClothingSlot::COUNT],
}

impl Default for ClothingState {
    fn default() -> Self {
        Self {
            worn: Default::default(),
            wet: [0.0; ClothingSlot::COUNT],
        }
    }
}

impl ClothingState {
    /// Nothing worn, everything dry.
    pub fn new() -> Self {
        Self::default()
    }

    /// The item id worn on one layer.
    pub fn worn(&self, slot: ClothingSlot) -> Option<&str> {
        self.worn[slot.index()].as_deref()
    }

    /// Wetness of one layer (0..1).
    pub fn wetness(&self, slot: ClothingSlot) -> f32 {
        self.wet[slot.index()]
    }

    /// How many layers are worn.
    pub fn worn_count(&self) -> usize {
        self.worn.iter().flatten().count()
    }

    /// Puts an item on a layer and returns what was there before. Wetness stays on
    /// the layer (the new item gets just as wet as the old one was).
    pub fn equip(&mut self, slot: ClothingSlot, item_id: &str) -> Option<String> {
        self.worn[slot.index()].replace(item_id.to_string())
    }

    /// Takes a layer off (and dries it). Returns the item id.
    pub fn unequip(&mut self, slot: ClothingSlot) -> Option<String> {
        let old = self.worn[slot.index()].take();
        if old.is_some() {
            self.wet[slot.index()] = 0.0;
        }
        old
    }

    /// True when the item id is worn on any layer.
    pub fn is_worn(&self, item_id: &str) -> bool {
        self.worn.iter().flatten().any(|id| id == item_id)
    }

    /// Puts one item from a bag slot on. The item leaves the bag; the replaced item goes back in.
    pub fn equip_from_bag(
        &mut self,
        bag_slot: usize,
        inventory: &mut Inventory,
        cfg: &ClothingConfig,
    ) -> EquipOutcome {
        let Some(stack) = inventory.slot(bag_slot) else {
            return EquipOutcome::NoItem;
        };
        let item_id = stack.item_id.clone();
        let Some(def) = cfg.item(&item_id) else {
            return EquipOutcome::NotClothing;
        };
        let slot = def.slot;
        inventory.remove_from_slot(bag_slot, 1);
        let replaced = self.equip(slot, &item_id);
        if let Some(old) = &replaced
            && inventory.add(old, 1) > 0
        {
            // No room for the old layer: put everything back as it was.
            self.equip(slot, old);
            inventory.add(&item_id, 1);
            return EquipOutcome::NoRoom(old.clone());
        }
        EquipOutcome::Equipped { item: item_id, replaced }
    }

    /// Takes a layer off into the bag. Returns the item id, or None when the layer was
    /// empty or the bag has no room (the item stays worn then).
    pub fn unequip_to_bag(&mut self, slot: ClothingSlot, inventory: &mut Inventory) -> Option<String> {
        let item_id = self.unequip(slot)?;
        if inventory.add(&item_id, 1) > 0 {
            self.equip(slot, &item_id);
            return None;
        }
        Some(item_id)
    }
}
