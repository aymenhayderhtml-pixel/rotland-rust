//! The mine's furniture in the game (MINE-4C): the pure dress list of `world::mine` becomes
//! world-space props (models from the pack, colliders from their models) and their colliders follow
//! the cave blocks' near/far range rule. Built once, drawn through the normal prop batching path.

use glam::{Mat4, Vec3};
use physics::{ColliderHandle, PhysicsWorld};
use world::mine::{dress, MineConfig, MineProp, MineSite, LADDER};

use super::solid::{solid_action, SolidAction};
use super::spot::yaw_facing_xz;
use super::{MineFrameInfo, MineWorld};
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

/// The whole mine's furniture, built once from the dress list.
#[derive(Default)]
pub struct MineProps {
    props: Vec<Furniture>,
    ready: bool,
}

impl MineProps {
    /// Turns the dress list into world props once: the model of each from the pack, its colliders
    /// from the pack model (or one box from its bounds for the models listed in `dress.solidBox`).
    pub fn build(
        &mut self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        library: &mut PropLibrary,
        cfg: &MineConfig,
        site: &MineSite,
        seed: i32,
    ) {
        if self.ready {
            return;
        }
        self.ready = true;
        for prop in dress(cfg, seed) {
            let Some(model) = pack.find(&prop.model) else {
                log::warn!("mine: prop model {} is not in the pack", prop.model);
                continue;
            };
            let Some(slot) = library.get(device, pack, &prop.model, true) else { continue };
            let (at, yaw) = world_place(&prop, site);
            let mut placed = library.place(slot, at, yaw, 1.0);
            if prop.model == LADDER {
                // The ladder leans: its top goes to the wall behind it (it faces the room).
                let height = (model.bounds_max[1] - model.bounds_min[1]).max(0.1);
                let tilt = (cfg.dress.ladder_gap_m / height).atan();
                placed.matrix =
                    Mat4::from_translation(at) * Mat4::from_rotation_y(yaw) * Mat4::from_rotation_x(tilt);
            }
            let bounds = crate::view_cull::world_bounds(
                Vec3::from(model.bounds_min),
                Vec3::from(model.bounds_max),
                &placed.matrix,
            );
            let mut shapes: Vec<Vec<[f32; 3]>> = model.colliders.iter().map(|c| c.points.clone()).collect();
            if shapes.is_empty() && cfg.dress.solid_box.iter().any(|m| m == &prop.model) {
                shapes.push(box_points(model.bounds_min, model.bounds_max));
            }
            self.props.push(Furniture { placed, part: prop.part, at, yaw, bounds, shapes, handle: None });
        }
        log::info!("mine: {} furniture props", self.props.len());
    }

    /// The props drawn this frame: every one inside the mine, outside only those of the parts seen
    /// from outside (the portal, the supports of the adit...).
    pub fn visible<'a>(&'a self, inside: bool, outside: &'a [usize]) -> impl Iterator<Item = &'a Placed> + 'a {
        self.props
            .iter()
            .filter(move |f| inside || outside.contains(&f.part))
            .map(|f| &f.placed)
    }

    /// Adds and removes the colliders around `player` with the cave blocks' near/far rule. Returns
    /// true when anything changed (the caller refreshes the broad phase once).
    pub fn sync_solid(&mut self, physics: &mut PhysicsWorld, player: Vec3, on_m: f32, off_m: f32) -> bool {
        let mut changed = false;
        for f in &mut self.props {
            if f.shapes.is_empty() {
                continue;
            }
            let dist = super::dist_to_box(player, f.bounds);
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

impl MineWorld {
    /// Builds the furniture once (the first frame the pack and the library are ready).
    pub fn ensure_dressed(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary) {
        self.props.build(device, pack, library, &self.cfg, &self.site, self.seed);
    }

    /// The furniture drawn this frame (all of it inside the mine, the outside parts outside).
    pub fn visible_props<'a>(&'a self, info: &MineFrameInfo) -> impl Iterator<Item = &'a Placed> + 'a {
        self.props.visible(info.inside, &self.inside().outside)
    }
}

/// A prop of the dress list in world space: its origin and the yaw that turns its front (mine-local
/// `front`) along. The models are made facing +Y in Blender, which the pack turns into -Z, and yaw 0
/// keeps that (AGENTS.md rule 7: forward = (-sin yaw, -cos yaw)).
pub fn world_place(prop: &MineProp, site: &MineSite) -> (Vec3, f32) {
    let at = site.to_world(prop.local);
    let ahead = site.to_world(prop.local + Vec3::new(prop.front.x, 0.0, prop.front.y));
    let dir = ahead - at;
    (at, yaw_facing_xz(dir.x, dir.z))
}

/// The eight corners of a model-space box (for the simple collider of the solid clutter).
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
