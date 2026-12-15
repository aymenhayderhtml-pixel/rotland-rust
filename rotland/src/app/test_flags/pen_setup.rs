//! R59-08: test animals for the pen checks. Only under `--horse-hp-frac` / `--dog-hp-frac`: when the
//! session has no tamed horse (or no dog), one is put just inside camp, between the player and the camp
//! centre, then its health is set. The pen run then walks it into its pen (`frame_pens.rs`).

use game::horses::care::HorseCare;
use game::horses::danger::HorseHealth;
use game::horses::{HorseCoat, HorseMode, TamedHorse};
use game::DogMode;
use glam::{Vec2, Vec3};

use crate::app::frame_pens::pen_places;
use crate::app::state::{ActorsState, SessionState, WorldState};
use super::camp_pose::CampPose;

// new: DECISIONS 2026-12-04 (test horse id, far above the real horse ids)
const PEN_TEST_HORSE_ID: u64 = 1 << 51;
// new: DECISIONS 2026-12-04 (test animal starts 3 m inside camp, towards the camp centre)
const TEST_SPAWN_M: f32 = 3.0;
// new: DECISIONS 2026-12-04 (the dog stands 1 m beside the horse spot so they do not overlap)
const DOG_SIDE_M: f32 = 1.0;

/// The spot for a test animal: `TEST_SPAWN_M` from the player towards the camp centre (flat).
pub fn spot_in_camp(player: Vec3, centre: Vec3) -> Vec3 {
    let flat = Vec3::new(centre.x - player.x, 0.0, centre.z - player.z);
    player + flat.normalize_or_zero() * TEST_SPAWN_M
}

/// R59-09: where a pen picture's test animal stands. Only for `--camp-pose=stable|kennel` (not a pen
/// run): the animal stands in its pen, in the camera's view. The old spot was behind the camera.
pub fn pen_picture_xz(pose: Option<CampPose>, pen_run: bool, which: CampPose, pen_xz: Vec2) -> Option<Vec2> {
    (!pen_run && pose == Some(which)).then_some(pen_xz)
}

/// Puts a tamed, unridden horse on Follow at `at`, unless one is already tamed.
fn ensure_horse(sim: &mut crate::horse_view::HorseSim, at: Vec3) {
    if sim.tamed.is_some() {
        return;
    }
    let name = "Pen".to_string();
    sim.tamed = Some(TamedHorse {
        id: PEN_TEST_HORSE_ID,
        wild_uid: None,
        coat: HorseCoat::Bay,
        name: name.clone(),
        mode: HorseMode::Follow,
        position: at,
        yaw: 0.0,
        clip: "idle".to_string(),
        speed: 0.0,
    });
    sim.tamed_draw_clip = "idle".to_string();
    sim.tamed_clock = ("idle".to_string(), 0.0);
    sim.care = HorseCare { fed: sim.care_cfg.fed_start, saddled: false, barded: false, name };
    sim.danger = HorseHealth::new(&sim.danger_cfg);
    sim.danger_events.clear();
}

/// Sets the test horse's health to `frac` of its max, through the real hit rule.
fn set_horse_hp(sim: &mut crate::horse_view::HorseSim, frac: f32) {
    let max = sim.danger_cfg.max_health;
    sim.danger = HorseHealth::new(&sim.danger_cfg);
    let _ = sim.danger.take_hit(max * (1.0 - frac), false, &sim.danger_cfg);
}

/// The ground point in the pen `which` for a pen picture, or None (see `pen_picture_xz`).
fn pen_spot(world: &WorldState, pose: Option<CampPose>, pen_run: bool, which: CampPose) -> Option<Vec3> {
    let (stable, kennel) = pen_places(world)?;
    let place = if which == CampPose::Stable { stable } else { kennel };
    let xz = pen_picture_xz(pose, pen_run, which, Vec2::new(place.centre.x, place.centre.z))?;
    Some(Vec3::new(xz.x, world.height(xz.x, xz.y), xz.y))
}

/// The `--horse-hp-frac` / `--dog-hp-frac` setup: creates a missing test animal, then sets its health.
pub(super) fn apply_pen_test_animals(world: &WorldState, actors: &mut ActorsState, session: &SessionState) {
    let horse_frac = session.test_flags.horse_hp_frac;
    let dog_frac = session.test_flags.dog_hp_frac;
    if horse_frac.is_none() && dog_frac.is_none() {
        return;
    }
    let player = actors.player;
    let centre = world.world_gen.as_ref().and_then(|g| g.settlements().first().map(|s| s.center)).unwrap_or(player);
    let spot = spot_in_camp(player, centre);
    let ground = |p: Vec3| Vec3::new(p.x, world.height(p.x, p.z), p.z);
    let pose = session.test_flags.camp_pose;
    let pen_run = session.test_flags.pen_run.is_some();

    if let Some(frac) = horse_frac {
        let horse_at = pen_spot(world, pose, pen_run, CampPose::Stable).unwrap_or(ground(spot));
        match actors.horses.as_mut() {
            Some(hv) => {
                ensure_horse(&mut hv.sim, horse_at);
                set_horse_hp(&mut hv.sim, frac);
            }
            None => log::warn!("--horse-hp-frac: no horse system in this session"),
        }
    }
    if let Some(frac) = dog_frac {
        match actors.dogs.as_mut() {
            Some(dv) => {
                if dv.sim.dog().is_none() {
                    let dog_at = pen_spot(world, pose, pen_run, CampPose::Kennel).unwrap_or(ground(spot + Vec3::X * DOG_SIDE_M));
                    dv.sim.spawn_dog(dog_at, 1.0, DogMode::Follow, "Pen", 0, 0.0);
                }
                if let Some(dog) = dv.sim.dog_mut() {
                    let max = dog.health().max();
                    dog.health_mut().set_current(max * frac);
                }
            }
            None => log::warn!("--dog-hp-frac: no dog system in this session"),
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec2;

    use super::super::camp_pose::CampPose;
    use super::pen_picture_xz;

    #[test]
    fn pen_picture_spot_only_for_the_matching_pen_pose() {
        let pen = Vec2::new(85.5, -22.5);
        assert_eq!(pen_picture_xz(Some(CampPose::Stable), false, CampPose::Stable, pen), Some(pen));
        assert_eq!(pen_picture_xz(Some(CampPose::Kennel), false, CampPose::Stable, pen), None, "kennel pose keeps the horse out");
        assert_eq!(pen_picture_xz(None, false, CampPose::Kennel, pen), None, "no camp pose, no pen spot");
    }

    #[test]
    fn pen_picture_spot_none_during_a_pen_run() {
        let pen = Vec2::new(0.0, 12.5);
        assert_eq!(pen_picture_xz(Some(CampPose::Kennel), true, CampPose::Kennel, pen), None, "a pen run starts outside and walks in");
    }
}
