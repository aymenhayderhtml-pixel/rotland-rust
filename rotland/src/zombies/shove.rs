//! Per-frame step of the hit shove spring (R85). Far zombies skip it (their cost stays low).

use game::springs::{step_shove, SpringConfig};

use super::types::Zombie;
use super::Zombies;

impl Zombies {
    /// Steps every near zombie's shove spring; far (kinematic LOD) zombies are skipped.
    pub(super) fn tick_shove(list: &mut [Zombie], cfg: &SpringConfig, dt: f32) {
        for z in list.iter_mut().filter(|z| !z.is_far) {
            step_shove(&mut z.shove, dt, cfg);
        }
    }
}
