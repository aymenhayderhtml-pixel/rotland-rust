//! Inside mode for the sewers: the camera is in a space that is not seen from outside, so the game
//! draws the sewers only. This file holds the per-frame answer (`frame_info`) and the stats.
//!
//! The frame answer is the same `MineFrameInfo` every inside world feeds to the render and lighting
//! steps (inside mode, visible block indices, nearest lamps, dark numbers, actor keep distance).

use glam::Vec3;
use world::inside_world::InsideView;

use super::lamps;
use super::SewersWorld;
use crate::mine::MineFrameInfo;

/// Where the camera is in the sewers.
pub type SewersView = InsideView;

/// The sewers' per-frame answer, in the shape the inside-mode consumers already use.
pub type SewersFrameInfo = MineFrameInfo;

/// What the last frame drew, for the stats (the mine's stats shape: inside, part, blocks, triangles).
pub use crate::mine::MineStats as SewersStats;

impl SewersWorld {
    /// Where the camera is in the sewers.
    pub fn view_state(&self, camera: Vec3) -> SewersView {
        self.inside().view(self.layout(), self.site().to_local(camera))
    }

    /// Sewer zombie activation: whether `at` (the player) is in inside mode and the graph hops from
    /// their part to every part (`usize::MAX` for unreachable).
    pub fn zombie_graph(&self, at: Vec3) -> (bool, Vec<usize>) {
        let view = self.view_state(at);
        let hops = view.part.map(|p| self.layout().hops_from(p)).unwrap_or_default();
        (view.inside, hops)
    }

    /// The frame's sewers answer: inside mode, visible blocks, lamps and dark numbers. Flickering
    /// lamps blink with `time`.
    pub fn frame_info(&self, camera: Vec3, time: f32) -> SewersFrameInfo {
        let view = self.view_state(camera);
        let visible: Vec<usize> = match (view.inside, view.part) {
            (true, Some(part)) => {
                let hops = self.layout().hops_from(part);
                let max = self.inside().def.draw.visible_hops;
                (0..self.blocks().len())
                    .filter(|&i| world::inside_world::within_hops(&self.blocks()[i].parts, &hops, max))
                    .collect()
            }
            _ => (0..self.blocks().len())
                .filter(|&i| world::inside_world::touches_any(&self.blocks()[i].parts, &self.inside().outside))
                .collect(),
        };
        let inside = view.inside;
        MineFrameInfo {
            inside,
            part_name: view.part.map(|p| self.layout().spaces()[p].id.clone()).unwrap_or_default(),
            visible,
            lamps: if inside {
                lamps::nearest(&self.lamps, camera, self.inside().def.lamps.dynamic, time)
            } else {
                Vec::new()
            },
            dark: if inside { self.dark.clone() } else { None },
            probe: None,
            camera,
            actor_keep_m: self.inside().def.actor_keep_m,
        }
    }

    /// Records what this frame draws (blocks and triangles) for the stats. Call after `pump`.
    pub fn note_frame(&mut self, info: &SewersFrameInfo, player: Vec3) {
        let drawn = self.drawn(info, player);
        let triangles = drawn
            .iter()
            .map(|b| b.gpu.as_ref().map_or(0, |g| u64::from(g.index_count) / 3))
            .sum();
        let blocks = drawn.len();
        self.frame = SewersStats { inside: info.inside, part: info.part_name.clone(), blocks, triangles };
    }

    /// The last frame's sewers stats.
    pub fn frame(&self) -> &SewersStats {
        &self.frame
    }
}
