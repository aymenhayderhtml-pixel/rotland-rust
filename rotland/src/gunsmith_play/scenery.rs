//! Props that stand in the world beside the horse dealer, and the test scenes' fence and tree
//! (R52-10). Each prop is queued by its position; once the pack and the renderer are ready it gets
//! its physics collider (from the pack model) and its drawn instance.

use std::sync::OnceLock;

use glam::Vec3;
use physics::{ColliderHandle, PhysicsWorld};
use serde::Deserialize;

use world::towns::horse_dealer::HorseDealerPlace;

use crate::props::{Placed, PropLibrary};

/// One existing prop around the dealer: `right` and `forward` in metres from the dealer's spot,
/// `yaw` added to the dealer's yaw. Read from `data/horse_care.json` (`dealerProps`).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DealerProp {
    pub model: String,
    pub right: f32,
    pub forward: f32,
    pub yaw: f32,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct DealerPropsFile {
    dealer_props: Vec<DealerProp>,
}

/// The dealer's props, read once from `data/horse_care.json`. A broken file gives none (logged).
pub fn dealer_props() -> &'static [DealerProp] {
    static PROPS: OnceLock<Vec<DealerProp>> = OnceLock::new();
    PROPS.get_or_init(|| {
        let text = std::fs::read_to_string(paths::repo_path("data/horse_care.json")).unwrap_or_default();
        match serde_json::from_str::<DealerPropsFile>(&text) {
            Ok(file) => file.dealer_props,
            Err(e) => {
                log::warn!("data/horse_care.json: dealer props not read: {e}");
                Vec::new()
            }
        }
    })
}

/// Half width and height of the dealer figure's box when its model has no colliders (m). The npc
/// models in models.pack have none, so without this the dealer would not be solid.
// new: DECISIONS 2026-12-03 (dealer figure: person-sized box, the npc models have no colliders)
const FIGURE_HALF_WIDTH_M: f32 = 0.35;
// new: DECISIONS 2026-12-03 (dealer figure: person-sized box height)
const FIGURE_HEIGHT_M: f32 = 1.8;

/// The collider points of a dealer figure: its model's colliders, or one person-sized box at the
/// model's origin when the model has none.
pub fn dealer_figure_shapes(figure: Option<&pack::Model>) -> Vec<Vec<[f32; 3]>> {
    let shapes: Vec<Vec<[f32; 3]>> = figure
        .map(|m| m.colliders.iter().map(|c| c.points.clone()).collect())
        .unwrap_or_default();
    if !shapes.is_empty() {
        return shapes;
    }
    let (w, h) = (FIGURE_HALF_WIDTH_M, FIGURE_HEIGHT_M);
    let mut pts = Vec::new();
    for &x in &[-w, w] {
        for &y in &[0.0, h] {
            for &z in &[-w, w] {
                pts.push([x, y, z]);
            }
        }
    }
    vec![pts]
}

/// The world position and yaw of a dealer prop: `right` and `forward` in the dealer's frame, where
/// forward is `(-sin yaw, 0, -cos yaw)` and right is the horse's right (AGENTS rule 7).
pub fn dealer_prop_place(dealer: &HorseDealerPlace, prop: &DealerProp) -> (Vec3, f32) {
    let forward = Vec3::new(-dealer.yaw.sin(), 0.0, -dealer.yaw.cos());
    let right = Vec3::new(-forward.z, 0.0, forward.x);
    (dealer.position + right * prop.right + forward * prop.forward, dealer.yaw + prop.yaw)
}

/// Queued and placed props with their colliders.
#[derive(Default)]
pub struct Scenery {
    queued: Vec<(String, Vec3, f32)>,
    placed: Vec<Placed>,
    colliders: Vec<ColliderHandle>,
}

impl Scenery {
    /// Queues a prop of the pack model `model` at `pos` (ground height) with yaw `yaw`.
    pub fn queue(&mut self, model: &str, pos: Vec3, yaw: f32) {
        self.queued.push((model.to_string(), pos, yaw));
    }

    /// Gives every queued prop its collider and its drawn instance. A model missing from the pack is
    /// skipped with a warning. Does nothing when nothing is queued.
    pub fn flush(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, physics: &mut PhysicsWorld) {
        if self.queued.is_empty() {
            return;
        }
        for (model, pos, yaw) in self.queued.drain(..) {
            let Some(m) = pack.find(&model) else {
                log::warn!("scenery: model '{model}' is not in the pack");
                continue;
            };
            let shapes: Vec<Vec<[f32; 3]>> = m.colliders.iter().map(|c| c.points.clone()).collect();
            if !shapes.is_empty() {
                self.colliders.push(physics.add_static(&shapes, pos, yaw, 1.0));
            }
            if let Some(slot) = library.get(device, pack, &model, true) {
                self.placed.push(library.place(slot, pos, yaw, 1.0));
            }
        }
        physics.update_broad_phase();
    }

    /// The drawn instances of the placed props.
    pub fn placed(&self) -> &[Placed] {
        &self.placed
    }
}
