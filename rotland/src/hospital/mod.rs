//! St. Jude Hospital in the game (V10 W4A): the second inside world. The building stands near a
//! town; its blocks are built once from `world::hospital`, drawn near the player and made solid near
//! the player. `inside` decides inside mode (the camera is past the inner door: only the hospital is
//! drawn), `draw` picks the blocks, `props` dresses the rooms, `zombies` wakes the spawn points and
//! `spot` places the player for `--hospital`.

mod draw;
mod inside;
mod props;
mod solid;
mod spot;
#[cfg(test)]
mod tests;
pub mod zombies;

use std::sync::Arc;

/// Extra-systems save id for the hospital zombie dead map (V10 PD).
pub const HOSPITAL_SAVE_ID: &str = "hospital";

use engine::render::{GpuMesh, SpotLight};
use glam::Vec3;
use physics::{ColliderHandle, PhysicsWorld};
use world::hospital::{
    self as world_hospital, HospitalBlockMesh, HospitalConfig, HospitalLayout, HospitalSite,
};
use world::inside_world::{InsideLampSettings, InsideView};
use world::{LootSpot, WorldGenerator};

use crate::light_underground::SubwayDarkConfig;
use crate::props::PropLibrary;

pub use inside::{HospitalFrameInfo, HospitalStats};
pub use spot::{HospitalPose, HospitalSpot};

/// How far down a floor is looked for (metres): one storey is 4 m, so this always finds the floor.
const FLOOR_RAY_M: f32 = 12.0;

/// One hospital block: its world box, the parts it touches, the render mesh until uploaded, the GPU
/// mesh, and the collider mesh with its handle while solid.
pub struct HospitalBlock {
    pub bounds: (Vec3, Vec3),
    pub parts: Vec<usize>,
    pub render: Option<HospitalBlockMesh>,
    pub gpu: Option<GpuMesh>,
    pub collider_pos: Vec<[f32; 3]>,
    pub collider_tris: Vec<[u32; 3]>,
    pub handle: Option<ColliderHandle>,
}

/// The hospital of this world: its layout, where it stands, its blocks, props and zombie state.
pub struct HospitalWorld {
    cfg: HospitalConfig,
    /// The hospital's entry of the inside-world list (V10 W3/W4A): outside parts, lamps and ranges.
    inside: crate::inside_world::InsideWorld,
    site: HospitalSite,
    seed: i32,
    blocks: Vec<HospitalBlock>,
    props: props::HospitalProps,
    /// Every lamp in world metres (the nearest ones are used in inside mode).
    lamps: Vec<SpotLight>,
    /// The dark underground numbers (`data/subway_dark.json`), None when the file cannot be read.
    dark: Option<Arc<SubwayDarkConfig>>,
    /// Every loot container inside, for the crate interaction.
    crates: Vec<LootSpot>,
    /// What the last frame drew (for the stats).
    pub frame: HospitalStats,
    /// The zombies inside (spawn, despawn, respawn).
    pub zombies: zombies::HospitalZombieRuntime,
}

impl HospitalWorld {
    /// Builds this world's hospital. None when data/hospital.json cannot be read or the world has no
    /// town to stand near.
    pub fn start(world_gen: &WorldGenerator, seed: i32) -> Option<Self> {
        let cfg = match HospitalConfig::load() {
            Ok(c) => c,
            Err(e) => {
                log::warn!("hospital: {e}; no hospital");
                return None;
            }
        };
        let height = |x: f32, z: f32| world_gen.height(x, z);
        let Some(site) = world_hospital::place_near_town(world_gen.towns(), seed, &cfg, &height)
        else {
            log::warn!("hospital: this world has no town to stand near");
            return None;
        };
        log::info!(
            "hospital: street door at {:?}, yaw {:.2}",
            site.origin,
            site.yaw
        );
        let inside = match crate::inside_world::hospital_inside(&cfg, site) {
            Ok(inside) => inside,
            Err(e) => {
                log::warn!("hospital: {e}; no hospital");
                return None;
            }
        };
        log::info!(
            "inside world '{}': portal at {:?}",
            inside.def.id,
            inside.portal
        );
        let blocks = build_world_blocks(&cfg, &site);
        let lamps = world_lamps(&cfg, &site, &inside.def.lamps);
        let dark = SubwayDarkConfig::from_repo().ok().map(Arc::new);
        let crates = loot_spots(&cfg, &site, seed);
        let zombies = zombies::HospitalZombieRuntime::new(&cfg, seed);
        Some(Self {
            cfg,
            inside,
            site,
            seed,
            blocks,
            props: props::HospitalProps::default(),
            lamps,
            dark,
            crates,
            frame: HospitalStats::default(),
            zombies,
        })
    }

    /// The finished blocks (for tests and checks).
    /// Restores the zombie dead map saved under `HOSPITAL_SAVE_ID` (PA adds `load_save` to zombies.rs).
    pub fn load_save(&mut self, value: &serde_json::Value) {
        self.zombies.load_save(value);
    }

    pub fn blocks(&self) -> &[HospitalBlock] {
        &self.blocks
    }

    /// The hospital's inside world (entry #2 of data/inside_worlds.json).
    pub fn inside(&self) -> &crate::inside_world::InsideWorld {
        &self.inside
    }

    /// The loot containers inside (for the crate interaction).
    pub fn crates(&self) -> &[LootSpot] {
        &self.crates
    }

    /// The loot containers within `max_m` of a world point.
    pub fn crates_near(&self, at: Vec3, max_m: f32) -> Vec<LootSpot> {
        let r2 = max_m * max_m;
        self.crates
            .iter()
            .filter(|c| c.position.distance_squared(at) < r2)
            .cloned()
            .collect()
    }

    /// Hospital-local metres to world metres (the story notes use it, V10 P3 RB).
    pub fn local_to_world(&self, local: Vec3) -> Vec3 {
        self.site.to_world(local)
    }

    /// Where the camera is in the hospital (see `classify`).
    pub fn view_state(&self, camera: Vec3) -> InsideView {
        let layout = HospitalLayout::new(&self.cfg);
        self.inside.view(&layout, self.site.to_local(camera))
    }

    /// Zombie activation: whether `at` is in inside mode and the graph hops from its room to every
    /// part (`usize::MAX` for unreachable).
    pub fn zombie_graph(&self, at: Vec3) -> (bool, Vec<usize>) {
        let view = self.view_state(at);
        let hops = view
            .part
            .map(|p| world_hospital::hops_from(&self.cfg, p))
            .unwrap_or_default();
        (view.inside, hops)
    }

    /// Steps the zombies inside. Call while the hospital exists.
    pub fn tick_zombies(
        &mut self,
        z: &mut crate::zombies::Zombies,
        physics: &PhysicsWorld,
        day: u32,
        player: Vec3,
        play: &mut crate::app::state::PlaySide,
    ) {
        let (inside, hops) = self.zombie_graph(player);
        let hops_max = self.inside.def.draw.visible_hops;
        self.zombies
            .tick(z, physics, &self.site, hops_max, inside, &hops, day, player, play);
    }

    /// The floor under a world point (the first solid surface straight down), or None.
    pub fn floor_under(&self, physics: &PhysicsWorld, at: Vec3) -> Option<f32> {
        physics
            .raycast(at, Vec3::NEG_Y, FLOOR_RAY_M)
            .map(|hit| hit.point.y)
    }

    /// Takes in what is ready and keeps the blocks near the player uploaded and solid. Once a frame.
    pub fn pump(&mut self, device: &wgpu::Device, physics: &mut PhysicsWorld, player: Vec3) {
        draw::upload_near(
            device,
            &mut self.blocks,
            player,
            self.inside.def.draw.range_m,
            self.inside.def.draw.uploads_per_frame,
        );
        self.sync_solid(physics, player);
    }

    /// Nothing is built in the background (the hospital is small), so waiting is a no-op.
    pub fn wait_built(&self) {}

    /// Where a spot stands in the world (`--hospital`).
    pub fn spot_pose(&self, which: HospitalSpot) -> Option<HospitalPose> {
        spot::pose(which, &self.cfg, &self.site)
    }
}

/// Distance from a point to a box in metres (0 inside). `lo` and `hi` are the box corners.
pub fn dist_to_box(p: Vec3, (lo, hi): (Vec3, Vec3)) -> f32 {
    (p - p.clamp(lo, hi)).length()
}

/// The world blocks of one hospital: every mesh moved to world metres, with its collider triangles.
fn build_world_blocks(cfg: &HospitalConfig, site: &HospitalSite) -> Vec<HospitalBlock> {
    world_hospital::build_blocks(cfg)
        .into_iter()
        .map(|m| {
            let bounds = world_bounds(site, m.bounds);
            let positions: Vec<Vec3> = m.positions.iter().map(|&p| site.to_world(p)).collect();
            let collider_pos = positions.iter().map(|p| p.to_array()).collect();
            let collider_tris = m.indices.as_chunks::<3>().0.to_vec();
            let parts = m.parts;
            let render = HospitalBlockMesh {
                positions,
                indices: m.indices,
                colors: m.colors,
                bounds,
                parts: parts.clone(),
            };
            HospitalBlock {
                bounds,
                parts,
                render: Some(render),
                gpu: None,
                collider_pos,
                collider_tris,
                handle: None,
            }
        })
        .collect()
}

/// The world-space box around a hospital-local box (its eight corners moved and re-boxed).
fn world_bounds(site: &HospitalSite, (lo, hi): (Vec3, Vec3)) -> (Vec3, Vec3) {
    let mut min = Vec3::splat(f32::MAX);
    let mut max = Vec3::splat(f32::MIN);
    for i in 0..8 {
        let pick = |bit: usize, a: f32, b: f32| if i & bit == 0 { a } else { b };
        let corner = Vec3::new(
            pick(1, lo.x, hi.x),
            pick(2, lo.y, hi.y),
            pick(4, lo.z, hi.z),
        );
        let w = site.to_world(corner);
        min = min.min(w);
        max = max.max(w);
    }
    (min, max)
}

/// The world-space spot lights of the hospital (the layout's lamp positions).
fn world_lamps(
    cfg: &HospitalConfig,
    site: &HospitalSite,
    settings: &InsideLampSettings,
) -> Vec<SpotLight> {
    world_hospital::local_lamps(cfg)
        .into_iter()
        .map(|p| SpotLight {
            position: site.to_world(p),
            direction: Vec3::NEG_Y,
            range: settings.range_m,
            angle_deg: settings.angle_deg,
            color: Vec3::from_array(settings.rgb),
            energy: settings.energy,
        })
        .collect()
}

/// The loot containers inside as world loot spots. The model is drawn by the hospital props, so the
/// spot draws no crate of its own (`model: Some("")`).
fn loot_spots(cfg: &HospitalConfig, site: &HospitalSite, seed: i32) -> Vec<LootSpot> {
    world_hospital::containers(cfg, seed)
        .into_iter()
        .enumerate()
        .map(|(i, c)| {
            let room = cfg.rooms.get(c.part).map_or("", |r| r.id.as_str());
            LootSpot {
                crate_id: format!("hospital-{room}-{i}"),
                position: site.to_world(c.local),
                yaw: props::world_yaw(site, c.local, c.yaw),
                biome: site.biome,
                tier: 1,
                table: Some(c.table),
                model: Some(String::new()),
            }
        })
        .collect()
}

impl HospitalWorld {
    /// The furniture is built once from the pack, then drawn like any prop.
    pub fn ensure_dressed(
        &mut self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        library: &mut PropLibrary,
    ) {
        self.props
            .build(device, pack, library, &self.cfg, &self.site, self.seed);
    }
}
