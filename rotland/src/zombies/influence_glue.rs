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
            // R88: the scent drop drifts downwind
            let drift = self.wind_cfg.scent_drift(self.wind);
            self.influence.on_player(p + glam::Vec3::new(drift.x, 0.0, drift.y));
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

    /// Feeds real wall health, guards, and player base parts into `CampSectors` defence
    /// (fixing the R79 gap) and returns `[North, East, South, West]` defence scores.
    pub(crate) fn update_camp_defence(
        &mut self,
        inputs: &game::horde_tactics::DefenceInputs<'_>,
    ) -> [f32; 4] {
        let defence_cfg = self.tactics_cfg.defence.clone();
        let sectors = self.influence.sectors_mut();
        game::horde_tactics::compute_sector_defences(sectors, inputs, &defence_cfg);
        game::horde_tactics::side_defences_from_sectors(sectors)
    }

    /// Weakest (or least-defended) cardinal side of camp from `CampSectors`.
    pub(crate) fn weakest_camp_side(&self) -> game::horde_tactics::CampSide {
        let sectors = self.influence.sectors();
        let idx = sectors.weakest_or_least_defended();
        game::horde_tactics::sector_to_side(idx, sectors.count())
    }
}
