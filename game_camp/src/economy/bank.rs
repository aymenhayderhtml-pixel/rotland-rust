use std::sync::Arc;
use crate::economy::wallet::Wallet;
use game_core::items::{Inventory, InventorySaveData, ItemRegistry};
pub const BANK_SAVE_ID: &str = "bank";
/// Weight cap for the bank. Large but small enough that arithmetic in Inventory stays safe.
pub const BANK_MAX_WEIGHT: f32 = 100000.0;
pub const DEFAULT_BANK_SLOTS: usize = 40;
/// The bank: item slots with no practical weight limit and a dollar balance.
/// Port of `scripts/Economy/Bank.cs` (SaveId: "bank").
#[derive(Clone, Debug)]
pub struct Bank {
    items: Inventory,
    dollars: i32,
}
impl Default for Bank {
    fn default() -> Self {
        Self::new()
    }
}
impl Bank {
    /// Creates a bank with default 40 slots, BANK_MAX_WEIGHT, and shared item registry.
    ///
    /// Note: Prefer `Bank::with_registry(registry)` to pass an explicit registry.
    pub fn new() -> Self {
        Self::with_registry(ItemRegistry::shared())
    }
    /// Creates a bank with the given ItemRegistry and default slot count.
    pub fn with_registry(registry: Arc<ItemRegistry>) -> Self {
        Self::with_slots_and_registry(DEFAULT_BANK_SLOTS, registry)
    }
    /// Creates a bank with custom slots and an explicit ItemRegistry.
    pub fn with_slots_and_registry(slots: usize, registry: Arc<ItemRegistry>) -> Self {
        let items = Inventory::with_capacity_and_registry(slots, BANK_MAX_WEIGHT, registry);
        Self { items, dollars: 0 }
    }
    pub fn items(&self) -> &Inventory {
        &self.items
    }
    pub fn items_mut(&mut self) -> &mut Inventory {
        &mut self.items
    }
    pub fn dollars(&self) -> i32 {
        self.dollars
    }
    /// Moves items from a bag slot into the bank. Count 0 moves the whole stack. Returns how many moved.
    /// // Godot: Bank.cs MoveToBank
    pub fn move_to_bank(&mut self, bag: &mut Inventory, bag_slot: usize, count: u32) -> u32 {
        transfer_slot(bag, &mut self.items, bag_slot, count)
    }
    /// Moves items from a bank slot back into the bag. Count 0 moves the whole stack. Returns how many moved.
    /// // Godot: Bank.cs MoveToBag
    pub fn move_to_bag(&mut self, bag: &mut Inventory, bank_slot: usize, count: u32) -> u32 {
        transfer_slot(&mut self.items, bag, bank_slot, count)
    }
    /// Grows or shrinks the vault to `slots` slots (storage furniture adds slots).
    /// Shrinking never drops items. Returns the resulting slot count.
    pub fn set_slot_count(&mut self, slots: usize) -> usize {
        self.items.resize_slots(slots)
    }
    /// Moves up to `count` of `item` from the vault into the bag. Returns how many moved.
    pub fn top_up(&mut self, bag: &mut Inventory, item: &str, count: u32) -> u32 {
        let mut moved = 0;
        let mut left = count;
        while left > 0 {
            let Some(slot) = self
                .items
                .slots()
                .iter()
                .position(|s| s.as_ref().is_some_and(|st| st.item_id == item))
            else {
                break;
            };
            let n = self.move_to_bag(bag, slot, left);
            if n == 0 {
                break;
            }
            moved += n;
            left -= n;
        }
        moved
    }
    /// Moves dollars from the wallet into the bank. Returns how much was deposited.
    /// // Godot: Bank.cs Deposit
    pub fn deposit(&mut self, wallet: &mut Wallet, amount: i32) -> i32 {
        let n = amount.min(wallet.dollars());
        if n <= 0 || !wallet.try_spend(n) {
            return 0;
        }
        self.dollars = self.dollars.saturating_add(n);
        n
    }
    /// Moves dollars from the bank to the wallet. Returns how much was withdrawn.
    /// // Godot: Bank.cs Withdraw
    pub fn withdraw(&mut self, wallet: &mut Wallet, amount: i32) -> i32 {
        let n = amount.min(self.dollars);
        if n <= 0 {
            return 0;
        }
        self.dollars -= n;
        wallet.add(n);
        n
    }
    /// Serializes bank state using Godot save keys ("items" and "dollars").
    /// // Godot: Bank.cs Save
    pub fn to_save(&self) -> serde_json::Value {
        serde_json::json!({
            "items": serde_json::to_value(self.items.save()).unwrap_or_default(),
            "dollars": self.dollars
        })
    }
    /// Restores bank state from Godot save data.
    /// // Godot: Bank.cs Load
    pub fn from_save(&mut self, data: &serde_json::Value) {
        if let Some(items_val) = data.get("items")
            && let Ok(save_data) = serde_json::from_value::<InventorySaveData>(items_val.clone())
        {
            self.items.load_save(&save_data);
        }
        self.dollars = data
            .get("dollars")
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
            .max(0) as i32;
    }
    /// Creates a Bank instance from Godot save data.
    pub fn from_save_value(
        data: &serde_json::Value,
        registry: Arc<ItemRegistry>,
        bank_slots: usize,
    ) -> Self {
        let mut bank = Self::with_slots_and_registry(bank_slots, registry);
        bank.from_save(data);
        bank
    }
}
fn transfer_slot(src: &mut Inventory, dst: &mut Inventory, slot: usize, count: u32) -> u32 {
    let Some(stack) = src.slot(slot) else {
        return 0;
    };
    let mut moving = stack.clone();
    moving.count = if count == 0 {
        stack.count
    } else {
        count.min(stack.count)
    };
    if moving.count == 0 {
        return 0;
    }
    let wanted = moving.count;
    // Add first, keeping wear and mods: whatever does not fit stays in the source slot.
    let leftover = dst.add_stack(moving);
    let moved = wanted - leftover;
    if moved > 0 {
        src.remove_from_slot(slot, moved);
    }
    moved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bank_slot_count_grows_and_shrinks_but_keeps_items() {
        use game_core::items::ItemStack;

        let mut bank = Bank::with_slots_and_registry(2, ItemRegistry::shared());
        assert_eq!(bank.set_slot_count(4), 4);
        assert_eq!(bank.items().slot_count(), 4);
        bank.items_mut().slots_mut()[3] = Some(ItemStack::new("wood", 3));
        // A slot holding items is never cut away.
        assert_eq!(bank.set_slot_count(1), 4);
        assert_eq!(bank.items().count("wood"), 3);
        // Once the slot is empty, the extra slots do shrink.
        let mut bag = Inventory::with_capacity(4, 100.0);
        bank.move_to_bag(&mut bag, 3, 0);
        assert_eq!(bank.set_slot_count(1), 1);
    }

    #[test]
    fn bank_top_up_moves_items_into_the_bag() {
        let mut bank = Bank::with_slots_and_registry(2, ItemRegistry::shared());
        bank.items_mut().add("wood", 5);
        let mut bag = Inventory::with_capacity(4, 100.0);
        assert_eq!(bank.top_up(&mut bag, "wood", 3), 3);
        assert_eq!(bag.count("wood"), 3);
        assert_eq!(bank.items().count("wood"), 2);
        assert_eq!(bank.top_up(&mut bag, "cloth", 3), 0);
    }

    #[test]
    fn bank_top_up_stops_when_the_bag_is_full() {
        let mut bank = Bank::with_slots_and_registry(2, ItemRegistry::shared());
        bank.items_mut().add("wood", 5);
        let mut bag = Inventory::with_capacity(1, 100.0);
        bag.add("cloth", 1);
        assert_eq!(bank.top_up(&mut bag, "wood", 5), 0);
        assert_eq!(bank.items().count("wood"), 5);
    }
}
