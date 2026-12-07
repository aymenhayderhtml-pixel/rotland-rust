//! Horse taming tests (R51-06b): shots and noises, trust, holds, cleanup, promotion, the eat
//! override, the spook window, the scripted run's verdict, and the world rules for water, camp,
//! buildings and the tamed horse's wait.

use game::horse_herds::{HerdStepConfig, WildHorseState};
use game::horses::{HorseConfig, HorseMode, TamedHorse};
use glam::Vec3;
use physics::{CharacterMover, PhysicsWorld};
use world::{HerdSpot, WorldGenerator};

use super::follow;
use super::run;
use super::{flat_dist, nearest_wild, post_step, taming_pre};
use crate::horse_view::{HorseFrame, HorseSim, PlayerHorseState};

mod follow_tests;
mod run_tests;
mod scare_tests;
mod trust_tests;
mod world_tests;

const HERD: u64 = 9;
const CENTER: Vec3 = Vec3::new(100.0, 0.0, 100.0);

fn herd_spot() -> HerdSpot {
    HerdSpot {
        herd_uid: HERD,
        center: CENTER,
        member_offsets: vec![
            (101, Vec3::new(3.0, 0.0, 0.0), 0),
            (102, Vec3::new(-3.0, 0.0, 0.0), 1),
            (103, Vec3::new(0.0, 0.0, 4.0), 2),
        ],
    }
}

/// A sim with the herd spawned, and the nearest horse to `player` (its id).
fn herd_near(player: Vec3) -> (HorseSim, u64) {
    let mut sim = HorseSim::new(HorseConfig::default(), HerdStepConfig::default());
    sim.refresh(&[herd_spot()], player);
    let (id, _) = nearest_wild(&sim, player, 100.0).expect("a horse near the player");
    (sim, id)
}

fn crouched() -> PlayerHorseState {
    PlayerHorseState { crouch: true, sprint: false, speed: 2.0 }
}

fn trust(sim: &HorseSim, id: u64) -> f32 {
    sim.tame.states.get(&id).map_or(-1.0, |s| s.trust)
}

fn near() -> Vec3 {
    Vec3::new(100.0, 0.0, 93.0)
}

/// Runs the taming rules, the herd step and the post step for `frames` frames of `dt`. The noise (if
/// any) is heard on the first frame only.
fn step_frames(sim: &mut HorseSim, player: Vec3, pc: PlayerHorseState, frames: usize, dt: f32, first_noise: Option<(Vec3, f32)>) {
    for k in 0..frames {
        let noises: Vec<(Vec3, f32)> = if k == 0 { first_noise.into_iter().collect() } else { Vec::new() };
        sim.begin_noises(&noises, &[]);
        taming_pre(sim, player, pc, dt);
        sim.step(dt, player, pc, &|_, _| 0.0, &|_, _| false);
        post_step(sim, player);
        sim.clear_frame_events();
    }
}

fn fleeing(sim: &HorseSim) -> usize {
    sim.herds.horses().filter(|h| matches!(h.state, WildHorseState::Flee | WildHorseState::Rear)).count()
}

fn mean_z(sim: &HorseSim) -> f32 {
    let v: Vec<f32> = sim.herds.horses().map(|h| h.position.z).collect();
    v.iter().sum::<f32>() / v.len() as f32
}

fn world() -> WorldGenerator {
    WorldGenerator::from_data_dir(42, paths::repo_path("data")).expect("world generator loads")
}

fn frame<'a>(wgen: &'a WorldGenerator, physics: &'a PhysicsWorld, ground: &'a dyn Fn(f32, f32) -> f32, player: Vec3, on_surface: bool) -> HorseFrame<'a> {
    HorseFrame {
        dt: 0.1,
        player,
        pc: crouched(),
        camera_forward: Vec3::NEG_Z,
        on_surface,
        ridden: false,
        wgen,
        ground,
        physics,
        mover: CharacterMover::new(0.6, 1.6),
    }
}

/// A point in the lake's middle, found by scanning (None when the world has no lake near).
fn lake_point(wgen: &WorldGenerator) -> Option<glam::Vec2> {
    let lake = wgen.lake()?;
    let mut best = None;
    for i in -60..=60 {
        for j in -60..=60 {
            let p = glam::Vec2::new(i as f32 * 50.0, j as f32 * 50.0);
            let d = lake.shore_distance(p);
            if d < -10.0 && best.is_none_or(|(bd, _): (f32, glam::Vec2)| d < bd) {
                best = Some((d, p));
            }
        }
    }
    best.map(|(_, p)| p)
}

/// The terrain height with a slope (`slope` per metre along x) and an optional drop of `drop` metres
/// from x = `step_x` on.
fn slope_h(slope: f32, step: Option<(f32, f32)>, x: f32) -> f32 {
    let mut y = 10.0 + slope * (x - 2944.0);
    if let Some((sx, drop)) = step
        && x >= sx
    {
        y -= drop;
    }
    y
}

/// The physics ground for that terrain: chunks cx in 42..=50 (64 m each, 33 samples, 2 m apart), so
/// the horse's collision walks have floor for the whole run.
fn slope_physics(slope: f32, step: Option<(f32, f32)>) -> PhysicsWorld {
    let mut phys = PhysicsWorld::new();
    for cx in 42..=50 {
        for cz in 44..=48 {
            let mut h = vec![0.0f32; 33 * 33];
            for j in 0..33 {
                for i in 0..33 {
                    let x = cx as f32 * 64.0 + i as f32 * 2.0;
                    h[j * 33 + i] = slope_h(slope, step, x);
                }
            }
            phys.add_ground_chunk_deferred(glam::IVec2::new(cx, cz), &h);
        }
    }
    phys.update_broad_phase();
    phys
}

/// A tamed horse follows a player who walks along x over that terrain. Returns the largest gap (m)
/// between the horse's feet and the terrain under it, after the first second.
/// Walk settings for `follow_feet_error`: direction, player speed, start gap and seconds.
struct Walk {
    dir: f32,
    speed: f32,
    gap: f32,
    secs: f32,
}

fn follow_feet_error(wgen: &WorldGenerator, phys: &PhysicsWorld, slope: f32, step: Option<(f32, f32)>, walk: Walk) -> f32 {
    let Walk { dir, speed: player_speed, gap, secs } = walk;
    let ground = |x: f32, _z: f32| slope_h(slope, step, x);
    let dt = 1.0 / 60.0;
    let mut player = Vec3::new(2960.0, 0.0, 2960.0);
    player.y = ground(player.x, player.z);
    let start = Vec3::new(player.x - dir * gap, 0.0, player.z);
    let mut sim = HorseSim::new(HorseConfig::default(), HerdStepConfig::default());
    sim.tamed = Some(TamedHorse {
        id: 7,
        wild_uid: Some(7),
        coat: game::horses::HorseCoat::Bay,
        name: "Bay horse".to_string(),
        mode: HorseMode::Follow,
        position: Vec3::new(start.x, ground(start.x, start.z), start.z),
        yaw: 0.0,
        clip: "idle".to_string(),
        speed: 0.0,
    });
    let mut worst = 0.0f32;
    let frames = (secs / dt) as usize;
    for k in 0..frames {
        player.x += dir * player_speed * dt;
        player.y = ground(player.x, player.z);
        let pc = PlayerHorseState { crouch: false, sprint: player_speed > 5.0, speed: player_speed };
        let f = HorseFrame {
            dt,
            player,
            pc,
            camera_forward: Vec3::new(dir, 0.0, 0.0),
            on_surface: true,
            ridden: false,
            wgen,
            ground: &ground,
            physics: phys,
            mover: super::follow::horse_mover(),
        };
        super::follow::step_tamed(&mut sim, &f);
        let h = sim.tamed.as_ref().expect("tamed");
        if k as f32 * dt > 1.0 {
            worst = worst.max((h.position.y - ground(h.position.x, h.position.z)).abs());
        }
    }
    worst
}
