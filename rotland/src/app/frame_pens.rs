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

/// The dog's pen step for this frame: the mode to set (None = leave it) and the memory to keep.
/// `memory` is the mode the dog had when the pen sent it in (None = the pen did not send it).
/// A night attack with the dog in camp sends it to the kennel, once, and remembers its mode.
/// When the attack is over the dog goes back to the remembered mode, but only if the owner has
/// not changed the order during the attack. A dog in Kennel with no memory goes to Follow.
pub fn dog_pen_step(attack: bool, in_camp: bool, mode: DogMode, memory: Option<DogMode>) -> (Option<DogMode>, Option<DogMode>) {
    if attack {
        if memory.is_none() && in_camp {
            let back = if mode == DogMode::Kennel { DogMode::Follow } else { mode };
            let set = (mode != DogMode::Kennel).then_some(DogMode::Kennel);
            (set, Some(back))
        } else {
            (None, memory)
        }
    } else {
        match memory {
            Some(back) => ((mode == DogMode::Kennel).then_some(back), None),
            None => ((mode == DogMode::Kennel).then_some(DogMode::Follow), None),
        }
    }
}

/// The horse's pen step for this frame: the mode to set (None = leave it) and the memory to keep.
/// A ridden horse is never changed, and its memory is kept until it is no longer ridden.
/// During an attack in camp the horse is sent to Stay once and its mode is remembered, so the walk
/// into the stable holds. At the end, the remembered mode comes back only if the horse still stands
/// on Stay. A horse the pen did not send is never touched.
pub fn horse_pen_step(attack: bool, in_camp: bool, mode: HorseMode, ridden: bool, memory: Option<HorseMode>) -> (Option<HorseMode>, Option<HorseMode>) {
    if ridden {
        (None, memory)
    } else if attack {
        if memory.is_none() && in_camp {
            ((mode != HorseMode::Stay).then_some(HorseMode::Stay), Some(mode))
        } else {
            (None, memory)
        }
    } else {
        match memory {
            Some(back) => ((mode == HorseMode::Stay).then_some(back), None),
            None => (None, None),
        }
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
        match sim.dog().map(|d| (d.position(), d.mode(), !d.is_dead())) {
            Some((p, mode, true)) => {
                let in_camp = site.contains(p, 0.0, camp_cfg);
                let in_kennel = pen_box(&kennel).contains(p);
                sim.set_in_kennel(in_kennel);
                let (set, memory) = dog_pen_step(attack, in_camp, mode, sim.pen_return);
                sim.pen_return = memory;
                if let Some(m) = set {
                    sim.set_mode(m);
                }
                let per_second = sim.config.pen_heal_per_second;
                if in_kennel && let Some(dog) = sim.dog_mut() {
                    let hp = dog.health().current();
                    let healed = pen_heal(hp, dog.health().max(), per_second, dt);
                    dog.health_mut().heal(healed - hp);
                }
            }
            _ => {
                sim.set_in_kennel(false);
                sim.pen_return = None;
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
            let (set, memory) = horse_pen_step(attack, in_camp, t.mode, ridden, sim.pen_return);
            sim.pen_return = memory;
            if let Some(m) = set {
                t.mode = m;
            }
            // The walk into the stable only runs while the pen still holds the horse on Stay.
            if !ridden && attack && in_camp && !in_stable && memory.is_some() && t.mode == HorseMode::Stay {
                let next = horse_walk_step(p, stable_ground, horse_speed, dt);
                t.yaw = pen_walk_yaw(next.x - p.x, next.z - p.z);
                t.position = next;
                t.speed = horse_speed;
                t.clip = "walk".to_string();
            }
            if !ridden && in_stable {
                sim.danger.stable_heal_tick(danger_cfg, dt);
            }
        } else {
            sim.pen_return = None;
        }
    }
}
