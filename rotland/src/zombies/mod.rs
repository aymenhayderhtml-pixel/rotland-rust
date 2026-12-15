//! The live zombies: each has a brain (game::zombie), health, a body moved by the physics mover, and an
//! animated look. One flow field around the player guides every chasing zombie around obstacles.

mod combat_glue;
pub mod debug_views;
mod gore_frame;
mod gore_hit;
mod gore_pose;
pub mod gore_state;
mod influence_glue;
mod shove;
mod ragdoll;
mod ragdoll_state;
mod rendering;
mod specials;
mod spawning;
mod stalker_eyes;
mod stalker_spawn;
mod step;
pub mod types;

use std::sync::Arc;

use game::zombie::{SpatialGrid, SpecialConfig, ZombieCorpses, ZombieDefs};
use game::FlowField;
use glam::Vec3;
use physics::CharacterMover;

pub use types::{
    Look, Zombie, ZombieEvent, ZombieEventTracker, BODY_RADIUS, FIRST_ID,
};

pub struct Zombies {
    pub(super) looks: Vec<Look>,
    pub list: Vec<Zombie>,
    pub(super) defs: ZombieDefs,
    pub(super) mover: CharacterMover,
    pub(super) crawler_mover: CharacterMover,
    pub(super) flow: FlowField,
    pub(super) flow_timer: f32,
    pub(super) next_id: u64,
    pub(super) rng: u64,
    /// Types of the zombies the player killed since the last `take_kills`.
    pub(super) kills: Vec<(String, bool)>,
    /// Count of unaware (non-chasing/non-attacking) zombies killed by the player since last drain.
    pub(super) stealth_kills: u32,
    pub(super) spatial_grid: SpatialGrid,
    pub(super) nearby_buf: Vec<game::zombie::HerdZombie>,
    pub(super) corpses: ZombieCorpses,
    /// R86: active ragdolls and corpse poses.
    pub ragdolls: ragdoll_state::RagdollSystem,
    pub(super) corpse_buf: Vec<Vec3>,
    pub(super) game_time: f64,
    /// Safe zone input: while true, zombies do not target the player (Godot ZombiePlayerLink / SealsOff).
    pub player_in_safe_zone: bool,
    /// Unreachable input: true when player is on a ladder or roof (Godot ZombieHideouts).
    pub player_unreachable: bool,
    /// Active zombie hordes moving in formation.
    pub hordes: game::horde::HordeSet,
    /// Lifetime kills counter for director input.
    pub total_kills: u64,
    /// Alert tracking for hordes, specials, and camp attacks.
    pub tracker: ZombieEventTracker,
    /// data/stalker.json, loaded once; None if it failed (then no night stalker spawns). R61-11.
    pub stalker_cfg: Option<game::zombie::StalkerConfig>,
    /// The player's flat facing this frame (set by the caller), for the stalker's view cone. R61-11.
    pub player_facing: glam::Vec3,
    /// Center of the camp/settlement safe zone if known.
    pub camp_center: Option<Vec3>,
    /// Camp wall radius for attack detection.
    pub camp_wall_radius: f32,
    /// R79: scent, noise, kill-zone and camp-sector maps (`data/influence.json`).
    pub influence: game::influence::InfluenceMaps,
    /// R88: wind now (m/s, x and z) and the wind-carry numbers (`data/wind_carry.json`).
    pub wind: glam::Vec2,
    pub wind_cfg: game::wind_carry::WindCarryConfig,
    /// R88: 0..1, how much hearing rain takes away (the weather's noise mask).
    pub noise_muffle: f32,
    /// V10 C1: how visible the player is (0..1), scaling every zombie's notice range.
    pub player_visibility: f32,
    /// V10 W6 Z6: night chase speed and hearing multipliers (1.0 by day).
    pub night_speed_mult: f32,
    pub night_hearing_mult: f32,
    /// data/special_zombies.json, loaded once; None if it failed (specials then act as plain zombies).
    pub special_cfg: Option<Arc<SpecialConfig>>,
    /// data/zombie_anim.json: crossfade times, speed-matched rates and death angles.
    pub anim_cfg: game::zombie::anim_fade::ZombieAnimConfig,
    /// R85: data/springs.json (the hit shove spring; drawn only, near zombies).
    pub(super) shove_cfg: game::springs::SpringConfig,
    /// R81: data/far_zombies.json kinematic LOD tuning.
    pub(super) far_cfg: game::far_lod::FarZombieConfig,
    /// R81: frame counter for deterministic staggered far ticks.
    pub(super) frame_index: u64,
    /// R83: horde tactics & pile-up config (`data/horde_tactics.json`).
    pub tactics_cfg: game::horde_tactics::HordeTacticsConfig,
    /// R83: active siege attacker routes by zombie id.
    pub siege_routes: std::collections::HashMap<u64, game::horde_tactics::AttackerRoute>,
    /// R83: wall pile-up and climb-over state machine.
    pub pile_tracker: game::horde_tactics::PileTracker,
    /// R83: per-frame pile pose overrides applied in `step.rs`.
    pub pile_overrides: std::collections::HashMap<u64, game::horde_tactics::PilePoseOverride>,
    /// R83: active pile cluster spots for F1 debug view.
    pub pile_spots: Vec<game::horde_tactics::PileSpotInfo>,
    /// R83: current weakest camp wall spot for F1 debug view.
    pub weakest_wall_spot: Option<Vec3>,
    /// Duration in seconds of the white hit-flash on player hits (data/hit_feel.json flashDurationSec).
    pub hit_flash_duration: f32,
    /// V10 Z4: boss zombie id -> its armor rules (applied to every hit on that zombie).
    pub boss_armor: std::collections::HashMap<u64, game::bosses::BossArmor>,
    /// Queued `(position, died_now)` blood events recorded when zombies take damage.
    pub blood_events: Vec<(Vec3, bool)>,
    /// R87: wound marks, lost limbs and flying limb pieces (`data/gore.json`).
    pub gore: gore_state::GoreState,
    /// V10 Z1: acid puddles left by spitters (damage over time on the ground).
    pub acid: game::zombie::AcidPuddles,
    /// V10 Z1: acid blobs still flying.
    pub acid_blobs: Vec<game::zombie::AcidBlob>,
    /// V10 W6 W5: speed multiplier for newly spawned zombies (a night world event). 1.0 normally.
    pub event_speed_mult: f32,
    /// V3 W4: resists and keen senses of each adapted zombie, by id.
    pub adapt: std::collections::HashMap<u64, crate::rot_adapt_play::AdaptTraits>,
    /// V3 W4: player kills waiting for the adapt rules: (id, where it died, how it was killed).
    pub adapt_kills: Vec<(u64, Vec3, game::adapt::KillMethod)>,
}

/// Looks made from a walker model with a colour tint and a body scale:
/// (look name, base model, tint per colour channel, scale). V10 Z1: the spitter and riot reuse the
/// walker rig instead of needing a new Blender model, and the tint needs no baker run.
const TINT_LOOKS: &[(&str, &str, [f32; 3], f32)] = &[
    ("zombie_spitter", "zombie_01", [0.6, 1.0, 0.35], 0.95),
    ("zombie_riot", "zombie_02", [0.45, 0.5, 0.62], 1.12),
    // V3 W4 adapted variants: near-black burnt, grey-blue armoured, pale yellow keen.
    ("zombie_charred", "zombie_01", [0.22, 0.20, 0.19], 1.0),
    ("zombie_armoured", "zombie_02", [0.55, 0.62, 0.80], 1.06),
    ("zombie_keen", "zombie_03", [0.95, 0.90, 0.50], 1.0),
];

/// A copy of `verts` with each colour channel scaled by `tint` (alpha kept).
fn tint_vertices(verts: &[pack::PackVertex], tint: [f32; 3]) -> Vec<pack::PackVertex> {
    verts
        .iter()
        .map(|v| {
            let mut out = *v;
            for (channel, factor) in tint.iter().enumerate() {
                let scaled = f32::from(out.color[channel]) * factor.clamp(0.0, 2.0);
                out.color[channel] = scaled.round().clamp(0.0, 255.0) as u8;
            }
            out
        })
        .collect()
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct HitFeelFlash {
    #[serde(default = "default_flash_duration")]
    flash_duration_sec: f32,
}

fn default_flash_duration() -> f32 {
    0.12 // new: DECISIONS 2026-12-03
}

fn load_flash_duration() -> f32 {
    let path = paths::repo_path("data/hit_feel.json");
    let Ok(text) = std::fs::read_to_string(&path) else {
        return default_flash_duration();
    };
    serde_json::from_str::<HitFeelFlash>(&text)
        .map(|cfg| cfg.flash_duration_sec.max(0.0))
        .unwrap_or_else(|_| default_flash_duration())
}

impl Zombies {
    pub fn new(device: &wgpu::Device, pack: &pack::ModelPack, defs: ZombieDefs) -> Self {
        let mut look_names = Vec::new();
        for def in defs.types.values() {
            for m in &def.models {
                if !look_names.contains(m) { look_names.push(m.clone()); }
            }
        }
        for fb in ["zombie_01", "zombie_02", "zombie_03"] {
            if !look_names.iter().any(|n| n == fb) { look_names.push(fb.to_string()); }
        }
        // Looks only named by POI buildings (data/poi.json `zombieModels`, e.g. the R42 police/medic
        // looks) are loaded too, or a chosen model would fall back to the first look.
        for name in spawning::extra_look_names() {
            if !look_names.contains(&name) { look_names.push(name); }
        }
        // V3 W4: the adapted variant looks (a tint of a walker model, one per variant).
        for (look, ..) in TINT_LOOKS {
            if !look_names.iter().any(|n| n.as_str() == *look) { look_names.push((*look).to_string()); }
        }
        // V10 RA: one extra look per boss: its base kind's model scaled up and tinted.
        let boss_looks: Vec<(String, String, [f32; 3], f32)> =
            game::bosses::BossConfig::load_default()
                .map(|cfg| {
                    cfg.bosses
                        .iter()
                        .filter_map(|b| {
                            let raw = defs.types.get(&b.base_kind)?.models.first()?.clone();
                            // A special's look is itself a tint of another model: use that one.
                            let model = TINT_LOOKS
                                .iter()
                                .find(|(look, ..)| *look == raw.as_str())
                                .map(|t| t.1.to_string())
                                .unwrap_or(raw);
                            Some((format!("boss_{}", b.id), model, b.tint, b.scale))
                        })
                        .collect()
                })
                .unwrap_or_default();
        for (look, ..) in &boss_looks {
            if !look_names.contains(look) { look_names.push(look.to_string()); }
        }
        let looks = look_names.iter().filter_map(|name| {
            // V10 Z1: the new specials reuse a walker model with a colour tint and a body scale.
            let tint = TINT_LOOKS.iter().find(|(look, _, _, _)| *look == name.as_str());
            // V10 RA: a boss look is its base kind's model, tinted and scaled by data/bosses.json.
            let boss = boss_looks.iter().find(|b| b.0.as_str() == name.as_str());
            let base_name = boss
                .map(|b| b.1.as_str())
                .or_else(|| tint.map(|t| t.1))
                .unwrap_or(name.as_str());
            let base = pack.find(base_name)?;
            let skel = base.skeleton.as_ref()?;
            let rig = engine::anim::Rig::new(skel);
            let eyes = (name == stalker_eyes::STALKER_LOOK)
                .then(|| rig.joint_index("head"))
                .flatten()
                .map(|head| stalker_eyes::eye_glow_mesh(device, head as u8));
            let tint_rgb = boss.map(|b| b.2).or_else(|| tint.map(|t| t.2));
            let tinted = tint_rgb.map(|t| tint_vertices(&base.vertices, t));
            let mesh = match &tinted {
                Some(verts) => engine::render::GpuMesh::new_with_lods(device, name, verts),
                None => engine::render::GpuMesh::new_with_lods(device, name, &base.vertices),
            };
            Some(Look {
                name: name.clone(),
                mesh,
                rig,
                clips: base.clips.clone(),
                eyes,
                scale: boss.map(|b| b.3).or_else(|| tint.map(|t| t.3)).unwrap_or(1.0),
            })
        }).collect();
        let herd_rad = defs.behaviour.herd_radius;
        let crawler_mover = CharacterMover::new(defs.behaviour.crawler_radius, defs.behaviour.crawler_height);
        let special_cfg = match SpecialConfig::from_repo() {
            Ok(cfg) => Some(Arc::new(cfg)),
            Err(e) => {
                log::warn!("data/special_zombies.json not loaded, specials use the old behaviour: {e}");
                None
            }
        };
        Self {
            looks,
            list: Vec::new(),
            defs,
            mover: CharacterMover::default(),
            crawler_mover,
            flow: FlowField::new(1.0, 64),
            flow_timer: 0.0,
            next_id: FIRST_ID,
            rng: 0x9E37_79B9_7F4A_7C15,
            kills: Vec::new(),
            stealth_kills: 0,
            spatial_grid: SpatialGrid::new(herd_rad, 256),
            nearby_buf: Vec::with_capacity(32),
            corpses: ZombieCorpses::new(),
            ragdolls: ragdoll_state::RagdollSystem::new(),
            corpse_buf: Vec::with_capacity(16),
            game_time: 0.0,
            player_in_safe_zone: false,
            player_unreachable: false,
            hordes: game::horde::HordeSet::new(),
            total_kills: 0,
            tracker: ZombieEventTracker::new(),
            camp_center: None,
            camp_wall_radius: 20.0, // data: hud.json horde_events camp_wall_radius_m
            influence: new_influence(),
            wind: glam::Vec2::ZERO,
            wind_cfg: new_wind_cfg(),
            noise_muffle: 0.0,
            player_visibility: 1.0,
            night_speed_mult: 1.0,
            night_hearing_mult: 1.0,
            special_cfg,
            anim_cfg: game::zombie::anim_fade::ZombieAnimConfig::from_repo().unwrap_or_default(),
            far_cfg: game::far_lod::FarZombieConfig::load_default().unwrap_or_default(),
            shove_cfg: game::springs::SpringConfig::load()
                .unwrap_or_else(|e| panic!("failed to load data/springs.json: {e}")),
            frame_index: 0,
            tactics_cfg: game::horde_tactics::HordeTacticsConfig::load_default().unwrap_or_default(),
            siege_routes: std::collections::HashMap::new(),
            pile_tracker: game::horde_tactics::PileTracker::new(),
            pile_overrides: std::collections::HashMap::new(),
            pile_spots: Vec::new(),
            weakest_wall_spot: None,
            hit_flash_duration: load_flash_duration(),
            boss_armor: Default::default(),
            blood_events: Vec::new(),
            gore: gore_state::GoreState::load(),
            acid: game::zombie::AcidPuddles::new(),
            acid_blobs: Vec::new(),
            event_speed_mult: 1.0,
            adapt: Default::default(),
            adapt_kills: Vec::new(),
            stalker_cfg: stalker_spawn::load_stalker_cfg(),
            player_facing: glam::Vec3::ZERO,
        }
    }

    /// Invalidates cached flow/obstacle cells (call when doors or walls change).
    pub fn forget_flow(&mut self) {
        self.flow.forget();
    }

    /// Number of living zombies currently in the far kinematic LOD band.
    pub fn far_count(&self) -> usize {
        self.list.iter().filter(|z| !z.health.is_dead() && z.is_far).count()
    }

    /// Drains queued `(position, died_now)` blood events from hits since the last call.
    pub fn take_blood_events(&mut self) -> Vec<(Vec3, bool)> {
        std::mem::take(&mut self.blood_events)
    }

    pub(super) fn tick_hit_flash(list: &mut [Zombie], dt: f32) {
        for z in list {
            z.hit_flash_timer = (z.hit_flash_timer - dt).max(0.0);
        }
    }

    #[cfg(test)]
    pub(super) fn new_for_test(defs: ZombieDefs, hit_flash_duration: f32) -> Self {
        let herd_rad = defs.behaviour.herd_radius;
        let crawler_mover =
            CharacterMover::new(defs.behaviour.crawler_radius, defs.behaviour.crawler_height);
        Self {
            looks: Vec::new(),
            list: Vec::new(),
            defs,
            mover: CharacterMover::default(),
            crawler_mover,
            flow: FlowField::new(1.0, 64),
            flow_timer: 0.0,
            next_id: FIRST_ID,
            rng: 0x9E37_79B9_7F4A_7C15,
            kills: Vec::new(),
            stealth_kills: 0,
            spatial_grid: SpatialGrid::new(herd_rad, 256),
            nearby_buf: Vec::with_capacity(32),
            corpses: ZombieCorpses::new(),
            ragdolls: ragdoll_state::RagdollSystem::new(),
            corpse_buf: Vec::with_capacity(16),
            game_time: 0.0,
            player_in_safe_zone: false,
            player_unreachable: false,
            hordes: game::horde::HordeSet::new(),
            total_kills: 0,
            tracker: ZombieEventTracker::new(),
            camp_center: None,
            camp_wall_radius: 20.0,
            influence: new_influence(),
            wind: glam::Vec2::ZERO,
            wind_cfg: new_wind_cfg(),
            noise_muffle: 0.0,
            player_visibility: 1.0,
            night_speed_mult: 1.0,
            night_hearing_mult: 1.0,
            special_cfg: None,
            anim_cfg: game::zombie::anim_fade::ZombieAnimConfig::default(),
            far_cfg: game::far_lod::FarZombieConfig::default(),
            shove_cfg: game::springs::SpringConfig::load()
                .unwrap_or_else(|e| panic!("failed to load data/springs.json: {e}")),
            frame_index: 0,
            tactics_cfg: game::horde_tactics::HordeTacticsConfig::default(),
            siege_routes: std::collections::HashMap::new(),
            pile_tracker: game::horde_tactics::PileTracker::new(),
            pile_overrides: std::collections::HashMap::new(),
            pile_spots: Vec::new(),
            weakest_wall_spot: None,
            hit_flash_duration,
            boss_armor: Default::default(),
            blood_events: Vec::new(),
            gore: gore_state::GoreState::load(),
            acid: game::zombie::AcidPuddles::new(),
            acid_blobs: Vec::new(),
            event_speed_mult: 1.0,
            adapt: Default::default(),
            adapt_kills: Vec::new(),
            stalker_cfg: None,
            player_facing: glam::Vec3::ZERO,
        }
    }
}

/// R79: the influence maps from `data/influence.json`, centred on the origin until the first frame.
/// R88: the wind-carry numbers; a broken file panics at start, like the other data files.
fn new_wind_cfg() -> game::wind_carry::WindCarryConfig {
    game::wind_carry::WindCarryConfig::load().unwrap_or_else(|e| panic!("failed to load data/wind_carry.json: {e}"))
}

fn new_influence() -> game::influence::InfluenceMaps {
    let cfg = game::influence::InfluenceConfig::load_default().expect("data/influence.json must load");
    game::influence::InfluenceMaps::new(cfg, Vec3::ZERO)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use engine::anim::Rig;

    /// MINE-8C: a zombie clip that leaves its rig in the rest (bind) pose would draw the zombie as a
    /// T-pose. This checks every baked zombie look and clip on the CPU (no GPU needed), which is the
    /// state the mine's normal `spawn_kind` zombies get too.
    #[test]
    fn mine_spawn_zombie_looks_pose_off_the_rest_pose() {
        let path = paths::repo_path("assets/models.pack");
        if !path.exists() {
            eprintln!("{} missing: run the baker first", path.display());
            return;
        }
        let pack = pack::ModelPack::load(&path).expect("assets/models.pack must decode");
        let mut broken = BTreeSet::new();
        for m in pack.models.iter().filter(|m| m.name.starts_with("zombie")) {
            let Some(skel) = &m.skeleton else { continue };
            let rig = Rig::new(skel);
            if m.clips.is_empty() {
                broken.insert(format!("{}: no clips", m.name));
                continue;
            }
            for clip in &m.clips {
                let rest = rig.rest_pose().to_vec();
                let posed = rig.local_pose(clip, 0.1);
                let delta: f32 = posed
                    .iter()
                    .zip(&rest)
                    .map(|(p, r)| p.0.distance(r.0) + p.2.distance(r.2) + (1.0 - p.1.dot(r.1).abs()))
                    .sum();
                if delta < 1e-4 {
                    broken.insert(format!("{} / {}", m.name, clip.name));
                }
            }
        }
        assert!(broken.is_empty(), "zombie clips that give the rest (T) pose: {broken:?}");
    }
}
