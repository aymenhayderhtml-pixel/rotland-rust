//! Targets for shooting: the zombie head/body geometry and the `TargetWorld` trait that gun hits go through.

use game::guns_fire::GunTarget;
use game::DamageInfo;
use glam::Vec3;

use crate::zombies::{Zombies, BODY_RADIUS};

/// Height of the zombie's head centre relative to its feet (metres).
pub const HEAD_HEIGHT_OFFSET: f32 = 1.65;
/// Radius of the head sphere target (metres).
pub const HEAD_RADIUS: f32 = 0.14;

/// Abstraction over zombie target querying and damage application.
/// Allows unit testing without needing a GPU device for `Zombies`.
pub trait TargetWorld {
    fn gun_targets(&self) -> Vec<GunTarget>;
    fn hit(&mut self, id: u64, damage: DamageInfo, knockback: Vec3) -> bool;
}

impl TargetWorld for Zombies {
    fn gun_targets(&self) -> Vec<GunTarget> {
        let cr = &self.tactics_cfg.crawler;
        self.list
            .iter()
            .filter(|z| !z.health.is_dead())
            .map(|z| {
                if z.brain.is_crawler() {
                    GunTarget {
                        id: z.id,
                        position: z.position,
                        body_radius: cr.hitbox_radius_m,
                        head_center: z.position + Vec3::Y * cr.hitbox_height_m,
                        head_radius: cr.head_radius_m,
                        headshots: true,
                    }
                } else {
                    GunTarget {
                        id: z.id,
                        position: z.position,
                        body_radius: BODY_RADIUS,
                        head_center: z.position + Vec3::Y * HEAD_HEIGHT_OFFSET,
                        head_radius: HEAD_RADIUS,
                        headshots: true,
                    }
                }
            })
            .collect()
    }

    fn hit(&mut self, id: u64, damage: DamageInfo, knockback: Vec3) -> bool {
        self.hit(id, damage, knockback)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::zombie::ZombieDefs;
    use game::guns_fire::resolve_hits;
    use game::guns_fire::Ray;
    use physics::PhysicsWorld;

    #[test]
    fn crawler_has_lower_hitbox_and_avoids_chest_high_shots() {
        let defs = ZombieDefs::load_default().expect("zombies.json");
        let mut zombies = Zombies::new_for_test(defs, 0.12);
        let physics = PhysicsWorld::new();
        zombies.spawn_kind("walker", Vec3::new(0.0, 0.0, -10.0));
        zombies.spawn_kind("crawler", Vec3::new(2.0, 0.0, -10.0));

        let targets = zombies.gun_targets();
        assert_eq!(targets.len(), 2);
        let walker_t = &targets[0];
        let crawler_t = &targets[1];
        assert!(crawler_t.head_center.y < 0.7, "crawler head must stay low: {}", crawler_t.head_center.y);
        assert!(crawler_t.body_radius < walker_t.body_radius);

        let weapon = game::WeaponDef {
            damage: 30.0,
            headshot_multiplier: 2.0,
            range: 60.0,
            ..Default::default()
        };
        // Chest-high shot at crawler (y = 1.2) misses; low shot (y = 0.35) hits.
        let high_ray = [Ray { origin: Vec3::new(2.0, 1.2, 0.0), dir: Vec3::NEG_Z }];
        assert!(resolve_hits(&high_ray, &weapon, &targets, &physics, 60.0).is_empty());
        let low_ray = [Ray { origin: Vec3::new(2.0, 0.35, 0.0), dir: Vec3::NEG_Z }];
        let hits = resolve_hits(&low_ray, &weapon, &targets, &physics, 60.0);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].target, Some(crawler_t.id));
    }
}
