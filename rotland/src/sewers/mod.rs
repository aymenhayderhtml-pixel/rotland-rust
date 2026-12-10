//! The New Halden Sewers in the game (V10 W5 W4C). The brick interior is built once per world from
//! `data/sewers.json` (`world::sewers`), uploaded and drawn near the player (`draw`), and made solid
//! near the player (`solid`). `inside` decides inside mode, `props` places the furniture and loot,
//! `spot` puts the player at the manhole, a junction or the pump room, `zombies` runs the zombies
//! inside. The manhole is entry #4 of `data/inside_worlds.json` and stands on a New Halden street.

mod build;
mod draw;
mod inside;
mod lamps;
mod props;
mod solid;
mod spot;
#[cfg(test)]
mod tests;
pub mod zombies;

use std::sync::Arc;

use engine::render::GpuMesh;
use glam::Vec3;
use physics::{ColliderHandle, PhysicsWorld};
use serde::Deserialize;
use world::sewers::{SewerBlockMesh, SewerLayout, SewerSite, SewersConfig};
use world::{LootSpot, WorldGenerator};

pub use inside::SewersStats;
pub use spot::SewerSpot;

/// The `game` block of data/sewers.json: draw and solid ranges, upload rate and spot numbers.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SewersGame {
    pub draw_range_m: f32,
    pub solid_range_m: f32,
    pub solid_off_extra_m: f32,
    pub uploads_per_frame: usize,
    pub entrance_spot_m: f32,
    pub hall_space: String,
    pub hall_facing: [f32; 3],
    pub floor_ray_m: f32,
    /// Parts seen from outside (space ids); the camera elsewhere in the sewers is inside.
    pub outside_parts: Vec<String>,
    pub visible_hops: usize,
    pub inside_sdf_m: f32,
    pub actor_keep_m: f32,
    /// Inside mode: how many nearest sewer lamps light the moving things.
    pub dynamic_lamps: usize,
}

#[derive(Deserialize)]
struct SewersFile {
    game: SewersGame,
}

impl SewersGame {
    /// Reads the `game` block of data/sewers.json.
    pub fn load() -> Result<Self, String> {
        let path = paths::try_repo_path("data/sewers.json").map_err(|e| format!("data/sewers.json: {e}"))?;
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        serde_json::from_str::<SewersFile>(&text).map(|f| f.game).map_err(|e| format!("data/sewers.json game: {e}"))
    }
}

/// One brick block: its world box, the render mesh until it is uploaded, the GPU mesh, and the
/// collider mesh (world metres) with its handle while it is solid.
pub struct SewerBlock {
    pub bounds: (Vec3, Vec3),
    /// Parts of the layout this block touches (one space per block).
    pub parts: Vec<usize>,
    pub render: Option<SewerBlockMesh>,
    pub gpu: Option<GpuMesh>,
    pub collider_pos: Vec<[f32; 3]>,
    pub collider_tris: Vec<[u32; 3]>,
    pub handle: Option<ColliderHandle>,
}

/// The sewers of this world: its layout, blocks, lamps, furniture and game numbers.
pub struct SewersWorld {
    game: SewersGame,
    /// The sewers' entry of the inside-world list: outside parts, lamps and ranges.
    inside: crate::inside_world::InsideWorld,
    cfg: SewersConfig,
    layout: Arc<SewerLayout>,
    site: SewerSite,
    blocks: Vec<SewerBlock>,
    /// Every sewer lamp in world metres (nearest ones are used in inside mode).
    lamps: Vec<lamps::SewerLamp>,
    /// The dark underground numbers (data/subway_dark.json), None when the file cannot be read.
    dark: Option<Arc<crate::light_underground::SubwayDarkConfig>>,
    /// The dressed furniture, built once from the pack.
    props: props::SewerProps,
    /// What the last frame drew (for the stats).
    frame: SewersStats,
    /// Loot containers inside (junctions, the pump room, the deep tunnel).
    loot: Vec<LootSpot>,
}

impl SewersWorld {
    /// Builds this world's sewers. None when the world has no manhole site or its data cannot be read.
    pub fn start(world_gen: &WorldGenerator) -> Option<Self> {
        let placement = world_gen.sewer_placement()?;
        let game = match SewersGame::load() {
            Ok(g) => g,
            Err(e) => {
                log::warn!("sewers: {e}; the sewers are not built");
                return None;
            }
        };
        let (cfg, site) = (placement.cfg.clone(), placement.site);
        log::info!("sewers: manhole at {:?}, yaw {:.2}", site.origin, site.yaw);
        let inside = match crate::inside_world::sewers_inside(&cfg, site) {
            Ok(inside) => inside,
            Err(e) => {
                log::warn!("sewers: {e}; the sewers are not built");
                return None;
            }
        };
        log::info!("inside world '{}': portal at {:?}", inside.def.id, inside.portal);
        crate::inside_world::warn_sewers_on_mismatch(&inside.def, &game);
        let layout = Arc::new(SewerLayout::new(&cfg));
        let blocks = build::build_blocks(&cfg, &layout, site);
        let lamps = lamps::world_lamps(&cfg, &site, &inside.def.lamps);
        let dark = crate::light_underground::SubwayDarkConfig::from_repo().ok().map(Arc::new);
        let biome = world_gen.biome(site.origin.x, site.origin.z);
        let loot = loot_spots(&cfg, site, biome);
        log::info!("sewers: {} blocks, {} lamps, {} loot containers", blocks.len(), lamps.len(), loot.len());
        Some(Self {
            game,
            inside,
            cfg,
            layout,
            site,
            blocks,
            lamps,
            dark,
            props: props::SewerProps::default(),
            frame: SewersStats::default(),
            loot,
        })
    }

    /// The finished blocks (for tests and checks).
    pub fn blocks(&self) -> &[SewerBlock] {
        &self.blocks
    }

    /// The game numbers in use.
    pub fn game(&self) -> &SewersGame {
        &self.game
    }

    /// The sewers' inside world (entry #4 of data/inside_worlds.json).
    pub fn inside(&self) -> &crate::inside_world::InsideWorld {
        &self.inside
    }

    /// The layout graph.
    pub fn layout(&self) -> &SewerLayout {
        &self.layout
    }

    /// Where the manhole stands in the world.
    pub fn site(&self) -> SewerSite {
        self.site
    }

    /// Sewers-local metres to world metres.
    pub fn local_to_world(&self, local: Vec3) -> Vec3 {
        self.site.to_world(local)
    }

    /// The speed multiplier while the player walks in the water channel (None when dry).
    pub fn water_speed_at(&self, at: Vec3) -> Option<f32> {
        let local = self.site.to_local(at);
        self.layout.water_at(local).map(|_| self.cfg.water_speed_multiplier)
    }

    /// How deep the player stands in the water channel (None when dry).
    pub fn water_depth_at(&self, at: Vec3) -> Option<f32> {
        self.layout.water_at(self.site.to_local(at))
    }

    /// Loot containers within `reach` of the player (for the crate interaction).
    pub fn near_crates(&self, at: Vec3, reach: f32) -> Vec<LootSpot> {
        self.loot.iter().filter(|s| s.position.distance(at) <= reach).cloned().collect()
    }

    /// Takes in the finished blocks: uploads the nearest ones and updates the colliders near the
    /// player. Once per frame, before drawing.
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
}

/// Distance from a point to a box in metres (0 inside). `lo` and `hi` are the box corners.
pub fn dist_to_box(p: Vec3, (lo, hi): (Vec3, Vec3)) -> f32 {
    (p - p.clamp(lo, hi)).length()
}

/// The loot containers of the sewers in world metres: one `LootSpot` per data entry (the crate id
/// is stable, so a container opened once stays open).
fn loot_spots(cfg: &SewersConfig, site: SewerSite, biome: world::BiomeId) -> Vec<LootSpot> {
    cfg.loot
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let mut spot = LootSpot::with_tier(
                format!("sewers:{}:{i}", l.space),
                site.to_world(Vec3::from_array(l.at)),
                0.0,
                biome,
                3,
            );
            spot.table = Some(l.table.clone());
            spot.model = l.model.clone();
            spot
        })
        .collect()
}
