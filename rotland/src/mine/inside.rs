//! Inside mode (MINE-3): the camera is in a part of the mine that is not seen from outside, so the
//! game draws the mine only. This file holds the per-frame answer (`frame_info`) and the stats.

use std::sync::Arc;

use engine::render::SpotLight;
use glam::Vec3;
use world::mine::{hops_from, part_at, part_name, CarvedShape, MineConfig, MineSite};

use super::lamps::nearest;
use super::visible::{touches_any, within_hops};
use super::MineWorld;
use crate::light_underground::SubwayDarkConfig;

/// Where a point is: the part it is in (None in rock or outside all parts) and whether the game is
/// in inside mode (the part is not one of the parts seen from outside).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MineView {
    pub inside: bool,
    pub part: Option<usize>,
}

/// Inside mode for a mine-local point. Pure: the layout, the seed and the outside part list.
pub fn classify(cfg: &MineConfig, seed: i32, outside: &[usize], local: Vec3) -> MineView {
    let part = part_at(cfg, seed, local);
    MineView { inside: part.is_some_and(|p| !outside.contains(&p)), part }
}

/// Tests world points against the mine's carved shape (for the actors' inside test).
#[derive(Clone)]
pub struct MineProbe {
    shape: Arc<CarvedShape>,
    site: MineSite,
    inside_m: f32,
}

impl MineProbe {
    /// True when the world point is inside the carved mine (distance below `insideSdfM`).
    pub fn contains(&self, world: Vec3) -> bool {
        self.shape.distance(self.site.to_local(world)) < self.inside_m
    }
}

/// What the mine contributes to this frame, owned so the frame does not keep the mine borrowed.
#[derive(Default)]
pub struct MineFrameInfo {
    pub inside: bool,
    pub part_name: String,
    /// Block indices to draw (before the distance and upload checks).
    pub visible: Vec<usize>,
    /// The nearest mine lamps to the camera (inside mode only).
    pub lamps: Vec<SpotLight>,
    /// The dark underground numbers (inside mode only).
    pub dark: Option<Arc<SubwayDarkConfig>>,
    pub probe: Option<MineProbe>,
    pub camera: Vec3,
    pub actor_keep_m: f32,
}

impl MineFrameInfo {
    /// Whether an actor standing at this world point is drawn this frame: always outside inside
    /// mode; in inside mode only inside the mine or close to the camera.
    pub fn keeps_actor(&self, at: Vec3) -> bool {
        match (&self.probe, self.inside) {
            (Some(probe), true) => probe.contains(at) || at.distance(self.camera) <= self.actor_keep_m,
            _ => true,
        }
    }
}

/// What the last frame drew, for the stats.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MineStats {
    pub inside: bool,
    pub part: String,
    pub blocks: usize,
    pub triangles: u64,
}

impl MineWorld {
    /// Where the camera is in the mine (see `classify`).
    pub fn view_state(&self, camera: Vec3) -> MineView {
        classify(&self.cfg, self.seed, &self.outside, self.site.to_local(camera))
    }

    /// The probe for the actors' inside test (cheap to clone, owns its data).
    pub fn probe(&self) -> MineProbe {
        MineProbe { shape: self.shape.clone(), site: self.site, inside_m: self.game.inside_sdf_m }
    }

    /// The frame's mine answer: inside mode, the visible blocks, the lamps and the dark numbers.
    pub fn frame_info(&self, camera: Vec3) -> MineFrameInfo {
        let view = self.view_state(camera);
        let visible: Vec<usize> = match (view.inside, view.part) {
            (true, Some(part)) => {
                let hops = hops_from(&self.cfg, part);
                let max = self.game.visible_hops;
                (0..self.blocks.len())
                    .filter(|&i| within_hops(&self.blocks[i].parts, &hops, max))
                    .collect()
            }
            _ => (0..self.blocks.len())
                .filter(|&i| touches_any(&self.blocks[i].parts, &self.outside))
                .collect(),
        };
        let inside = view.inside;
        MineFrameInfo {
            inside,
            part_name: view.part.map(|p| part_name(&self.cfg, p)).unwrap_or_default(),
            visible,
            lamps: if inside { nearest(&self.lamps, camera, self.game.dynamic_lamps) } else { Vec::new() },
            dark: if inside { self.dark.clone() } else { None },
            probe: inside.then(|| self.probe()),
            camera,
            actor_keep_m: self.game.actor_keep_m,
        }
    }

    /// Records what this frame draws (blocks and triangles) for the stats. Call after `pump`.
    pub fn note_frame(&mut self, info: &MineFrameInfo, player: Vec3) {
        let drawn = self.drawn(info, player);
        let triangles = drawn
            .iter()
            .map(|b| b.gpu.as_ref().map_or(0, |g| u64::from(g.index_count) / 3))
            .sum();
        let blocks = drawn.len();
        self.frame = MineStats { inside: info.inside, part: info.part_name.clone(), blocks, triangles };
    }
}
