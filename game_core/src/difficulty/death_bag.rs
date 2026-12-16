//! The death bag (v3.1 K1): what the death rule took from the player lies in one bag where they fell.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::items::{Inventory, ItemStack};

/// The newest bag of lost items. Dying again replaces it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeathBag {
    pub pos: Vec3,
    pub items: Vec<ItemStack>,
}

/// What was lost by a death rule: per slot, the count that is gone from `before` to `after`.
/// A slot whose item changed or emptied loses its whole stack.
pub fn lost_stacks(before: &[Option<ItemStack>], after: &[Option<ItemStack>]) -> Vec<ItemStack> {
    let mut lost = Vec::new();
    for (i, slot) in before.iter().enumerate() {
        let Some(old) = slot else { continue };
        let kept = match after.get(i).and_then(Option::as_ref) {
            Some(new) if new.item_id == old.item_id => new.count,
            _ => 0,
        };
        let count = old.count.saturating_sub(kept);
        if count > 0 {
            lost.push(ItemStack { count, ..old.clone() });
        }
    }
    lost
}

/// Puts as many bag items back into `inv` as fit. What does not fit stays in `items`.
/// Returns how many items were taken.
pub fn take_back(items: &mut Vec<ItemStack>, inv: &mut Inventory) -> u32 {
    let mut taken = 0;
    let mut kept = Vec::new();
    for stack in items.drain(..) {
        let count = stack.count;
        let left = inv.add_stack(stack.clone());
        taken += count - left;
        if left > 0 {
            kept.push(ItemStack { count: left, ..stack });
        }
    }
    *items = kept;
    taken
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stack(id: &str, count: u32) -> ItemStack {
        ItemStack::new(id, count)
    }

    #[test]
    fn lose_all_puts_every_stack_in_the_bag() {
        let before = vec![Some(stack("bandage", 2)), None, Some(stack("fish_raw", 3))];
        let after = vec![None, None, None];
        let lost = lost_stacks(&before, &after);
        assert_eq!(lost, vec![stack("bandage", 2), stack("fish_raw", 3)]);
    }

    #[test]
    fn partial_loss_keeps_the_rest_out_of_the_bag() {
        let before = vec![Some(stack("bandage", 5))];
        let after = vec![Some(stack("bandage", 2))];
        assert_eq!(lost_stacks(&before, &after), vec![stack("bandage", 3)]);
    }

    #[test]
    fn nothing_lost_gives_an_empty_bag() {
        let before = vec![Some(stack("bandage", 5))];
        assert!(lost_stacks(&before, &before.clone()).is_empty());
    }

    #[test]
    fn take_back_fills_an_empty_bag_fully() {
        let mut inv = Inventory::with_capacity(4, 40.0);
        let mut items = vec![stack("bandage", 2), stack("fish_raw", 1)];
        let taken = take_back(&mut items, &mut inv);
        assert_eq!(taken, 3);
        assert!(items.is_empty());
        assert_eq!(inv.count("bandage"), 2);
        assert_eq!(inv.count("fish_raw"), 1);
    }

    #[test]
    fn take_back_into_a_full_bag_keeps_the_leftover() {
        let mut inv = Inventory::with_capacity(1, 40.0);
        inv.add("bandage", 999);
        let mut items = vec![stack("fish_raw", 4)];
        let taken = take_back(&mut items, &mut inv);
        assert_eq!(taken, 0);
        assert_eq!(items, vec![stack("fish_raw", 4)]);
    }
}
