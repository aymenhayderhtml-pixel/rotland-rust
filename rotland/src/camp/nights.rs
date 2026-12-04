//! Camp nights helpers on `Camp`: bag-based wall repair and night wall/smoke look.

use super::*;

impl Camp {
    /// Repairs camp walls using wood and scrap metal from `bag`.
    /// Returns `None` when walls are level 0, already full, or no repair items exist.
    pub fn repair_walls_from_bag(&mut self, bag: &mut Inventory) -> Option<(f32, Vec<(String, u32)>)> {
        if self.upgrades.walls_level == 0 {
            return None;
        }
        let max_hp = self.effects().wall_hp_max;
        let missing = (max_hp - self.upgrades.wall_hp).max(0.0);
        if missing <= 0.0 {
            return None;
        }
        let cfg = self.nights.config();
        let taken = game::camp_nights::repair_take(
            &|id| bag.count(id),
            missing,
            &self.upgrades_config.wall_repair_hp,
            &cfg.repair_order,
            cfg.repair_per_press,
        );
        if taken.is_empty() {
            return None;
        }
        for (id, count) in &taken {
            bag.remove(id, *count);
        }
        let mats: Vec<(&str, u32)> = taken.iter().map(|(id, n)| (id.as_str(), *n)).collect();
        let restored = self.upgrades.repair_walls(&self.upgrades_config, &mats);
        Some((restored, taken))
    }

    /// Current visual wall state and siege-warning red smoke flag for the camp.
    pub fn night_look(&self) -> world::CampNightLook {
        let wall = world::WallLook::from_hp(
            self.upgrades.wall_hp,
            self.effects().wall_hp_max,
            self.nights.config().damaged_below_frac,
        );
        world::CampNightLook {
            wall,
            red_smoke: self.nights.red_smoke(),
        }
    }
}
