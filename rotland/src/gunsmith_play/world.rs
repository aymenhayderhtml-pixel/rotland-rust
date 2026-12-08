//! World visuals, colliders, and facing queries for the camp gunsmith bench and town shopkeepers.

use engine::anim::Rig;
use engine::render::{GpuMesh, SkinInstance, SkinnedBatch};
use glam::{Mat4, Vec3};
use physics::{ColliderHandle, PhysicsWorld};
use world::towns::horse_dealer::HorseDealerPlace;
use world::towns::{TownShopkeeper, TownsData};
use world::{CampLayoutConfigData, WorldGenerator};

use super::scenery::{Scenery, dealer_figure_shapes, dealer_prop_place, dealer_props};
use crate::props::{Placed, PropLibrary};

const SHOPKEEPER_VIEW_DIST: f32 = 60.0; // data: camp_life.json farRange
const SHOPKEEPER_PHASE_STEP: f32 = 0.37; // new: DECISIONS 2026-11-25

struct KeeperLook {
    mesh: GpuMesh,
    rig: Rig,
    clips: Vec<pack::Clip>,
}

/// World visuals and colliders for the camp `gunsmith_bench` and the 4 town `shopkeeper_<key>` NPCs.
#[derive(Default)]
pub struct GunsmithWorld {
    bench_pos: Option<(Vec3, f32)>,
    bench_placed: Option<Placed>,
    bench_collider: Option<ColliderHandle>,
    shopkeepers: Vec<TownShopkeeper>,
    /// The horse dealers' stands (R52-10): a figure like the shopkeepers, with a collider.
    dealers: Vec<HorseDealerPlace>,
    /// Props around the dealers and the test scenes (R52-10).
    scenery: Scenery,
    keeper_look: Option<KeeperLook>,
    keeper_time: f32,
}

impl GunsmithWorld {
    pub fn new(
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        world_gen: &WorldGenerator,
        physics: &mut PhysicsWorld,
    ) -> Self {
        let mut bench_pos = None;
        let mut bench_collider = None;
        if let Some(site) = world_gen.settlements().first() {
            let layout_path = paths::repo_path("data/camp_layout.json");
            let cfg = CampLayoutConfigData::load_from_file(&layout_path).unwrap_or_default();
            let pos = site.center + site.local(cfg.gunsmith_offset[0], 0.0, cfg.gunsmith_offset[1]);
            let yaw = site.yaw + cfg.gunsmith_yaw;
            bench_pos = Some((pos, yaw));
            if let Some(model) = pack.find("gunsmith_bench") {
                let shapes: Vec<Vec<[f32; 3]>> =
                    model.colliders.iter().map(|c| c.points.clone()).collect();
                if !shapes.is_empty() {
                    bench_collider = Some(physics.add_static(&shapes, pos, yaw, 1.0));
                    physics.update_broad_phase();
                }
            }
        }

        let towns_data = TownsData::load_embedded();
        let shopkeepers = world_gen
            .towns()
            .iter()
            .filter_map(|town| {
                let lot = town.gun_shop_lot()?;
                let ground_y = world_gen.height(lot.pos.x, lot.pos.y);
                town.shopkeeper_spawn(&towns_data, ground_y)
            })
            .collect();

        let figure = pack.find("npc_mechanic").or_else(|| pack.find("npc_trader"));
        let keeper_look = figure.and_then(|m| {
            let skel = m.skeleton.as_ref()?;
            Some(KeeperLook {
                mesh: GpuMesh::new(device, &m.name, &m.vertices),
                rig: Rig::new(skel),
                clips: m.clips.clone(),
            })
        });
        // The dealer figure is solid: its model's colliders, or a person-sized box when the model has none
        let figure_shapes = dealer_figure_shapes(figure);
        let dealers = crate::horse_care_play::dealer_places(world_gen);
        let mut scenery = Scenery::default();
        for dealer in &dealers {
            physics.add_static(&figure_shapes, dealer.position, dealer.yaw, 1.0);
            for prop in dealer_props() {
                let (pos, yaw) = dealer_prop_place(dealer, prop);
                scenery.queue(&prop.model, pos, yaw);
            }
        }
        physics.update_broad_phase();

        Self {
            bench_pos,
            bench_placed: None,
            bench_collider,
            shopkeepers,
            dealers,
            scenery,
            keeper_look,
            keeper_time: 0.0,
        }
    }

    /// Lazily resolves the camp `gunsmith_bench` prop slot.
    pub fn ensure_bench_placed(
        &mut self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        library: &mut PropLibrary,
    ) {
        if self.bench_placed.is_none()
            && let Some((pos, yaw)) = self.bench_pos
            && let Some(slot) = library.get(device, pack, "gunsmith_bench", true)
        {
            self.bench_placed = Some(library.place(slot, pos, yaw, 1.0));
        }
        let _ = &self.bench_collider;
    }

    /// Returns the camp `gunsmith_bench` prop instance for rendering.
    pub fn bench_placed(&self) -> Option<&Placed> {
        self.bench_placed.as_ref()
    }

    pub fn update(&mut self, dt: f32) {
        self.keeper_time += dt;
    }

    /// Queues a prop of the pack model `model` at `pos` (test scenes and the dealer, R52-10).
    pub fn queue_scenery(&mut self, model: &str, pos: Vec3, yaw: f32) {
        self.scenery.queue(model, pos, yaw);
    }

    /// Gives the queued props their colliders and drawn instances (called once a frame by the renderer).
    pub fn flush_scenery(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, physics: &mut PhysicsWorld) {
        self.scenery.flush(device, pack, library, physics);
    }

    /// The drawn props of the dealers and the test scenes.
    pub fn scenery_placed(&self) -> &[Placed] {
        self.scenery.placed()
    }

    /// The horse dealers' stands in the world (R52-10).
    pub fn dealers(&self) -> &[HorseDealerPlace] {
        &self.dealers
    }

    /// Poses town gun shopkeepers and horse dealers within `SHOPKEEPER_VIEW_DIST` of `player`.
    pub fn pose_shopkeepers(&self, player: Vec3, bones: &mut Vec<Mat4>) -> Vec<SkinnedBatch<'_>> {
        let Some(look) = &self.keeper_look else {
            return Vec::new();
        };
        let Some(clip) = look.clips.iter().find(|c| c.name == "idle") else {
            return Vec::new();
        };
        let max_sq = SHOPKEEPER_VIEW_DIST * SHOPKEEPER_VIEW_DIST;
        let mut instances = Vec::new();
        let figures = self
            .shopkeepers
            .iter()
            .map(|k| (k.position, k.yaw))
            .chain(self.dealers.iter().map(|d| (d.position, d.yaw)));
        for (i, (pos, yaw)) in figures.enumerate() {
            let dx = player.x - pos.x;
            let dz = player.z - pos.z;
            if dx * dx + dz * dz > max_sq {
                continue;
            }
            let phase = (i as f32 * SHOPKEEPER_PHASE_STEP) % 1.0;
            let base = bones.len();
            bones.resize(base + look.rig.joint_count(), Mat4::IDENTITY);
            look.rig.sample(clip, self.keeper_time + phase, &mut bones[base..]);
            let model = Mat4::from_translation(pos) * Mat4::from_rotation_y(yaw);
            instances.push(SkinInstance::new(model, base as u32));
        }
        if instances.is_empty() {
            Vec::new()
        } else {
            vec![SkinnedBatch {
                lod: 0,
                mesh: &look.mesh,
                instances,
            }]
        }
    }

    /// Returns the nearest town shopkeeper in front of the player within `range` metres.
    pub fn facing_shopkeeper(
        &self,
        player: Vec3,
        facing: Vec3,
        range: f32,
    ) -> Option<(&TownShopkeeper, f32)> {
        let flat_fwd = Vec3::new(facing.x, 0.0, facing.z).normalize_or_zero();
        if flat_fwd == Vec3::ZERO {
            return None;
        }
        let mut best: Option<(&TownShopkeeper, f32)> = None;
        for keeper in &self.shopkeepers {
            let to = keeper.position - player;
            let dist = to.length();
            if dist > range {
                continue;
            }
            let flat_to = Vec3::new(to.x, 0.0, to.z).normalize_or_zero();
            if (flat_to == Vec3::ZERO || flat_to.dot(flat_fwd) >= 0.45)
                && best.is_none_or(|(_, d)| dist < d)
            {
                best = Some((keeper, dist));
            }
        }
        best
    }
}
