//! The bunker's furniture in the game: the data prop list becomes world-space props (models from
//! the pack, colliders from their models) and their colliders follow the blocks' near/far rule.
//! Built once, drawn through the normal prop batching path.

use glam::Vec3;
use physics::{ColliderHandle, PhysicsWorld};
use world::bunker::{BunkerConfig, BunkerSite};

use super::inside::BunkerFrameInfo;
use super::solid::{solid_action, SolidAction};
use super::{dist_to_box, BunkerWorld};
use crate::props::{Placed, PropLibrary};

/// One dressed prop in the world: the drawn instance, its layout part, where it stands and turns,
/// its world box and its collider while it is solid.
struct Furniture {
    placed: Placed,
    part: usize,
    at: Vec3,
    yaw: f32,
    bounds: (Vec3, Vec3),
    shapes: Vec<Vec<[f32; 3]>>,
    handle: Option<ColliderHandle>,
}

/// The whole bunker's furniture, built once from the data prop list.
#[derive(Default)]
pub struct BunkerProps {
    props: Vec<Furniture>,
    ready: bool,
}

impl BunkerProps {
    /// Turns the data list into world props once: the model of each from the pack, its colliders
    /// from the pack model (or one box from its bounds when `solid` and the model has none).
    pub fn build(
        &mut self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        library: &mut PropLibrary,
        cfg: &BunkerConfig,
        site: &BunkerSite,
        layout: &world::bunker::BunkerLayout,
    ) {
        if self.ready {
            return;
        }
        self.ready = true;
        for prop in &cfg.props {
            let Some(part) = layout.space_index(&prop.space) else {
                continue;
            };
            let at = site.to_world(Vec3::from_array(prop.at));
            self.add(device, pack, library, &prop.model, part, at, prop.yaw_deg.to_radians(), prop.solid);
        }
        // Loot containers get their drawn model here too (the crate system finds them by distance).
        for loot in &cfg.loot {
            let Some(part) = layout.space_index(&loot.space) else {
                continue;
            };
            let model = loot.model.clone().unwrap_or_else(|| crate::crates::CRATE_MODEL.to_string());
            let at = site.to_world(Vec3::from_array(loot.at));
            self.add(device, pack, library, &model, part, at, 0.0, true);
        }
        log::info!("bunker: {} furniture props", self.props.len());
    }

    /// Places one prop (skipped when its model is not in the pack) with its colliders.
    #[allow(clippy::too_many_arguments)]
    fn add(
        &mut self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        library: &mut PropLibrary,
        model_name: &str,
        part: usize,
        at: Vec3,
        yaw: f32,
        solid: bool,
    ) {
        let Some(model) = pack.find(model_name) else {
            log::warn!("bunker: prop model {model_name} is not in the pack");
            return;
        };
        let Some(slot) = library.get(device, pack, model_name, true) else {
            return;
        };
        let placed = library.place(slot, at, yaw, 1.0);
        let bounds =
            crate::view_cull::world_bounds(Vec3::from(model.bounds_min), Vec3::from(model.bounds_max), &placed.matrix);
        let mut shapes: Vec<Vec<[f32; 3]>> = model.colliders.iter().map(|c| c.points.clone()).collect();
        if shapes.is_empty() && solid {
            shapes.push(box_points(model.bounds_min, model.bounds_max));
        }
        self.props.push(Furniture { placed, part, at, yaw, bounds, shapes, handle: None });
    }

    /// The props drawn this frame: every one inside the bunker, outside only those of the parts
    /// seen from outside (the hatch).
    pub fn visible<'a>(&'a self, inside: bool, outside: &'a [usize]) -> impl Iterator<Item = &'a Placed> + 'a {
        self.props
            .iter()
            .filter(move |f| inside || outside.contains(&f.part))
            .map(|f| &f.placed)
    }

    /// Adds and removes the colliders around `player` with the blocks' near/far rule. Returns true
    /// when anything changed (the caller refreshes the broad phase once).
    pub fn sync_solid(&mut self, physics: &mut PhysicsWorld, player: Vec3, on_m: f32, off_m: f32) -> bool {
        let mut changed = false;
        for f in &mut self.props {
            if f.shapes.is_empty() {
                continue;
            }
            let dist = dist_to_box(player, f.bounds);
            match solid_action(f.handle.is_some(), dist, on_m, off_m) {
                SolidAction::Add => {
                    f.handle = Some(physics.add_static_deferred(&f.shapes, f.at, f.yaw, 1.0));
                    changed = true;
                }
                SolidAction::Remove => {
                    if let Some(handle) = f.handle.take() {
                        physics.remove_deferred(handle);
                    }
                    changed = true;
                }
                SolidAction::Keep => {}
            }
        }
        changed
    }
}

impl BunkerWorld {
    /// Builds the furniture once (the first frame the pack and the library are ready).
    pub fn ensure_dressed(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary) {
        let layout = self.layout().clone();
        self.props.build(device, pack, library, &self.cfg, &self.site, &layout);
    }

    /// The furniture drawn this frame (all of it inside the bunker, the outside parts outside).
    pub fn visible_props<'a>(&'a self, info: &BunkerFrameInfo) -> impl Iterator<Item = &'a Placed> + 'a {
        self.props.visible(info.inside, &self.inside().outside)
    }
}

/// The eight corners of a model-space box (for the simple collider of furniture without one).
fn box_points(min: [f32; 3], max: [f32; 3]) -> Vec<[f32; 3]> {
    let mut pts = Vec::with_capacity(8);
    for &x in &[min[0], max[0]] {
        for &y in &[min[1], max[1]] {
            for &z in &[min[2], max[2]] {
                pts.push([x, y, z]);
            }
        }
    }
    pts
}
