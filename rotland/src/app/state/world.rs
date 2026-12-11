//! World and render state.

use std::collections::HashMap;
use std::sync::Arc;

use engine::render::{Camera, LitRenderer};
use game::PoiZombieSite;
use glam::{Mat4, Vec3};
use world::{LootSpot, WorldGenerator};

use crate::{campfire_mesh, props, streaming};

/// GPU renderer, camera, models, and visual batches.
#[derive(Default)]
pub struct RenderState {
    pub renderer: Option<LitRenderer>,
    /// The one post pass (tonemap + night vision), R73.
    pub post: Option<engine::render::post::PostPass>,
    /// Glow and smooth-edge switches for this frame (R74), set from the graphics preset and settings.
    pub post_options: engine::render::post::PostOptions,
    pub camera: Camera,
    pub bones: Vec<Mat4>,
    pub library: props::PropLibrary,
    pub pack: Option<pack::ModelPack>,
    pub campfire_meshes: Option<campfire_mesh::CampfireMeshes>,
    /// R76: most small lights this frame (graphics preset; 0 until the preset is applied).
    pub lamp_count: usize,
    /// V22-T3: fog distances and detail distance scale from the graphics preset.
    pub view: rotland_ui::graphics_presets::ViewDistance,
    /// R76: this frame's small lights as (position, range), for the F1 radii view.
    pub lamp_debug: Vec<(glam::Vec3, f32)>,
    /// R78: F1 zombie views for this frame (empty unless a view is on).
    pub zombie_views: crate::zombies::debug_views::ZombieViews,
    /// R90: F1 navigation mesh & agent path lines (filled only when nav view is active).
    pub nav_debug: game::nav::NavDebugSnapshot,
    pub pending_weapon_model: Option<Option<String>>,
    pub car_markers: crate::car_visuals::CarMarkers,
    pub car_emissives: Option<crate::car_visuals::CarEmissiveMeshes>,
    pub car_smoke: crate::car_visuals::CarSmokeSystem,
    pub fps: f32,
    pub flashlight_on: bool,
    /// V22-S3: `--no-occlusion` turns the occlusion pass off for this run (for picture comparison).
    pub occlusion_disabled: bool,
    /// V22-S3: what the occlusion pass skipped this frame.
    pub occlusion: crate::view_cull::OcclusionStats,
    pub scratch_beds: Vec<props::Placed>,
    /// Toxic cloud puffs (R32-07).
    pub toxic_cloud_view: crate::toxic_cloud_view::ToxicCloudView,
    pub toxic_puff_scratch: Vec<crate::toxic_cloud_view::PuffInstance>,
    /// Short-range ground detail layer around the player (R35-01).
    pub ground_detail: crate::ground_detail::GroundDetailLayer,
    /// Pooled explosion VFX and camera shake (R36-05).
    pub explosion_view: crate::explosion_view::ExplosionView,
    /// Gun feel view kick, FP kick, and muzzle flash (R36-01).
    pub gun_feel: crate::gun_feel_view::GunFeelView,
    /// Weapon attachment meshes and mount-point offsets (R37-08).
    pub attachment_view: Option<crate::attachment_view::AttachmentView>,
    /// Crows and flapping flags/plastic in New Halden (R41-05).
    pub metro_life: crate::metro_life::MetroLife,
    /// Pooled ground blood marks and their one-batch renderer (R55).
    pub blood_pool: game::BloodPool,
    pub blood_splat: crate::blood_marks::BloodSplatRenderer,
    pub blood_scratch: Vec<crate::blood_marks::BloodSplatInstance>,
    /// R85: bullet holes on walls and ground (pool, timing and batch).
    pub hole_fx: crate::bullet_holes::HoleFx,
    /// R88: puddles on wet ground and footprints in snow and mud.
    pub wet: crate::app::frame_wet::WetWorld,
    /// R87: wound marks, stumps and flying limb pieces.
    pub(crate) gore_view: crate::gore_view::GoreView,
    /// R85: sparks, smoke, dust and fire on the GPU particle system.
    pub particle_fx: crate::particle_fx::ParticleFx,
    /// The mineral mine of this world (MINE-2B); None when the world has none.
    pub mine: Option<crate::mine::MineWorld>,
}

/// Terrain, streaming chunks, static physics, trees, and POI markers.
#[derive(Default)]
pub struct WorldState {
    pub world_gen: Option<Arc<WorldGenerator>>,
    pub streamer: Option<streaming::Streamer>,
    pub physics: physics::PhysicsWorld,
    pub trees: game::TreeFelling,
    /// MINE-5: the ore rocks of the world's mine (None when the world has no mine).
    pub ore: Option<game::OreNodes>,
    /// MINE-7: mine zombie runtime (spawned/dead/respawn + save); None until a mine ticks.
    pub mine_zombies: Option<crate::mine::zombies::MineZombieRuntime>,
    /// V10 Z4: boss zombies (one per place, see `crate::bosses`).
    pub bosses: Option<crate::bosses::BossRuntime>,
    /// V10 W4B: the Sector 4 Bunker inside world of this world; None when the world has none.
    pub bunker: Option<crate::bunker::BunkerWorld>,
    /// V10 W4B: bunker zombie runtime (spawned/dead/respawn + save); None until a bunker ticks.
    pub bunker_zombies: Option<crate::bunker::zombies::BunkerZombieRuntime>,
    /// V10 W5 W4C: the New Halden Sewers inside world of this world; None when the world has no city.
    pub sewers: Option<crate::sewers::SewersWorld>,
    /// V10 W5 W4C: sewer zombie runtime (spawned/dead/respawn + save); None until the sewers tick.
    pub sewers_zombies: Option<crate::sewers::zombies::SewerZombieRuntime>,
    /// V10 W4A: the St. Jude Hospital inside world of this world; None when the world has no town.
    pub hospital: Option<crate::hospital::HospitalWorld>,
    /// V10 W6 W4D: the Ruined Mall inside world of this world; None when the world has no city or town.
    pub mall: Option<crate::mall::MallWorld>,
    pub falling: HashMap<String, (glam::IVec2, streaming::TreeSlot)>,
    pub poi_markers: HashMap<String, Vec<Vec3>>,
    pub poi_zombies: Option<game::PoiZombies>,
    pub near_crates_scratch: Vec<LootSpot>,
    pub poi_zombie_sites: Vec<PoiZombieSite>,
    pub poi_sites_generation: u64,
    pub tracked_zombie_scratch: Vec<u64>,
    pub cleared_poi_scratch: Vec<String>,
    pub army_line_brute_day: Option<i32>,
    pub camps: Vec<glam::Vec2>,
    pub last_chunk_count: usize,
    pub nav: crate::nav_play::NavPlay,
}

impl WorldState {
    pub fn height(&self, x: f32, z: f32) -> f32 {
        self.world_gen.as_ref().map_or(0.0, |w| w.height(x, z))
    }
}
