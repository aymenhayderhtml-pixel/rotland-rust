//! Wild horse herds on screen (R51-06a). The herd logic lives in `sim` (no GPU); this file draws the
//! horses like the dogs: one instanced batch per coat model, each horse with its own clip clock.

mod blend;
mod blocked;
mod clips;
mod care_tick;
mod clips_pose;
mod coats;
mod config;
mod hit;
mod sim;
mod tamed;
#[cfg(test)]
mod blend_tests;
#[cfg(test)]
mod solid_tests;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};

use engine::anim::Rig;
use engine::render::{GpuMesh, SkinInstance, SkinnedBatch};
use game::horses::{HorseCoat, HorseConfig};
use glam::{Mat4, Vec2, Vec3};
use blend::{ClipBlend, Local, drawn_local, step_blend};
use crate::horse_tame_play;

/// The joint the rider and the saddle sit on (`tools/blender/animals/horse_rig.py`, bone `saddle`).
const SADDLE_JOINT: &str = "saddle";
use blocked::blocked_at;
use clips::pick_clip;
use config::herd_step_config;
use physics::{CharacterMover, PhysicsWorld};
use world::{HerdPlaceConfig, WorldGenerator, herd_spots_near};

pub use sim::{HorseSim, PlayerHorseState};

/// What the horses need from the frame: the player, the ground and the physics (R51-06b).
pub struct HorseFrame<'a> {
    pub dt: f32,
    pub player: Vec3,
    pub pc: PlayerHorseState,
    /// The camera's forward (the tamed horse never appears in front of the view).
    pub camera_forward: Vec3,
    /// False underground, up a tower, indoors or in a boat: the tamed horse waits outside.
    pub on_surface: bool,
    /// True while the owner rides the horse or climbs on or off it: the follow step does not run (R52-07a).
    pub ridden: bool,
    pub wgen: &'a WorldGenerator,
    pub ground: &'a dyn Fn(f32, f32) -> f32,
    pub physics: &'a PhysicsWorld,
    pub mover: CharacterMover,
}

/// Horse ids start here: after the animals (`1 << 32`) and far from the zombies (they count up from 100).
pub const FIRST_HORSE_ID: u64 = 1 << 33;

struct Look {
    mesh: GpuMesh,
    rig: Rig,
    clips: Vec<pack::Clip>,
    clip_names: Vec<String>,
}

pub struct HorseView {
    pub sim: HorseSim,
    place: HerdPlaceConfig,
    looks: Vec<Look>,
    look_index: HashMap<&'static str, usize>,
    /// Clip blend per drawn horse (`DrawHorse::key`). Only a horse that just changed clip holds a `from` pose.
    blends: HashMap<u64, ClipBlend>,
    /// The  test setup, waiting for a wild horse (seconds waited), and its scripted run (R52-07a).
    pub ride_pending: Option<f32>,
    pub ride_run: Option<crate::horse_ride::run::RideRun>,
    /// Tap or hold E at the tamed horse: a hold opens the saddlebags (R61-13).
    pub e_hold: crate::storage_hold::HoldKey,
}

/// The tamed horse's walk step. It does not run while the owner rides the horse (R52-07a): the
/// rider's seat moves the horse instead. Counted in `HorseSim::tamed_steps` (R52-07c tests).
pub fn walk_tamed(sim: &mut HorseSim, f: &HorseFrame) {
    if !f.ridden {
        horse_tame_play::follow::step_tamed(sim, f);
    }
}

impl HorseView {
    /// Loads the configs and the four coat models. A model missing from the pack is skipped (logged).
    pub fn new(device: &wgpu::Device, pack: &pack::ModelPack) -> Result<Self, String> {
        let config = HorseConfig::from_repo()?;
        let step = herd_step_config(&config)?;
        let place = HerdPlaceConfig::from_repo()?;
        let ride_cfg = game::horses::ride::RideConfig::from_repo()?;
        let danger_cfg = game::horses::danger::DangerConfig::from_repo()?;
        let care_cfg = game::horses::care::CareConfig::from_repo()?;
        let mut looks = Vec::new();
        let mut look_index = HashMap::new();
        for coat in HorseCoat::all() {
            let name = coat.model_name();
            let Some(m) = pack.find(name) else {
                log::warn!("horse model {name} is not in the pack");
                continue;
            };
            let Some(skel) = m.skeleton.as_ref() else {
                log::warn!("horse model {name} has no skeleton");
                continue;
            };
            look_index.insert(name, looks.len());
            looks.push(Look {
                mesh: GpuMesh::new_with_lods(device, name, &m.vertices),
                rig: Rig::new(skel),
                clips: m.clips.clone(),
                clip_names: m.clips.iter().map(|c| c.name.clone()).collect(),
            });
        }
        let mut sim = HorseSim::new(config, step);
        sim.ride_cfg = ride_cfg;
        sim.danger = game::horses::danger::HorseHealth::new(&danger_cfg);
        sim.danger_cfg = danger_cfg;
        sim.care_cfg = care_cfg;
        Ok(Self { sim, place, looks, look_index, blends: HashMap::new(), ride_pending: None, ride_run: None, e_hold: Default::default() })
    }

    /// One frame: refreshes the herd spots when the player has moved, runs the taming rules before
    /// and after the herd step, then moves the tamed horse.
    pub fn update(&mut self, f: &HorseFrame) {
        let player = f.player;
        if self.sim.needs_refresh(player) {
            let spots = herd_spots_near(f.wgen, Vec2::new(player.x, player.z), self.sim.config.active_radius_m, &self.place);
            self.sim.refresh(&spots, player);
        }
        if let Some(id) = horse_tame_play::pre_step(&mut self.sim, f) {
            self.promote_blend(id);
        }
        let blocked = |x: f32, z: f32| blocked_at(f.wgen, x, z);
        self.sim.step_in_world(f.dt, player, f.pc, f.ground, &blocked, f.physics, &f.mover);
        horse_tame_play::post_step(&mut self.sim, player);
        walk_tamed(&mut self.sim, f);
        self.sim.clear_frame_events();
        self.update_blends(f.dt);
    }

    /// The tamed horse takes over the wild horse's clip blend, so its pose does not jump.
    fn promote_blend(&mut self, wild_id: u64) {
        if let Some(b) = self.blends.remove(&wild_id) {
            self.blends.insert(sim::TAMED_KEY, b);
        }
    }

    /// Starts a blend for every horse whose clip changed, and drops the blend data of horses that are gone.
    fn update_blends(&mut self, dt: f32) {
        let mut live = HashSet::new();
        for d in self.sim.draws() {
            live.insert(d.key);
            let Some(&li) = self.look_index.get(d.model) else { continue };
            let look = &self.looks[li];
            let prev = self.blends.remove(&d.key);
            let next = step_blend(prev, &look.rig, &look.clips, &d.clip, d.clock, d.phase, dt);
            self.blends.insert(d.key, next);
        }
        self.blends.retain(|key, _| live.contains(key));
    }

    /// `--horse=scare`: starts the scare run with the horses near the player (R51-07).
    pub fn start_scare(&mut self, player: Vec3, wgen: &WorldGenerator) {
        let seen = horse_tame_play::scare_seen(&self.sim, &|x, z| blocked_at(wgen, x, z));
        self.sim.tame.scare = Some(horse_tame_play::scare_drive::start(&seen, player));
    }

    /// `--horse=scare`: records the horses after this frame's step (R51-07).
    pub fn sample_scare(&mut self, wgen: &WorldGenerator, dt: f32) {
        if self.sim.tame.scare.is_none() {
            return;
        }
        let seen = horse_tame_play::scare_seen(&self.sim, &|x, z| blocked_at(wgen, x, z));
        if let Some(run) = self.sim.tame.scare.as_mut() {
            run.sample(&seen, dt);
        }
    }

    /// Forgets the spot list (after a teleport or a load), so the next update rebuilds it.
    pub fn reset_spots(&mut self) {
        self.sim.reset_spots();
    }

    /// `--horse=coats`: the four coats in a line across the view from `anchor`.
    pub fn spawn_pose_coats(&mut self, anchor: Vec2, view_dir: Vec2, ground: &dyn Fn(f32, f32) -> f32) {
        self.sim.set_showcase(coats::spawn_pose_coats(anchor, view_dir, ground));
    }

    /// `--horse=clips`: eight horses in a row, each playing one clip (R51-07).
    pub fn spawn_pose_clips(&mut self, anchor: Vec2, view_dir: Vec2, ground: &dyn Fn(f32, f32) -> f32) {
        self.sim.set_showcase(clips_pose::spawn_pose_clips(anchor, view_dir, ground));
    }

    /// Skin matrices of one drawn horse into `out` (the rest pose when its clip is missing).
    fn skin_draw(&self, d: &sim::DrawHorse, look: &Look, scratch: &mut Vec<Local>, local: &mut Vec<Local>, out: &mut [Mat4]) {
        let blend = self.blends.get(&d.key);
        let pose = blend.map_or(
            blend::Pose { clip: &d.clip, clock: d.clock, phase: d.phase, from: None, elapsed: 0.0, seconds: 0.0 },
            |b| blend::Pose { clock: d.clock, ..b.pose() },
        );
        // No usable clip and no blend running: the rest pose (identity bones) is drawn
        if pose.from.is_some() || pick_clip(&look.clip_names, &d.clip).is_some() {
            drawn_local(&look.rig, &look.clips, pose, scratch, local);
            look.rig.skin(local, out);
        }
    }

    /// World matrix of the tamed horse's `saddle` joint this frame (R52-07b): the rider and the saddle
    /// are placed on it. `None` when the tamed horse is not drawn or its model has no saddle joint.
    pub fn saddle_world(&self) -> Option<Mat4> {
        let d = self.sim.draws().into_iter().find(|d| d.key == sim::TAMED_KEY)?;
        let li = *self.look_index.get(d.model)?;
        let look = &self.looks[li];
        let j = look.rig.joint_index(SADDLE_JOINT)?;
        let mut skin = vec![Mat4::IDENTITY; look.rig.joint_count()];
        let (mut scratch, mut local) = (Vec::new(), Vec::new());
        self.skin_draw(&d, look, &mut scratch, &mut local, &mut skin);
        let model = Mat4::from_translation(d.position) * Mat4::from_rotation_y(d.yaw);
        // The rest global of the joint: its skin with the rest pose (identity skin) is rest * inverse bind
        let rest = look.rig.joint_model_matrix(&vec![Mat4::IDENTITY; look.rig.joint_count()], j);
        Some(crate::horse_ride::rider::saddle_world(model, skin[j], rest))
    }

    /// Adds every drawn horse's skin matrices to `bones` and returns one batch per model.
    pub fn pose(&self, bones: &mut Vec<Mat4>) -> Vec<SkinnedBatch<'_>> {
        let mut per_look: Vec<Vec<SkinInstance>> = vec![Vec::new(); self.looks.len()];
        let (mut scratch, mut local) = (Vec::new(), Vec::new());
        for d in self.sim.draws() {
            let Some(&li) = self.look_index.get(d.model) else { continue };
            let look = &self.looks[li];
            let base = bones.len();
            bones.resize(base + look.rig.joint_count(), Mat4::IDENTITY);
            self.skin_draw(&d, look, &mut scratch, &mut local, &mut bones[base..]);
            let model = Mat4::from_translation(d.position) * Mat4::from_rotation_y(d.yaw);
            per_look[li].push(SkinInstance::new(model, base as u32));
        }
        per_look
            .into_iter()
            .zip(&self.looks)
            .filter(|(v, _)| !v.is_empty())
            .map(|(instances, look)| SkinnedBatch { lod: 0, mesh: &look.mesh, instances })
            .collect()
    }
}
