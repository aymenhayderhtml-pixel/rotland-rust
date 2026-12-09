//! The hospital's furniture in the game (V10 W4A): the pure dress list of `world::hospital` becomes
//! world-space props (models from the pack, colliders from their models) and their colliders follow
//! the hospital blocks' near/far range rule. Built once, drawn through the normal prop batching path.

use glam::Vec3;
use physics::{ColliderHandle, PhysicsWorld};
use world::hospital::{self as world_hospital, HospitalConfig, HospitalSite};

use super::solid::{SolidAction, solid_action};
use super::{HospitalFrameInfo, HospitalWorld, dist_to_box};
use crate::props::{Placed, PropLibrary};

/// One dressed prop in the world: the drawn instance, its room, where it stands and turns, its
/// world box and its collider while it is solid.
struct Furniture {
    placed: Placed,
    part: usize,
    at: Vec3,
    yaw: f32,
    bounds: (Vec3, Vec3),
    shapes: Vec<Vec<[f32; 3]>>,
    handle: Option<ColliderHandle>,
}

/// The whole hospital's furniture, built once from the dress list.
#[derive(Default)]
pub struct HospitalProps {
    props: Vec<Furniture>,
    ready: bool,
}

impl HospitalProps {
    /// Turns the dress and container lists into world props once: the model of each from the pack,
    /// its colliders from the pack model.
    pub fn build(
        &mut self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        library: &mut PropLibrary,
        cfg: &HospitalConfig,
        site: &HospitalSite,
        seed: i32,
    ) {
        if self.ready {
            return;
        }
        self.ready = true;
        let mut items: Vec<(String, usize, Vec3, f32)> = world_hospital::dress(cfg, seed)
            .into_iter()
            .map(|p| (p.model, p.part, p.local, p.yaw))
            .collect();
        items.extend(
            world_hospital::containers(cfg, seed)
                .into_iter()
                .map(|c| (c.model, c.part, c.local, c.yaw)),
        );
        for (model, part, local, local_yaw) in items {
            let Some(pack_model) = pack.find(&model) else {
                log::warn!("hospital: prop model {model} is not in the pack");
                continue;
            };
            let Some(slot) = library.get(device, pack, &model, true) else {
                continue;
            };
            let at = site.to_world(local);
            let yaw = world_yaw(site, local, local_yaw);
            let placed = library.place(slot, at, yaw, 1.0);
            let bounds = crate::view_cull::world_bounds(
                Vec3::from(pack_model.bounds_min),
                Vec3::from(pack_model.bounds_max),
                &placed.matrix,
            );
            let shapes: Vec<Vec<[f32; 3]>> = pack_model
                .colliders
                .iter()
                .map(|c| c.points.clone())
                .collect();
            self.props.push(Furniture {
                placed,
                part,
                at,
                yaw,
                bounds,
                shapes,
                handle: None,
            });
        }
        log::info!("hospital: {} furniture props", self.props.len());
    }

    /// The props drawn this frame: every one inside the hospital, outside only those of the parts
    /// seen from outside (the entrance).
    pub fn visible<'a>(
        &'a self,
        inside: bool,
        outside: &'a [usize],
    ) -> impl Iterator<Item = &'a Placed> + 'a {
        self.props
            .iter()
            .filter(move |f| inside || outside.contains(&f.part))
            .map(|f| &f.placed)
    }

    /// Adds and removes the colliders around `player` with the blocks' near/far rule. Returns true
    /// when anything changed (the caller refreshes the broad phase once).
    pub fn sync_solid(
        &mut self,
        physics: &mut PhysicsWorld,
        player: Vec3,
        on_m: f32,
        off_m: f32,
    ) -> bool {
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

/// The world yaw of a hospital-local facing: the local front is turned by the site transform and
/// measured with Rotland's yaw convention (forward = `(-sin yaw, -cos yaw)`).
pub fn world_yaw(site: &HospitalSite, local: Vec3, local_yaw: f32) -> f32 {
    let front = Vec3::new(-local_yaw.sin(), 0.0, -local_yaw.cos());
    let at = site.to_world(local);
    let ahead = site.to_world(local + front);
    let d = ahead - at;
    (-d.x).atan2(-d.z)
}

impl HospitalWorld {
    /// The furniture drawn this frame (all of it inside the hospital, the outside parts outside).
    pub fn visible_props<'a>(
        &'a self,
        info: &HospitalFrameInfo,
    ) -> impl Iterator<Item = &'a Placed> + 'a {
        self.props.visible(info.inside, &self.inside.outside)
    }
}
