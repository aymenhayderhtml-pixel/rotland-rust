//! Chest supplies near a bench: which storage is in range and how many of an
//! item the bag plus those chests hold.
//!
//! The camp bank is the chest (storage furniture adds slots to it), so the game
//! passes the bank's inventory with the camp centre as its spot.

use glam::Vec3;
use game_core::items::Inventory;

/// One chest: where it stands and what it holds.
#[derive(Clone, Copy, Debug)]
pub struct ChestSupply<'a> {
    /// Where the chest is in the world (the camp centre for the bank).
    pub at: Vec3,
    /// The items inside.
    pub items: &'a Inventory,
}

/// The chests within `range_m` of the bench, nearest first is not needed: order is kept.
pub fn nearby_chests<'a>(
    bench: Vec3,
    range_m: f32,
    chests: impl IntoIterator<Item = ChestSupply<'a>>,
) -> Vec<ChestSupply<'a>> {
    if !range_m.is_finite() || range_m < 0.0 {
        return Vec::new();
    }
    chests
        .into_iter()
        .filter(|c| c.at.distance(bench) <= range_m)
        .collect()
}

/// How many of `item` the bag and the chests hold together.
pub fn total_count(item: &str, bag: Option<&Inventory>, chests: &[ChestSupply<'_>]) -> u32 {
    let in_bag = bag.map_or(0, |b| b.count(item));
    let in_chests: u32 = chests.iter().map(|c| c.items.count(item)).sum();
    in_bag.saturating_add(in_chests)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chest(item: &str, count: u32) -> Inventory {
        let mut inv = Inventory::with_capacity(4, 1000.0);
        inv.add(item, count);
        inv
    }

    #[test]
    fn nearby_keeps_only_chests_in_range() {
        let near = chest("wood", 5);
        let far = chest("wood", 50);
        let chests = [
            ChestSupply { at: Vec3::new(3.0, 0.0, 0.0), items: &near },
            ChestSupply { at: Vec3::new(30.0, 0.0, 0.0), items: &far },
            // exactly on the range counts
            ChestSupply { at: Vec3::new(10.0, 0.0, 0.0), items: &near },
        ];
        let kept = nearby_chests(Vec3::ZERO, 10.0, chests);
        assert_eq!(kept.len(), 2);
        assert_eq!(total_count("wood", None, &kept), 10);
    }

    #[test]
    fn total_count_adds_bag_and_chests() {
        let a = chest("wood", 5);
        let b = chest("wood", 7);
        let mut bag = Inventory::with_capacity(4, 100.0);
        bag.add("wood", 3);
        let chests = [
            ChestSupply { at: Vec3::ZERO, items: &a },
            ChestSupply { at: Vec3::ZERO, items: &b },
        ];
        assert_eq!(total_count("wood", Some(&bag), &chests), 15);
        assert_eq!(total_count("cloth", Some(&bag), &chests), 0);
    }

    #[test]
    fn no_chests_means_only_the_bag() {
        let mut bag = Inventory::with_capacity(4, 100.0);
        bag.add("cloth", 2);
        assert_eq!(total_count("cloth", Some(&bag), &[]), 2);
        assert_eq!(total_count("cloth", None, &[]), 0);
    }

    #[test]
    fn bad_range_keeps_nothing() {
        let c = chest("wood", 1);
        let chests = [ChestSupply { at: Vec3::ZERO, items: &c }];
        assert!(nearby_chests(Vec3::ZERO, -1.0, chests).is_empty());
        assert!(nearby_chests(Vec3::ZERO, f32::NAN, chests).is_empty());
    }
}
