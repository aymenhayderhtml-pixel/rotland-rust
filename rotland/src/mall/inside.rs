//! Inside mode for the mall (V10 W6 W4D): the camera past the inner door means the game draws the
//! mall only. This file answers the per-frame question (`frame_info`) and the stats. The open
//! skylight makes the mall brighter than the other inside worlds: it has no underground dark pass.

use engine::render::SpotLight;
use glam::Vec3;
use world::inside_world::{touches_any, within_hops};
use world::mall::{self as world_mall, MallConfig};

use super::MallWorld;

/// The mall reuses the mine's inside frame shape: the game's inside-mode consumers already read it
/// (visible blocks, lamps, dark numbers, which actors to keep).
pub use crate::mine::{MineFrameInfo as MallFrameInfo, MineStats as MallStats};

/// A deterministic 0..1 value for one lamp index (which lamps flicker and their phase).
fn hash01(n: u32) -> f32 {
    let mut x = n.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    x ^= x >> 16;
    x = x.wrapping_mul(2_246_822_519);
    x ^= x >> 13;
    (x & 0xFFFF) as f32 / 65_535.0
}

/// Whether lamp `index` is lit at `time`. `flickerShare` of the lamps blink off now and then.
pub fn lamp_on(cfg: &MallConfig, index: usize, time: f32) -> bool {
    let h = hash01(index as u32);
    if h >= cfg.lamps.flicker_share {
        return true;
    }
    let phase = h * 100.0;
    (time * cfg.lamps.flicker_speed + phase).sin() > -0.5
}

/// The `count` nearest lamps (ties keep their order), nearest first.
pub fn nearest(lamps: &[(usize, SpotLight)], at: Vec3, count: usize) -> Vec<SpotLight> {
    let mut order: Vec<(f32, usize)> = lamps
        .iter()
        .map(|(i, l)| (l.position.distance_squared(at), *i))
        .collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    order
        .into_iter()
        .take(count)
        .filter_map(|(_, i)| lamps.iter().find(|(j, _)| *j == i).map(|(_, l)| *l))
        .collect()
}

impl MallWorld {
    /// The frame's mall answer: inside mode, the visible blocks, the lamps and the dark numbers.
    pub fn frame_info(&self, camera: Vec3, time: f32) -> MallFrameInfo {
        let view = self.view_state(camera);
        let visible: Vec<usize> = match (view.inside, view.part) {
            (true, Some(part)) => {
                let hops = world_mall::hops_from(&self.cfg, part);
                let max = self.inside.def.draw.visible_hops;
                (0..self.blocks.len())
                    .filter(|&i| within_hops(&self.blocks[i].parts, &hops, max))
                    .collect()
            }
            _ => (0..self.blocks.len())
                .filter(|&i| touches_any(&self.blocks[i].parts, &self.inside.outside))
                .collect(),
        };
        let lit: Vec<(usize, SpotLight)> = self
            .lamps
            .iter()
            .copied()
            .enumerate()
            .filter(|(i, _)| lamp_on(&self.cfg, *i, time))
            .collect();
        MallFrameInfo {
            inside: view.inside,
            part_name: view
                .part
                .map(|p| world_mall::part_name(&self.cfg, p))
                .unwrap_or_default(),
            visible,
            lamps: if view.inside {
                nearest(&lit, camera, self.inside.def.lamps.dynamic)
            } else {
                Vec::new()
            },
            // The mall is above ground with an open skylight: no underground dark pass.
            dark: None,
            // The mall classifies by room boxes; no extra probe is needed for actors.
            probe: None,
            camera,
            actor_keep_m: self.inside.def.actor_keep_m,
        }
    }

    /// Records what this frame draws (blocks and triangles) for the stats. Call after `pump`.
    pub fn note_frame(&mut self, info: &MallFrameInfo, player: Vec3) {
        let drawn = self.drawn(info, player);
        let triangles = drawn
            .iter()
            .map(|b| b.gpu.as_ref().map_or(0, |g| u64::from(g.index_count) / 3))
            .sum();
        let blocks = drawn.len();
        self.frame = MallStats {
            inside: info.inside,
            part: info.part_name.clone(),
            blocks,
            triangles,
        };
    }
}
