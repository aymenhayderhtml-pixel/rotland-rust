//! The mineral mine in the game (MINE-2B). The cave rock is built once per world in a background
//! thread (`build`), uploaded and drawn near the player (`draw`), and made solid near the player
//! (`solid`). `spot` places the player at the entrance or on the level 1 hall floor. `inside` decides
//! inside mode (the camera is in the mine, outside is not drawn), `visible` picks the blocks drawn and
//! `lamps` the mine lights. In-game numbers live in data/mine.json under `game`.

mod build;
mod draw;
mod inside;
mod lamps;
pub mod ore; // MINE-5: ore rocks the pickaxe mines
mod props; // MINE-4C: the dressed furniture
mod solid;
mod spot;
#[cfg(test)]
mod tests;
mod visible;
pub mod zombies; // MINE-7: mine zombie runtime (spawn/despawn, respawn, mine_zombies save)

use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;

use engine::render::{GpuMesh, SpotLight};
use glam::{Vec2, Vec3};
use physics::{ColliderHandle, PhysicsWorld};
use serde::Deserialize;
use world::mine::{hops_from, CarvedShape, MineConfig, MineSite};
use world::WorldGenerator;

pub use inside::{MineFrameInfo, MineStats};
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
    /// The drift spot (MINE-4C): stand in the drift that ends at `driftNode`, this far back from the
    /// node centre along the tunnel and this far to its side (off the rails), looking at the node.
    pub drift_node: String,
    pub drift_back_m: f32,
    pub drift_side_m: f32,
    pub floor_ray_m: f32,
    /// Parts seen from outside (node ids or "from-to"); the camera elsewhere in the mine is inside.
    pub outside_parts: Vec<String>,
    pub visible_hops: usize,
    pub inside_sdf_m: f32,
    pub actor_keep_m: f32,
    /// Inside mode: how many nearest mine lamps light the moving things (the cave has baked light).
    pub dynamic_lamps: usize,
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
    /// Parts of the layout this block touches (for inside mode and outside visibility).
    pub parts: Vec<usize>,
    pub render: Option<world::mine::MineBlockMesh>,
    pub gpu: Option<GpuMesh>,
    pub collider_pos: Vec<[f32; 3]>,
    pub collider_tris: Vec<[u32; 3]>,
    pub handle: Option<ColliderHandle>,
}

/// The mine of this world: the build thread's channel, the finished blocks and the game numbers.
pub struct MineWorld {
    game: MineGame,
    /// The mine's entry of the inside-world list (V10 W3): outside parts, lamps and ranges.
    inside: crate::inside_world::InsideWorld,
    cfg: MineConfig,
    site: MineSite,
    rx: Receiver<BuildMsg>,
    finished: bool,
    deterministic: bool,
    blocks: Vec<MineBlock>,
    /// Milliseconds the background build took (0 until it is done).
    pub build_ms: f32,
    seed: i32,
    /// The whole mine's carved shape (for "is this actor inside the mine").
    shape: Arc<CarvedShape>,
    /// Every mine lamp in world metres (nearest ones are used in inside mode).
    lamps: Vec<SpotLight>,
    /// The dark underground numbers (data/subway_dark.json), None when the file cannot be read.
    dark: Option<Arc<crate::light_underground::SubwayDarkConfig>>,
    /// What the last frame drew (for the stats).
    pub frame: MineStats,
    /// The dressed furniture (MINE-4C), built once from the pack.
    props: props::MineProps,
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
        let seed = world_gen.seed();
        let inside = match crate::inside_world::mine_inside(&cfg, site, seed) {
            Ok(inside) => inside,
            Err(e) => {
                log::warn!("mine: {e}; the mine is not built");
                return None;
            }
        };
        log::info!("inside world '{}': portal at {:?}", inside.def.id, inside.portal);
        crate::inside_world::warn_on_mismatch(&inside.def, &cfg, &game);
        let rx = build::spawn(world_gen.clone(), cfg.clone(), site, seed);
        let shape = Arc::new(CarvedShape::new(&cfg, seed));
        let lamps = lamps::world_lamps(&cfg, &site, &inside.def.lamps);
        let dark = crate::light_underground::SubwayDarkConfig::from_repo().ok().map(Arc::new);
        Some(Self {
            game, inside, cfg, site, rx, finished: false, deterministic, blocks: Vec::new(), build_ms: 0.0,
            seed, shape, lamps, dark, frame: MineStats::default(), props: props::MineProps::default(),
        })
    }

    /// The finished and in-progress blocks (for tests and checks).
    pub fn blocks(&self) -> &[MineBlock] {
        &self.blocks
    }

    /// The game numbers in use.
    pub fn game(&self) -> &MineGame {
        &self.game
    }

    /// The mine's inside world (entry #1 of data/inside_worlds.json, V10 W3).
    pub fn inside(&self) -> &crate::inside_world::InsideWorld {
        &self.inside
    }

    pub(super) fn blocks_mut(&mut self) -> &mut [MineBlock] {
        &mut self.blocks
    }

    /// Where a spot stands in the world (None when the mine's data has no such node).
    pub fn spot_pose(&self, spot: MineSpot) -> Option<SpotPose> {
        spot::pose(spot, &self.cfg, &self.game, &self.site)
    }

    /// Mine-local to world metres (MINE-7 mine zombie placement on the cave floor).
    pub fn local_to_world(&self, local: Vec3) -> Vec3 {
        self.site.to_world(local)
    }

    /// Mine zombie activation: whether `at` (the player) is in inside mode and the graph hops from
    /// their part to every part (`usize::MAX` for unreachable). MINE-7.
    pub fn zombie_graph(&self, at: Vec3) -> (bool, Vec<usize>) {
        let view = self.view_state(at);
        let hops = view.part.map(|p| hops_from(&self.cfg, p)).unwrap_or_default();
        (view.inside, hops)
    }

    /// Takes in what the build thread has finished. Once per frame, before drawing.
    /// Scene runs wait for the whole mine when the player is near it; then the blocks are uploaded
    /// (nearest first, `uploadsPerFrame`) and the solid blocks near the player are updated.
    pub fn pump(&mut self, device: &wgpu::Device, physics: &mut PhysicsWorld, player: Vec3) {
        self.receive_ready();
        if self.deterministic && !self.finished && self.near(player) {
            self.wait_built();
        }
        draw::upload_near(
            device,
            &mut self.blocks,
            player,
            self.inside.def.draw.range_m,
            self.inside.def.draw.uploads_per_frame,
        );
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
        rect_distance(Vec2::new(player.x, player.z), lo, hi) <= self.inside.def.draw.range_m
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
