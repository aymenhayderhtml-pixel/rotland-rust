//! F1 zombie views (R78): the body circle of each zombie near the player, the flow-field arrows around it,
//! and the LOD band (near = thought every frame, far = thought on a timer). Read-only; only filled while a
//! view is switched on in the F1 panel. Range and grid: `ARROW_RANGE`, `ARROW_STEP` below.

use glam::Vec3;

use super::{Zombies, FAR_DISTANCE};

/// Zombies and arrows are drawn only this close to the player (metres).
pub const VIEW_RANGE: f32 = 40.0; // new: DECISIONS 2026-12-06 (F1 debug view range)
/// Arrow grid: spacing in metres and how many cells each way from the player.
pub const ARROW_STEP: f32 = 4.0; // new: DECISIONS 2026-12-06 (F1 debug view grid)
pub const ARROW_CELLS: i32 = 5; // new: DECISIONS 2026-12-06 (F1 debug view grid)

/// Which views are on (from the F1 panel).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewFlags {
    pub colliders: bool,
    pub flow: bool,
    pub lod: bool,
}

impl ViewFlags {
    pub fn any(&self) -> bool {
        self.colliders || self.flow || self.lod
    }
}

/// One zombie to draw: where, whether it is in the far (throttled) band, and its body radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZombieDot {
    pub pos: Vec3,
    pub far: bool,
    pub radius: f32,
}

/// The filled view data for one frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ZombieViews {
    pub dots: Vec<ZombieDot>,
    /// (start, direction) on the ground plane; drawn short.
    pub arrows: Vec<(Vec3, Vec3)>,
}

impl ZombieViews {
    pub fn clear(&mut self) {
        self.dots.clear();
        self.arrows.clear();
    }
}

impl Zombies {
    /// Fills `out` for this frame. Clears it first; nothing is computed when every view is off.
    pub fn fill_debug_views(&self, player: Vec3, flags: ViewFlags, body_radius: f32, out: &mut ZombieViews) {
        out.clear();
        if !flags.any() {
            return;
        }
        if flags.colliders || flags.lod {
            for z in &self.list {
                let offset = Vec3::new(z.position.x - player.x, 0.0, z.position.z - player.z);
                if z.health.is_dead() || offset.length() > VIEW_RANGE {
                    continue;
                }
                out.dots.push(ZombieDot {
                    pos: z.position,
                    far: offset.length() > FAR_DISTANCE,
                    radius: body_radius,
                });
            }
        }
        if flags.flow {
            let step = ARROW_STEP;
            for ix in -ARROW_CELLS..=ARROW_CELLS {
                for iz in -ARROW_CELLS..=ARROW_CELLS {
                    let p = Vec3::new(player.x + ix as f32 * step, player.y, player.z + iz as f32 * step);
                    if let Some(d) = self.flow.direction(p) {
                        out.arrows.push((p, d * step * 0.4));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn views_off_means_nothing_is_filled() {
        let flags = ViewFlags::default();
        assert!(!flags.any());
    }

    #[test]
    fn any_view_on_is_detected() {
        assert!(ViewFlags { colliders: false, flow: true, lod: false }.any());
        assert!(ViewFlags { colliders: false, flow: false, lod: true }.any());
    }
}
