//! R59-05: per-frame camp pen wiring. On a night attack a dog or horse in camp goes into its pen,
//! cannot be bitten there, heals there, and comes out when the attack ends. Outside camp nothing changes.
//!
//! The pure rules (`dog_pen_mode`, `horse_pen_mode`, `horse_walk_step`) are at the top and tested in
//! `frame_pens_tests.rs`. The frame code below only reads and writes the animals. The pen box and the
//! heal rule come from `game::pens` (R59-08).

use std::sync::OnceLock;

use game::horses::HorseMode;
use game::pens::{pen_heal, PenBox};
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

/// The ground box of one pen, ready for `PenBox::contains`.
pub fn pen_box(place: &PenPlace) -> PenBox {
    PenBox::new(Vec2::new(place.centre.x, place.centre.z), place.half, place.yaw)
}

/// The stable and kennel places at the first camp. None without a world or a camp.
pub fn pen_places(world: &WorldState) -> Option<(PenPlace, PenPlace)> {
    let generator = world.world_gen.as_ref()?;
    let site = generator.settlements().first()?;
    let cfg = layout();
    Some((camp_pen_place(site, cfg, PenKind::Stable), camp_pen_place(site, cfg, PenKind::Kennel)))
}

/// Map labels for the two pens: the centre of each pen in world (x, z) and its name on the map.
pub fn pen_map_marks(world: &WorldState) -> Vec<(Vec2, &'static str)> {
    pen_places(world).map_or_else(Vec::new, |(stable, kennel)| {
        vec![
            (Vec2::new(stable.centre.x, stable.centre.z), "Stable"),
            (Vec2::new(kennel.centre.x, kennel.centre.z), "Kennel"),
        ]
    })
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
    let Some((stable, kennel)) = pen_places(world) else {
        return;
    };
    let attack = play.play.as_ref().is_some_and(|p| p.camp.nights.attack_active());
    let ridden = actors.riding.horse_id().is_some();
    let camp_cfg = generator.config();

    if let Some(dv) = actors.dogs.as_mut() {
        let sim = &mut dv.sim;
        let kennel_ground = Vec3::new(kennel.centre.x, world.height(kennel.centre.x, kennel.centre.z), kennel.centre.z);
        sim.set_kennel_centre(Some(kennel_ground));
        if let Some((p, mode, alive)) = sim.dog().map(|d| (d.position(), d.mode(), !d.is_dead())) {
            let in_camp = site.contains(p, 0.0, camp_cfg);
            let in_kennel = pen_box(&kennel).contains(p);
            sim.set_in_kennel(in_kennel && alive);
            if let Some(m) = dog_pen_mode(attack, in_camp, mode) {
                sim.set_mode(m);
            }
            let per_second = sim.config.pen_heal_per_second;
            if in_kennel && alive && let Some(dog) = sim.dog_mut() {
                let hp = dog.health().current();
                let healed = pen_heal(hp, dog.health().max(), per_second, dt);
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
            let in_stable = pen_box(&stable).contains(p);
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
