//! Tests for the wild horse herds in the world (R51-06a): hit shapes, noises, ids, spots, coats.

use std::collections::HashSet;

use game::guns_fire::{GunTarget, Ray, resolve_hits};
use game::horse_herds::HerdStepConfig;
use game::horses::HorseConfig;
use game::zombie::Noise;
use game::{WeaponDef, WeaponRegistry};
use glam::{Vec2, Vec3};
use physics::PhysicsWorld;
use world::HerdSpot;

use super::FIRST_HORSE_ID;
use super::coats::spawn_pose_coats;
use super::hit::{facing, horse_gun_targets, sphere_centres};
use super::sim::{HorseSim, PlayerHorseState};

const HERD: u64 = 9;

fn pistol() -> WeaponDef {
    let registry = WeaponRegistry::load(&paths::repo_path("data/weapons.json")).expect("data/weapons.json loads");
    registry.get("pistol").expect("pistol in weapons.json").clone()
}

/// A herd of three members around the origin, 3-5 m apart.
fn herd_spot(center: Vec3) -> HerdSpot {
    HerdSpot {
        herd_uid: HERD,
        center,
        member_offsets: vec![(101, Vec3::new(3.0, 0.0, 0.0), 0), (102, Vec3::new(-3.0, 0.0, 0.0), 1), (103, Vec3::new(0.0, 0.0, 4.0), 2)],
    }
}

fn sim_with_herd(center: Vec3, player: Vec3) -> HorseSim {
    let mut sim = HorseSim::new(HorseConfig::default(), HerdStepConfig::default());
    sim.refresh(&[herd_spot(center)], player);
    sim
}

/// Side-on shot at one point of a horse: the shooter stands 6 m to the side and fires across the body.
fn shot_at(feet: Vec3, yaw: f32, fwd: f32, up: f32) -> Ray {
    let side = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
    let target = feet + facing(yaw) * fwd + Vec3::Y * up;
    Ray { origin: target + side * 6.0, dir: -side }
}

fn hit_id(ray: Ray, targets: &[GunTarget]) -> Option<u64> {
    let physics = PhysicsWorld::new();
    let w = pistol();
    let hits = resolve_hits(&[ray], &w, targets, &physics, w.range);
    hits.first().and_then(|h| h.target)
}

#[test]
fn horse_world_hit_shape_hits_head_chest_rump_and_misses_under_belly() {
    let feet = Vec3::new(10.0, 0.0, -5.0);
    let id = FIRST_HORSE_ID + 7;
    for yaw in [0.0_f32, 1.1, -2.3] {
        let targets = horse_gun_targets(id, feet, yaw);
        // Head, chest and rump (along the body) hit; a shot at 0.4 m under the belly misses.
        assert_eq!(hit_id(shot_at(feet, yaw, 0.95, 1.25), &targets), Some(id), "yaw {yaw}: head");
        assert_eq!(hit_id(shot_at(feet, yaw, 0.55, 1.05), &targets), Some(id), "yaw {yaw}: chest");
        assert_eq!(hit_id(shot_at(feet, yaw, -0.75, 1.05), &targets), Some(id), "yaw {yaw}: rump");
        assert_eq!(hit_id(shot_at(feet, yaw, 0.0, 0.4), &targets), None, "yaw {yaw}: under the belly");
        assert_eq!(hit_id(shot_at(feet, yaw, 1.2, 0.4), &targets), None, "yaw {yaw}: under the chest");
    }
}

#[test]
fn horse_world_hit_shape_spans_the_2_4_m_body() {
    for yaw in [0.0_f32, 2.0] {
        let f = facing(yaw);
        let spheres = sphere_centres(Vec3::ZERO, yaw);
        let back = spheres.iter().map(|(c, r)| c.dot(f) - r).fold(f32::MAX, f32::min);
        let fore = spheres.iter().map(|(c, r)| c.dot(f) + r).fold(f32::MIN, f32::max);
        let length = fore - back;
        assert!((length - 2.4).abs() < 0.1, "yaw {yaw}: body length {length}");
        let top = spheres.iter().map(|(c, r)| c.y + r).fold(f32::MIN, f32::max);
        assert!((top - 1.5).abs() < 0.1, "yaw {yaw}: height {top}");
    }
}

#[test]
fn horse_world_dead_horse_is_not_a_target() {
    let center = Vec3::new(0.0, 0.0, 0.0);
    let player = Vec3::new(-60.0, 0.0, 0.0);
    let mut sim = sim_with_herd(center, player);
    let victim = sim.herds.horses().next().expect("a horse spawned").id;
    assert!(sim.wild_gun_targets().iter().any(|t| t.id == victim));
    assert!(sim.hit_wild(victim, 500.0, Vec3::X), "the hit kills it now");
    assert!(sim.wild_gun_targets().iter().all(|t| t.id != victim), "a dead horse can't be hit");
    assert!(sim.wild_melee_targets().iter().all(|t| t.id != victim));
    assert!(!sim.hit_wild(victim, 500.0, Vec3::X), "a dead horse takes no more hits");
}

#[test]
fn horse_world_engine_and_combat_noise_scare_a_herd_once() {
    let center = Vec3::new(0.0, 0.0, 0.0);
    let player = Vec3::new(-60.0, 0.0, 0.0);
    let mut sim = sim_with_herd(center, player);
    // A car's engine noise: it reaches the horses only through the zombies' list (screams).
    let engine = Noise { position: center, radius: 20.0 };
    sim.begin_noises(&[], std::slice::from_ref(&engine));
    sim.step(0.1, player, PlayerHorseState::default(), &|_, _| 0.0, &|_, _| false);
    assert_eq!(sim.last_scared, vec![HERD], "engine noise scares the herd");
    // Next frame there is no noise and the player is calm: nothing more happens
    sim.begin_noises(&[], &[]);
    sim.step(0.1, player, PlayerHorseState::default(), &|_, _| 0.0, &|_, _| false);
    assert!(sim.last_scared.is_empty(), "one noise scares once");
    // A combat noise (gunshot) works the same way
    sim.begin_noises(&[(center, 30.0)], &[]);
    sim.step(0.1, player, PlayerHorseState::default(), &|_, _| 0.0, &|_, _| false);
    assert_eq!(sim.last_scared, vec![HERD], "gunshot scares the herd");
}

#[test]
fn horse_world_quiet_calm_player_does_not_scare() {
    let center = Vec3::new(0.0, 0.0, 0.0);
    let player = Vec3::new(-2.0, 0.0, 0.0);
    let mut sim = sim_with_herd(center, player);
    sim.begin_noises(&[], &[]);
    for _ in 0..5 {
        sim.step(0.1, player, PlayerHorseState { crouch: true, sprint: false, speed: 2.0 }, &|_, _| 0.0, &|_, _| false);
    }
    assert!(sim.last_scared.is_empty());
}

#[test]
fn horse_world_ids_never_match_zombie_or_animal_ids() {
    let center = Vec3::new(0.0, 0.0, 0.0);
    let sim = sim_with_herd(center, Vec3::new(-60.0, 0.0, 0.0));
    let ids: Vec<u64> = sim.herds.horses().map(|h| h.id).collect();
    assert_eq!(ids.len(), 3);
    assert!(ids.iter().all(|&id| id >= FIRST_HORSE_ID), "ids {ids:?}");
    let unique: HashSet<u64> = ids.iter().copied().collect();
    assert_eq!(unique.len(), ids.len());
}

#[test]
fn horse_world_spots_refresh_after_25_m_or_reset() {
    let mut sim = HorseSim::new(HorseConfig::default(), HerdStepConfig::default());
    assert!(sim.needs_refresh(Vec3::ZERO), "the first frame always refreshes");
    sim.refresh(&[], Vec3::ZERO);
    assert!(!sim.needs_refresh(Vec3::new(24.0, 0.0, 0.0)));
    assert!(sim.needs_refresh(Vec3::new(25.0, 0.0, 0.0)));
    sim.reset_spots();
    assert!(sim.needs_refresh(Vec3::new(1.0, 0.0, 0.0)), "a teleport forces a refresh");
}

#[test]
fn horse_world_coats_line_up_apart_side_on() {
    let view = Vec2::new(0.0, -1.0);
    let draws = spawn_pose_coats(Vec2::new(5.0, 5.0), view, &|_, _| 0.5);
    assert_eq!(draws.len(), 4);
    let models: HashSet<&str> = draws.iter().map(|d| d.model).collect();
    assert_eq!(models.len(), 4, "all four coats show");
    for pair in draws.windows(2) {
        let gap = pair[0].position.distance(pair[1].position);
        assert!((gap - 2.5).abs() < 1e-3, "spacing {gap}");
        assert!(gap > 2.4, "no overlap with a 2.4 m body");
    }
    for d in &draws {
        assert!((d.position.y - 0.5).abs() < 1e-6, "standing on the ground");
        let forward = Vec2::new(facing(d.yaw).x, facing(d.yaw).z).normalize();
        assert!(forward.dot(view).abs() < 1e-3, "facing sideways to the view");
    }
}

#[test]
fn horse_world_showcase_is_drawn_with_wild_horses() {
    let mut sim = sim_with_herd(Vec3::ZERO, Vec3::new(-60.0, 0.0, 0.0));
    sim.set_showcase(spawn_pose_coats(Vec2::new(0.0, 0.0), Vec2::X, &|_, _| 0.0));
    assert_eq!(sim.draws().len(), 3 + 4);
    sim.set_showcase(Vec::new());
    assert_eq!(sim.draws().len(), 3);
}

/// Real horse targets (`horse_gun_targets`): a pistol at each part does exactly its damage, no headshot.
#[test]
fn horse_world_real_horse_targets_do_normal_damage_not_headshot() {
    let feet = Vec3::new(10.0, 0.0, -5.0);
    let id = FIRST_HORSE_ID + 7;
    let w = pistol();
    let physics = PhysicsWorld::new();
    for yaw in [0.0_f32, 1.1] {
        let targets = horse_gun_targets(id, feet, yaw);
        for (fwd, up) in [(0.95, 1.25), (0.55, 1.05), (0.0, 1.05), (-0.75, 1.05)] {
            let hits = resolve_hits(&[shot_at(feet, yaw, fwd, up)], &w, &targets, &physics, w.range);
            let damage = hits[0].damage.as_ref().expect("a horse hit has damage");
            assert_eq!(damage.amount, w.damage, "yaw {yaw} fwd {fwd}: normal damage");
            assert!(!damage.headshot, "yaw {yaw} fwd {fwd}: never a headshot");
        }
    }
}
