//! The gun in hand: firing, reloading and aiming each frame.

use super::PlayState;
use glam::Vec3;
use physics::PhysicsWorld;

use crate::shooting::{ShootEvents, ShootInput};

impl PlayState {
    /// The gun in hand fires, reloads and aims (shooting.rs). Returns this frame's events.
    #[allow(clippy::too_many_arguments)]
    pub fn shoot_tick(&mut self, dt: f32, input: ShootInput, eye: Vec3, aim: Vec3, targets: &mut impl crate::shooting::TargetWorld, physics: &PhysicsWorld) -> Option<ShootEvents> {
        let mut gun = self.gun.clone()?;
        gun.damage *= 1.0 + self.camp.skills.get_bonus("gunDamage");
        let cond = self.equipped_condition();
        let ev = self.shooting.update_targets_with_wear(dt, input, &gun, eye, aim, &mut self.inventory, targets, physics, cond, &self.wear_config, &self.ammo);
        if ev.broken && input.fire_pressed {
            self.show_toast("Broken - repair at a gunsmith".into());
        } else if ev.jammed {
            self.show_toast("Weapon jammed!".into());
        }
        self.apply_equipped_shot_wear(ev.shots_fired);
        self.last_shot = ev.clone();
        Some(ev)
    }

    /// The ammo item a weapon uses now: the chosen variant, or the next one the bag still holds.
    pub fn ammo_item_for(&self, weapon: &game::WeaponDef) -> String {
        if weapon.ammo_types.is_empty() {
            return weapon.ammo_item.clone();
        }
        let n = weapon.ammo_types.len();
        let start = self.ammo_choice.get(&weapon.id).copied().unwrap_or(0) % n;
        for step in 0..n {
            let item = &weapon.ammo_types[(start + step) % n];
            if self.inventory.count(item) > 0 {
                return item.clone();
            }
        }
        weapon.ammo_types[start].clone()
    }

    /// The ammo definition for an item id, if data/ammo_types.json lists it.
    pub fn ammo_def(&self, item: &str) -> Option<&game::AmmoDef> {
        self.ammo.get(item)
    }

    /// Index of the chosen ammo type (for the shooting input).
    pub fn ammo_index(&self, weapon: &game::WeaponDef) -> u8 {
        if weapon.ammo_types.is_empty() {
            return 0;
        }
        (self.ammo_choice.get(&weapon.id).copied().unwrap_or(0) % weapon.ammo_types.len()) as u8
    }

    /// Cycles to the next ammo type the bag holds (only when the weapon lists more than one).
    pub fn cycle_ammo(&mut self, weapon: &game::WeaponDef) {
        let n = weapon.ammo_types.len();
        if n < 2 {
            return;
        }
        let cur = self.ammo_choice.get(&weapon.id).copied().unwrap_or(0) % n;
        for step in 1..=n {
            let idx = (cur + step) % n;
            if self.inventory.count(&weapon.ammo_types[idx]) > 0 {
                self.ammo_choice.insert(weapon.id.clone(), idx);
                let name = self
                    .ammo
                    .get(&weapon.ammo_types[idx])
                    .map_or_else(|| weapon.ammo_types[idx].clone(), |a| a.name.clone());
                self.show_toast(name);
                return;
            }
        }
    }
}
