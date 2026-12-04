//! R59-05: per-frame camp pen wiring. On a night attack a dog or horse in camp goes into its pen,
//! cannot be bitten there, heals there, and comes out when the attack ends. Outside camp nothing changes.
//!
//! The pure rules (`dog_pen_mode`, `horse_pen_mode`, `horse_walk_step`) are at the top and tested in
//! `frame_pens_tests.rs`. The frame code below only reads and writes the animals.

use std::sync::OnceLock;

use game::horses::HorseMode;
use game::DogMode;
use glam::{Vec2, Vec3};
use world::camp_layout::{camp_pen_place, CampLayoutConfigData, PenKind, PenPlace};

use super::state::{ActorsState, PlaySide, WorldState};

#[cfg(test)]
#[path = "frame_pens_tests.rs"]
mod frame_pens_tests;

/// The camp layout numbers (`data/camp_layout.json`), read once for the whole run.
static LAYOUT: OnceLock<CampLayoutConfigData> = OnceLock::new();

fn layout() -> &'static CampLayoutConfigData {
    LAYOUT.get_or_init(CampLayoutConfigData::load_default)
}

/// True when a world point is inside the pen's ground box (height ignored).
/// Same rule as `game_world::pens::PenBox::contains`, which `rotland` cannot reach directly.
pub fn pen_contains(place: &PenPlace, p: Vec3) -> bool {
    let dx = p.x - place.centre.x;
    let dz = p.z - place.centre.z;
    let (s, c) = place.yaw.sin_cos();
    let local_x = c * dx - s * dz;
    let local_z = s * dx + c * dz;
    local_x.abs() <= place.half.x && local_z.abs() <= place.half.y
}

/// The dog's mode for this frame, or None to leave it alone.
/// A night attack with the dog in camp sends it to the kennel. When the attack is over, a dog still
/// in Kennel mode goes back to Follow.
pub fn dog_pen_mode(attack: bool, in_camp: bool, mode: DogMode) -> Option<DogMode> {
    if attack && in_camp && mode != DogMode::Kennel {
        Some(DogMode::Kennel)
    } else if !attack && mode == DogMode::Kennel {
        Some(DogMode::Follow)
    } else {
        None
    }
}

/// The horse's mode for this frame, or None to leave it alone. A ridden horse is never changed.
/// During an attack in camp the horse stands still (Stay) so the walk into the stable holds.
/// After the attack a horse standing in its stable goes back to Follow.
pub fn horse_pen_mode(attack: bool, in_camp: bool, in_stable: bool, ridden: bool, mode: HorseMode) -> Option<HorseMode> {
    if ridden {
        None
    } else if attack && in_camp && mode != HorseMode::Stay {
        Some(HorseMode::Stay)
    } else if !attack && in_stable && mode == HorseMode::Stay {
        Some(HorseMode::Follow)
    } else {
        None
    }
}

/// One flat step (x, z) towards `to` at `speed` m/s. Stops on the target. The height follows `to`.
pub fn horse_walk_step(from: Vec3, to: Vec3, speed: f32, dt: f32) -> Vec3 {
    let flat = Vec2::new(to.x - from.x, to.z - from.z);
    let dist = flat.length();
    let step = (speed * dt).max(0.0).min(dist);
    let (x, z) = if dist > 1e-6 {
        let d = flat / dist * step;
        (from.x + d.x, from.z + d.y)
    } else {
        (from.x, from.z)
    };
    Vec3::new(x, to.y, z)
}

/// Heals a pen animal by `per_second * dt`, capped at `max`. Same rule as `game_world::pens::pen_heal`.
/// Written here again because `rotland` cannot reach `game_world` (the `game` facade does not re-export `pens`).
pub fn heal_in_pen(hp: f32, max: f32, per_second: f32, dt: f32) -> f32 {
    if hp <= 0.0 || per_second <= 0.0 || dt <= 0.0 {
        return hp;
    }
    (hp + per_second * dt).min(max).max(hp)
}

/// Yaw that faces a flat direction, with the game's rule: forward is (-sin yaw, -cos yaw).
pub fn pen_walk_yaw(dx: f32, dz: f32) -> f32 {
    (-dx).atan2(-dz)
}

/// Runs the pen rules once per frame for the camp dog and horse.
pub(super) fn update(dt: f32, world: &WorldState, actors: &mut ActorsState, play: &mut PlaySide) {
    let Some(generator) = world.world_gen.as_ref() else {
        return;
    };
    let Some(site) = generator.settlements().first() else {
        return;
    };
    let cfg = layout();
    let stable = camp_pen_place(site, cfg, PenKind::Stable);
    let kennel = camp_pen_place(site, cfg, PenKind::Kennel);
    let attack = play.play.as_ref().is_some_and(|p| p.camp.nights.attack_active());
    let ridden = actors.riding.horse_id().is_some();
    let camp_cfg = generator.config();

    if let Some(dv) = actors.dogs.as_mut() {
        let sim = &mut dv.sim;
        let kennel_ground = Vec3::new(kennel.centre.x, world.height(kennel.centre.x, kennel.centre.z), kennel.centre.z);
        sim.set_kennel_centre(Some(kennel_ground));
        if let Some((p, mode, alive)) = sim.dog().map(|d| (d.position(), d.mode(), !d.is_dead())) {
            let in_camp = site.contains(p, 0.0, camp_cfg);
            let in_kennel = pen_contains(&kennel, p);
            sim.set_in_kennel(in_kennel && alive);
            if let Some(m) = dog_pen_mode(attack, in_camp, mode) {
                sim.set_mode(m);
            }
            let per_second = sim.config.pen_heal_per_second;
            if in_kennel && alive && let Some(dog) = sim.dog_mut() {
                let hp = dog.health().current();
                let healed = heal_in_pen(hp, dog.health().max(), per_second, dt);
                dog.health_mut().heal(healed - hp);
            }
        }
    }

    if let Some(hv) = actors.horses.as_mut() {
        let sim = &mut hv.sim;
        let danger_cfg = &sim.danger_cfg;
        let horse_speed = sim.config.walk_speed_mps;
        let stable_ground = Vec3::new(stable.centre.x, world.height(stable.centre.x, stable.centre.z), stable.centre.z);
        if let Some(t) = sim.tamed.as_mut() {
            let p = t.position;
            let in_camp = site.contains(p, 0.0, camp_cfg);
            let in_stable = pen_contains(&stable, p);
            if let Some(m) = horse_pen_mode(attack, in_camp, in_stable, ridden, t.mode) {
                t.mode = m;
            }
            if !ridden && attack && in_camp && !in_stable {
                let next = horse_walk_step(p, stable_ground, horse_speed, dt);
                t.yaw = pen_walk_yaw(next.x - p.x, next.z - p.z);
                t.position = next;
                t.speed = horse_speed;
                t.clip = "walk".to_string();
            }
            if !ridden && in_stable {
                sim.danger.stable_heal_tick(danger_cfg, dt);
            }
        }
    }
}
