//! Per-frame shooting logic: cooldowns, reload, ammo use, jams, spread and hit resolution.

use game::guns::Gun;
use game::guns_fire::{fire_rays, resolve_hits_ammo, shot_noise};
use game::items::Inventory;
use game::WeaponDef;
use glam::Vec3;
use physics::PhysicsWorld;

use super::events::{ShootEvents, ShootInput};
use super::targets::TargetWorld;
use super::Shooting;

/// A reload just ended. `magazine` already holds the `taken` rounds the reload was started for; the bag
/// gives up at most what it still has. Returns (rounds the magazine keeps, rounds the bag gives up) (R57-08).
pub(super) fn reload_settle(magazine: u32, taken: u32, bag: u32) -> (u32, u32) {
    let to_take = taken.min(bag);
    (magazine - (taken - to_take), to_take)
}

/// The ammo item a weapon loads now: the chosen type at `index`, or the next one the bag still
/// holds. A weapon with no `ammoTypes` keeps its single `ammoItem`.
fn ammo_item_for(weapon: &WeaponDef, index: u8, inventory: &Inventory) -> String {
    if weapon.ammo_types.is_empty() {
        return weapon.ammo_item.clone();
    }
    let n = weapon.ammo_types.len();
    let start = index as usize % n;
    for step in 0..n {
        let item = &weapon.ammo_types[(start + step) % n];
        if inventory.count(item) > 0 {
            return item.clone();
        }
    }
    weapon.ammo_types[start].clone()
}

impl Shooting {
    /// One frame of shooting logic against any `TargetWorld` (enables pure tests without GPU).
    #[cfg(test)]
    #[allow(clippy::too_many_arguments)]
    pub fn update_targets<T: TargetWorld>(
        &mut self,
        dt: f32,
        input: ShootInput,
        weapon: &WeaponDef,
        eye: Vec3,
        aim_dir: Vec3,
        inventory: &mut Inventory,
        targets: &mut T,
        physics: &PhysicsWorld,
    ) -> ShootEvents {
        let ammo = game::AmmoRegistry::from_repo().unwrap_or_default();
        self.update_targets_with_wear(
            dt,
            input,
            weapon,
            eye,
            aim_dir,
            inventory,
            targets,
            physics,
            1.0,
            &game::WearConfig::default(),
            &ammo,
        )
    }

    /// One frame of shooting logic with weapon condition wear, jams, broken gating, and spread scaling.
    #[allow(clippy::too_many_arguments)]
    pub fn update_targets_with_wear<T: TargetWorld>(
        &mut self,
        dt: f32,
        input: ShootInput,
        weapon: &WeaponDef,
        eye: Vec3,
        aim_dir: Vec3,
        inventory: &mut Inventory,
        targets: &mut T,
        physics: &PhysicsWorld,
        condition: f32,
        wear_cfg: &game::WearConfig,
        ammo: &game::AmmoRegistry,
    ) -> ShootEvents {
        let ammo_item = ammo_item_for(weapon, input.ammo_index, inventory);
        let ammo_def = ammo.get(&ammo_item).cloned();
        if weapon.is_bow() {
            let spare_in_bag = inventory.count(&ammo_item);
            return ShootEvents {
                ammo: (spare_in_bag, u32::MAX),
                ..Default::default()
            };
        }

        if weapon.is_throwable() {
            let count = inventory.count(&weapon.id);
            return ShootEvents {
                ammo: (count, u32::MAX),
                ..Default::default()
            };
        }

        if !weapon.is_gun() {
            return ShootEvents::default();
        }

        // Switching weapons cancels any reload in progress on the previous weapon
        if let Some(prev_id) = &self.active_weapon
            && prev_id != &weapon.id
            && let Some(prev_gun) = self.guns.get_mut(prev_id)
        {
            prev_gun.cancel_reload();
        }
        self.active_weapon = Some(weapon.id.clone());

        let gun = self
            .guns
            .entry(weapon.id.clone())
            .or_insert_with(|| Gun::new(weapon.magazine_size));
        let cd = self.shot_cooldowns.entry(weapon.id.clone()).or_insert(0.0);
        *cd = (*cd - dt).max(0.0);

        // Advance cooldown and reload timer
        if let Some(done) = gun.update(dt)
            && done.rounds_taken > 0
        {
            let available = inventory.count(&ammo_item);
            let (keep, to_take) = reload_settle(gun.rounds(), done.rounds_taken, available);
            if to_take > 0 {
                inventory.remove(&ammo_item, to_take);
            }
            // The gun already counted every round: give back the ones the bag no longer held (R57-08)
            if keep != gun.rounds() {
                *gun = Gun::new(keep);
            }
        }

        let mut events = ShootEvents::default();
        let spare_in_bag = inventory.count(&ammo_item);

        // 1. Manual reload requested
        if input.reload_pressed && gun.start_reload(weapon, spare_in_bag) {
            events.reload_started = true;
        }

        // 2. Firing request: auto weapons fire while held, semi only on trigger press
        let wants_fire = if weapon.auto {
            input.fire_pressed || input.fire_held
        } else {
            input.fire_pressed
        };

        if wants_fire && !gun.is_reloading() {
            if game::is_broken(condition) {
                events.broken = true;
                if input.fire_pressed {
                    events.empty_click = true;
                }
            } else if gun.rounds() == 0 {
                if spare_in_bag == 0 {
                    // Empty with no spares: swung like a club instead of clicking (GunHandler.cs line 263)
                    events.bash = true;
                } else {
                    // Dry fire click, automatically starts reload if ammo is in the bag (GunHandler.cs line 144)
                    events.empty_click = true;
                    if gun.start_reload(weapon, spare_in_bag) {
                        events.reload_started = true;
                    }
                }
            } else if *cd <= 0.0 && game::jam_roll(condition, wear_cfg, || self.rng.next_f32()) {
                *cd = weapon.fire_interval;
                events.jammed = true;
                events.empty_click = true;
            } else if gun.try_fire(weapon, input.fire_pressed, input.fire_held) {
                *cd = weapon.fire_interval;
                let mut shot_weapon = weapon.clone();
                let sm = game::spread_mult(condition, wear_cfg);
                shot_weapon.spread_hip_deg *= sm;
                shot_weapon.spread_aim_deg *= sm;
                // V10 C3: the loaded ammo changes damage, pellet count and range
                if let Some(a) = ammo_def.as_ref() {
                    shot_weapon.damage = a.damage(shot_weapon.damage);
                    shot_weapon.pellets = a.pellets_or(shot_weapon.pellets);
                    shot_weapon.range = a.range(shot_weapon.range);
                }

                events.shots_fired += 1;
                events.fired_weapon = Some(shot_weapon.id.clone());
                crate::ctl::push_event(&format!("shot {} fired", shot_weapon.id));
                events.noise = Some(shot_noise(&shot_weapon, eye));

                let rays = fire_rays(&shot_weapon, eye, aim_dir, input.aiming, &mut self.rng);
                let target_list = targets.gun_targets();
                let hits = resolve_hits_ammo(&rays, &shot_weapon, &target_list, physics, shot_weapon.range, ammo_def.as_ref());

                for hit in hits {
                    if hit.target.is_none() {
                        events.impacts.push(super::events::ShotImpact { point: hit.point, normal: hit.normal });
                    }
                    if let (Some(target_id), Some(mut damage)) = (hit.target, hit.damage) {
                        events.hits += 1;
                        damage.source = Some(1);
                        let knockback = Vec3::new(damage.direction.x, 0.0, damage.direction.z)
                            .normalize_or_zero()
                            * shot_weapon.knockback;
                        let (amount, who) = (damage.amount, shot_weapon.id.clone());
                        let killed = targets.hit(target_id, damage, knockback);
                        crate::ctl::push_event(&format!("shot {who} hit {target_id} for {amount:.0}{}", if killed { ", KILL" } else { "" }));
                        if killed {
                            events.kills += 1;
                        }
                    }
                }
            }
        }

        let final_spare = inventory.count(&ammo_item);
        events.ammo = (gun.rounds(), final_spare);

        events
    }
}

#[cfg(test)]
mod tests {
    use game::guns_fire::GunTarget;
    use game::items::Inventory;
    use game::DamageInfo;
    use glam::Vec3;

    use super::super::targets::{TargetWorld, HEAD_HEIGHT_OFFSET, HEAD_RADIUS};
    use crate::combat::test_helpers::{flat_world, load_weapons};
    use super::{ShootInput, Shooting};
    use crate::zombies::BODY_RADIUS;

    struct CaptureTarget {
        pos: Vec3,
        last_source: Option<Option<u64>>,
    }

    impl TargetWorld for CaptureTarget {
        fn gun_targets(&self) -> Vec<GunTarget> {
            vec![GunTarget {
                id: 101,
                position: self.pos,
                body_radius: BODY_RADIUS,
                head_center: self.pos + Vec3::Y * HEAD_HEIGHT_OFFSET,
                head_radius: HEAD_RADIUS,
                headshots: true,
            }]
        }

        fn hit(&mut self, _id: u64, damage: DamageInfo, _knockback: Vec3) -> bool {
            self.last_source = Some(damage.source);
            false
        }
    }

    #[test]
    fn zombie_flash_shooting_sets_player_source() {
        let registry = load_weapons();
        let pistol = registry.get("pistol").expect("pistol def");
        let physics = flat_world();
        let mut shooting = Shooting::default();
        let mut inventory = Inventory::new();
        inventory.add("pistol_ammo", 12);
        let mut target = CaptureTarget {
            pos: Vec3::new(0.0, 0.0, -5.0),
            last_source: None,
        };
        let input = ShootInput {
            fire_pressed: true,
            aiming: true,
            ..Default::default()
        };
        let ev = shooting.update_targets(
            0.0,
            input,
            pistol,
            Vec3::new(0.0, 1.65, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            &mut inventory,
            &mut target,
            &physics,
        );
        assert_eq!(ev.hits, 1);
        assert_eq!(target.last_source, Some(Some(1)));
    }

    #[test]
    fn loop_fix_reload_adds_no_more_than_the_bag_holds() {
        use super::reload_settle;
        // Full bag: every round the reload took stays in the magazine and leaves the bag
        assert_eq!(reload_settle(30, 12, 50), (30, 12));
        // The bag ran short during the reload: only what it still holds is kept
        assert_eq!(reload_settle(30, 12, 5), (23, 5));
        // Bag empty at the end: the magazine gives back the whole reload
        assert_eq!(reload_settle(30, 12, 0), (18, 0));
    }
}
