//! The mineral mine in the game (MINE-2B). The cave rock is built once per world in a background
//! thread (`build`), uploaded and drawn near the player (`draw`), and made solid near the player
//! (`solid`). `spot` places the player at the entrance or on the level 1 hall floor. In-game numbers
//! live in data/mine.json under `game`.

mod build;
mod draw;
mod solid;
mod spot;
#[cfg(test)]
mod tests;

use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;

use engine::render::GpuMesh;
use glam::{Vec2, Vec3};
use physics::{ColliderHandle, PhysicsWorld};
use serde::Deserialize;
use world::mine::{MineConfig, MineSite};
use world::WorldGenerator;

pub use spot::{MineSpot, SpotPose};

use build::BuildMsg;

/// The `game` block of data/mine.json: draw and solid ranges, upload rate and spot numbers.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MineGame {
    pub draw_range_m: f32,
    pub solid_range_m: f32,
    pub solid_off_extra_m: f32,
    pub uploads_per_frame: usize,
    pub entrance_spot_m: f32,
    pub hall_node: String,
    pub hall_facing: [f32; 3],
    pub floor_ray_m: f32,
}

#[derive(Deserialize)]
struct MineFile {
    game: MineGame,
}

impl MineGame {
    /// Reads the `game` block of data/mine.json.
    pub fn load() -> Result<Self, String> {
        let path = paths::try_repo_path("data/mine.json").map_err(|e| format!("data/mine.json: {e}"))?;
        let text = std::fs::read_to_string(&path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        serde_json::from_str::<MineFile>(&text).map(|f| f.game).map_err(|e| format!("data/mine.json game: {e}"))
    }
}

/// One cave block: its world box, the render mesh until it is uploaded, the GPU mesh, and the
/// collider mesh (world metres) with its handle while it is solid.
pub struct MineBlock {
    pub bounds: (Vec3, Vec3),
    pub render: Option<world::mine::MineBlockMesh>,
    pub gpu: Option<GpuMesh>,
    pub collider_pos: Vec<[f32; 3]>,
    pub collider_tris: Vec<[u32; 3]>,
    pub handle: Option<ColliderHandle>,
}

/// The mine of this world: the build thread's channel, the finished blocks and the game numbers.
pub struct MineWorld {
    game: MineGame,
    cfg: MineConfig,
    site: MineSite,
    rx: Receiver<BuildMsg>,
    finished: bool,
    deterministic: bool,
    blocks: Vec<MineBlock>,
    /// Milliseconds the background build took (0 until it is done).
    pub build_ms: f32,
}

impl MineWorld {
    /// Starts the background build of this world's mine. None when the world has no mine or
    /// data/mine.json cannot be read. `deterministic` (scene runs) makes `pump` wait for the build.
    pub fn start(world_gen: &Arc<WorldGenerator>, deterministic: bool) -> Option<Self> {
        let placement = world_gen.mine_placement()?;
        let game = match MineGame::load() {
            Ok(g) => g,
            Err(e) => {
                log::warn!("mine: {e}; the mine is not built");
                return None;
            }
        };
        let (cfg, site) = (placement.cfg.clone(), placement.site);
        log::info!("mine: mouth at {:?}, yaw {:.2}", site.origin, site.yaw);
        let rx = build::spawn(world_gen.clone(), cfg.clone(), site, world_gen.seed());
        Some(Self { game, cfg, site, rx, finished: false, deterministic, blocks: Vec::new(), build_ms: 0.0 })
    }

    /// The finished and in-progress blocks (for tests and checks).
    pub fn blocks(&self) -> &[MineBlock] {
        &self.blocks
    }

    /// The game numbers in use.
    pub fn game(&self) -> &MineGame {
        &self.game
    }

    pub(super) fn blocks_mut(&mut self) -> &mut [MineBlock] {
        &mut self.blocks
    }

    /// Where a spot stands in the world (None when the mine's data has no such node).
    pub fn spot_pose(&self, spot: MineSpot) -> Option<SpotPose> {
        spot::pose(spot, &self.cfg, &self.game, &self.site)
    }

    /// Takes in what the build thread has finished. Once per frame, before drawing.
    /// Scene runs wait for the whole mine when the player is near it; then the blocks are uploaded
    /// (nearest first, `uploadsPerFrame`) and the solid blocks near the player are updated.
    pub fn pump(&mut self, device: &wgpu::Device, physics: &mut PhysicsWorld, player: Vec3) {
        self.receive_ready();
        if self.deterministic && !self.finished && self.near(player) {
            self.wait_built();
        }
        draw::upload_near(device, &mut self.blocks, player, self.game.draw_range_m, self.game.uploads_per_frame);
        self.sync_solid(physics, player);
    }

    /// Waits until every block is built (used by spots and scene runs).
    pub fn wait_built(&mut self) {
        while !self.finished {
            match self.rx.recv() {
                Ok(msg) => self.accept(msg),
                Err(_) => self.finished = true,
            }
        }
    }

    fn receive_ready(&mut self) {
        loop {
            match self.rx.try_recv() {
                Ok(msg) => self.accept(msg),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.finished = true;
                    break;
                }
            }
        }
    }

    fn accept(&mut self, msg: BuildMsg) {
        match msg {
            BuildMsg::Block(block) => self.blocks.push(*block),
            BuildMsg::Done(ms) => {
                self.finished = true;
                self.build_ms = ms;
                log::info!("mine built: {} blocks in {:.0} ms", self.blocks.len(), ms);
            }
        }
    }

    /// True when the player is within `drawRangeM` of the mine's ground footprint.
    fn near(&self, player: Vec3) -> bool {
        let (lo, hi) = self.site.world_xz_bounds(&self.cfg);
        rect_distance(Vec2::new(player.x, player.z), lo, hi) <= self.game.draw_range_m
    }
}

/// Distance from a point to a box in metres (0 inside). `lo` and `hi` are the box corners.
pub fn dist_to_box(p: Vec3, (lo, hi): (Vec3, Vec3)) -> f32 {
    (p - p.clamp(lo, hi)).length()
}

/// Distance in the ground plane from a point to a rectangle (0 inside).
fn rect_distance(p: Vec2, lo: Vec2, hi: Vec2) -> f32 {
    (p - p.clamp(lo, hi)).length()
}
