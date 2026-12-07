use super::*;

/// The food items in the bag (the scripted run counts what it used from this).
pub fn food_count(bag: &Inventory, food: &[String]) -> u32 {
    food.iter().map(|id| bag.count(id)).sum()
}

/// Distance outside the camp's square clear zone (0 inside it).
pub(super) fn box_dist(p: Vec3, camp: Vec2) -> f32 {
    (p.x - camp.x).abs().max((p.z - camp.y).abs())
}
