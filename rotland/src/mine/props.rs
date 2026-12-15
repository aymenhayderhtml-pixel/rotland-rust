//! The mine's furniture in the game (MINE-4C): the pure dress list of `world::mine` becomes
//! world-space props (models from the pack, colliders from their models) and their colliders follow
//! the cave blocks' near/far range rule. Built once, drawn through the normal prop batching path.
//! V3 W6: the Hollow's door (a solid stone until it is opened) and heart are added here too.

use glam::{Mat4, Vec3};
use physics::{ColliderHandle, PhysicsWorld};
use world::mine::{dress, MineConfig, MineProp, MineSite, LADDER};

use super::solid::{solid_action, SolidAction};
use super::spot::yaw_facing_xz;
use super::{MineFrameInfo, MineWorld};
use crate::hollow::config::HollowConfig;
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
    /// Index of the Hollow's door in `props` (solid until `door_open`).
    door: Option<usize>,
    door_open: bool,
    /// The Hollow's door and heart in world metres.
    hollow_at: Option<(Vec3, Vec3)>,
}

impl MineProps {
    /// Turns the dress list (and the Hollow's props) into world props once: the model of each from
    /// the pack, its colliders from the pack model (or one box from its bounds for the models listed
    /// in `dress.solidBox` and for the Hollow's door).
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
        let mut list = dress(cfg, seed);
        let hollow = HollowConfig::from_repo()
            .ok()
            .and_then(|h| crate::hollow::place::layout(cfg, &h.models).map(|l| (l, h.models.door().to_string())));
        let door_local = hollow.as_ref().map(|(l, _)| l.door);
        if let Some((layout, _)) = &hollow {
            list.extend(layout.props.iter().cloned());
            self.hollow_at = Some((site.to_world(layout.door), site.to_world(layout.heart)));
        }
        for prop in list {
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
            let is_door = door_local.is_some_and(|door| door == prop.local)
                && hollow.as_ref().is_some_and(|(_, stone)| stone == &prop.model);
            if shapes.is_empty() && (is_door || cfg.dress.solid_box.iter().any(|m| m == &prop.model)) {
                shapes.push(box_points(model.bounds_min, model.bounds_max));
            }
            if is_door {
                self.door = Some(self.props.len());
            }
            self.props.push(Furniture { placed, part: prop.part, at, yaw, bounds, shapes, handle: None });
        }
        log::info!("mine: {} furniture props", self.props.len());
    }

    /// The props drawn this frame: every one inside the mine, outside only those of the parts seen
    /// from outside (the portal, the supports of the adit...). An opened Hollow door is not drawn.
    pub fn visible<'a>(&'a self, inside: bool, outside: &'a [usize]) -> impl Iterator<Item = &'a Placed> + 'a {
        self.props
            .iter()
            .enumerate()
            .filter(move |(i, f)| !(self.door_open && self.door == Some(*i)) && (inside || outside.contains(&f.part)))
            .map(|(_, f)| &f.placed)
    }

    /// Adds and removes the colliders around `player` with the cave blocks' near/far rule. Returns
    /// true when anything changed (the caller refreshes the broad phase once). An opened door has none.
    pub fn sync_solid(&mut self, physics: &mut PhysicsWorld, player: Vec3, on_m: f32, off_m: f32) -> bool {
        let mut changed = false;
        for (i, f) in self.props.iter_mut().enumerate() {
            if f.shapes.is_empty() {
                continue;
            }
            let opened = self.door_open && self.door == Some(i);
            let dist = super::dist_to_box(player, f.bounds);
            let action = if opened { SolidAction::Remove } else { solid_action(f.handle.is_some(), dist, on_m, off_m) };
            match action {
                SolidAction::Add => {
                    f.handle = Some(physics.add_static_deferred(&f.shapes, f.at, f.yaw, 1.0));
                    changed = true;
                }
                SolidAction::Remove => {
                    if let Some(handle) = f.handle.take() {
                        physics.remove_deferred(handle);
                        changed = true;
                    }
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

    /// V3 W6: the Hollow's door and heart in world metres (None until the mine is built).
    pub fn hollow_points(&self) -> Option<(Vec3, Vec3)> {
        self.props.hollow_at
    }

    /// V3 W6: the Hollow's door is open: its stone is hidden and its collider goes (once).
    pub fn open_hollow_door(&mut self) {
        self.props.door_open = true;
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
