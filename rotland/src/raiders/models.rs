//! The raiders on screen: each drawn with an existing NPC model and its own clip clock,
//! the same way the camp people and the hired teammates are drawn (one instanced batch
//! per model). The pure raider rules live in `game::raiders`.

use std::collections::HashMap;

use engine::anim::Rig;
use engine::render::{GpuMesh, SkinInstance, SkinnedBatch};
use game::raiders::{RaiderAnim, Raiders};
use glam::Mat4;

/// Armed humans use the guard and scout people.
const GUARD_MODEL: &str = "npc_guard";
const SCOUT_MODEL: &str = "npc_scout";
const MODELS: [&str; 2] = [GUARD_MODEL, SCOUT_MODEL];
/// Clips that play once and hold their last pose.
const ONCE: [&str; 1] = ["die"];

/// Which person model a raider is drawn with (alternating, so a group looks mixed).
fn model_for(id: u64) -> &'static str {
    if id.is_multiple_of(2) {
        GUARD_MODEL
    } else {
        SCOUT_MODEL
    }
}

/// Which NPC clip plays for an animation state; a missing clip falls back to idle.
fn clip_for(anim: RaiderAnim) -> &'static str {
    match anim {
        RaiderAnim::Idle => "idle",
        RaiderAnim::Walk => "walk",
        RaiderAnim::Run => "run",
        RaiderAnim::Aim => "rifle_aim",
        RaiderAnim::Fire => "rifle_fire",
        RaiderAnim::Die => "die",
    }
}

struct Look {
    mesh: GpuMesh,
    rig: Rig,
    clips: Vec<pack::Clip>,
}

pub struct RaiderModels {
    looks: Vec<Look>,
    look_index: HashMap<&'static str, usize>,
    /// Per raider: the clip playing and how long it has played.
    clocks: HashMap<u64, (&'static str, f32)>,
}

impl RaiderModels {
    /// Loads both person models from the pack.
    pub fn new(device: &wgpu::Device, pack: &pack::ModelPack) -> Self {
        let mut looks = Vec::new();
        let mut look_index = HashMap::new();
        for name in MODELS {
            let Some(m) = pack.find(name) else {
                log::warn!("raider model {name} is not in the pack");
                continue;
            };
            let Some(skel) = m.skeleton.as_ref() else {
                continue;
            };
            look_index.insert(name, looks.len());
            looks.push(Look {
                mesh: GpuMesh::new_with_lods(device, name, &m.vertices),
                rig: Rig::new(skel),
                clips: m.clips.clone(),
            });
        }
        Self {
            looks,
            look_index,
            clocks: HashMap::new(),
        }
    }

    /// Moves each raider's clip clock on by `dt`, restarting it when the clip changes.
    pub fn advance(&mut self, dt: f32, squad: Option<&Raiders>) {
        let Some(squad) = squad else {
            self.clocks.clear();
            return;
        };
        for r in squad.raiders() {
            let clip = clip_for(r.anim);
            match self.clocks.get_mut(&r.id) {
                Some(entry) => {
                    if entry.0 != clip {
                        *entry = (clip, 0.0);
                    }
                    entry.1 += dt;
                }
                None => {
                    self.clocks.insert(r.id, (clip, dt));
                }
            }
        }
        self.clocks
            .retain(|id, _| squad.raiders().iter().any(|r| r.id == *id));
    }

    /// Adds every raider's skin matrices to `bones` and returns one batch per model.
    pub fn pose(&self, squad: Option<&Raiders>, bones: &mut Vec<Mat4>) -> Vec<SkinnedBatch<'_>> {
        let Some(squad) = squad else {
            return Vec::new();
        };
        let mut per_look: Vec<Vec<SkinInstance>> = vec![Vec::new(); self.looks.len()];
        for r in squad.raiders() {
            let Some(&li) = self.look_index.get(model_for(r.id)) else {
                continue;
            };
            let look = &self.looks[li];
            let wanted = clip_for(r.anim);
            let Some(clip) = look
                .clips
                .iter()
                .find(|c| c.name == wanted)
                .or_else(|| look.clips.iter().find(|c| c.name == "idle"))
            else {
                continue;
            };
            let t = self.clocks.get(&r.id).map_or(0.0, |c| c.1);
            let t = if ONCE.contains(&clip.name.as_str()) {
                t.min(clip.duration - 0.01).max(0.0)
            } else {
                t
            };
            let base = bones.len();
            bones.resize(base + look.rig.joint_count(), Mat4::IDENTITY);
            look.rig.sample(clip, t, &mut bones[base..]);
            let model = Mat4::from_translation(r.position) * Mat4::from_rotation_y(r.yaw);
            per_look[li].push(SkinInstance::new(model, base as u32));
        }
        per_look
            .into_iter()
            .zip(&self.looks)
            .filter(|(v, _)| !v.is_empty())
            .map(|(instances, look)| SkinnedBatch {
                lod: 0,
                mesh: &look.mesh,
                instances,
            })
            .collect()
    }
}
