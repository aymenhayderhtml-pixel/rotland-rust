//! R79 glue: feeds the influence maps from the zombie frame (the player's trail, this frame's sounds, camp
//! wall breaches). The maps and their numbers live in `game::influence`; the brains read the hunt goal
//! that `update_full` sets on each zombie.

use game::zombie::Noise;
use glam::{Vec2, Vec3};

use super::Zombies;

impl Zombies {
    /// Start of the zombie frame: the trail of the (not hidden) player, this frame's sounds, decay timer.
    pub(super) fn influence_frame(&mut self, dt: f32, player: Option<Vec3>, noises: &[Noise]) {
        if let Some(p) = player {
            self.influence.on_player(p);
        }
        for n in noises {
            self.influence.on_noise(n.position, n.radius);
        }
        self.influence.update(dt, player);
    }

    /// Living zombies in the camp wall band press on the sector they stand at.
    pub(super) fn influence_breaches(&mut self, dt: f32) {
        let Some(c) = self.camp_center else {
            return;
        };
        let wall = self.camp_wall_radius;
        let band = self.influence.config().camp_sectors.wall_band_metres;
        for z in &self.list {
            if z.health.is_dead() {
                continue;
            }
            let offset = Vec2::new(z.position.x - c.x, z.position.z - c.z);
            if (offset.length() - wall).abs() <= band {
                self.influence.on_breach(offset, dt);
            }
        }
    }
}
