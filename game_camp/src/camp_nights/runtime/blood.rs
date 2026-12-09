//! Blood Moon glue for the camp-night state machine (V10-W3 Z2).

use glam::{Vec2, Vec3};

use crate::blood_moon::{
    BloodMoonEvent, BloodMoonInput, BloodRewardEntry, BloodWavePlan,
};

use super::super::state::{CampNightEvent, CampNightHud, CampNightInput};
use super::CampNights;

impl CampNights {
    /// Feeds this frame's heat sources (running generators, gunshots at the camp) to the Blood Moon.
    pub fn set_heat(&mut self, generators_running: bool, gunshots: u32) {
        self.blood.set_heat_inputs(generators_running, gunshots);
    }

    /// Red sky tint for the render lighting: `(colour, strength 0..1)`, or `None` by day.
    pub fn blood_moon_sky(&self) -> Option<(Vec3, f32)> {
        let strength = self.blood.tint();
        if strength <= 0.0 {
            return None;
        }
        let c = self.blood.config().sky_tint;
        Some((Vec3::new(c[0], c[1], c[2]), strength * self.blood.config().sky_strength))
    }

    /// Items the dawn reward crate drops at the camp gate.
    pub fn blood_reward(&self) -> &[BloodRewardEntry] {
        &self.blood.config().reward
    }

    /// Special zombie kinds used by the later Blood Moon waves.
    pub fn blood_special_kinds(&self) -> &[String] {
        &self.blood.config().special_kinds
    }

    /// Adds spawned zombie ids to the running attack (Blood Moon wave or reinforcement).
    pub fn push_attackers(&mut self, ids: Vec<u64>) {
        self.attackers.extend(ids);
        self.spawned = true;
    }

    /// Ticks the Blood Moon and turns its events into camp-night events.
    pub(super) fn tick_blood_moon(&mut self, input: &CampNightInput<'_>) -> Vec<CampNightEvent> {
        let near = Vec2::new(input.player.x - input.camp_center.x, input.player.z - input.camp_center.z)
            .length()
            <= self.cfg.near_camp_m;
        let out = self.blood.tick(BloodMoonInput {
            dt: input.dt,
            day: input.day,
            hour: input.hour,
            player_near: near,
        });
        let mut events = Vec::new();
        for ev in out.events {
            match ev {
                BloodMoonEvent::Dusk => events.push(CampNightEvent::BloodMoonDusk),
                BloodMoonEvent::Started => {}
                BloodMoonEvent::Ended => events.push(CampNightEvent::BloodMoonEnded {
                    // No reward when the walls were broken and the camp overrun.
                    reward: self.blood.reward_pending() && !self.breach,
                }),
            }
        }
        events
    }

    /// Starts the next Blood Moon wave when the attack is between waves.
    pub(super) fn begin_blood_wave(&mut self, day: i32, awake: usize) -> Option<BloodWavePlan> {
        self.blood.begin_wave(day, awake)
    }

    /// Spawns a queued batch of the current wave once there is room under the awake cap.
    pub(super) fn reinforce_blood_wave(&mut self, awake: usize) -> Option<(usize, usize)> {
        self.blood.reinforce(awake)
    }

    /// The Blood Moon keeps the night going (another wave or queued zombies).
    pub(super) fn blood_wants_next_wave(&self) -> bool {
        self.blood.wants_next_wave()
    }

    /// Every zombie of the current Blood Moon wave has spawned.
    pub(super) fn blood_wave_cleared(&self) -> bool {
        self.blood.wave_cleared()
    }

    /// The current Blood Moon wave number (0 before the first wave).
    pub(super) fn blood_wave(&self) -> usize {
        self.blood.wave()
    }

    /// Merges the Blood Moon HUD line over the siege HUD.
    pub(super) fn merge_blood_hud(&mut self) {
        let Some(bh) = self.blood.hud() else {
            return;
        };
        let text = bh.text.clone();
        let danger = bh.danger;
        let wall_fraction = self.hud.as_ref().and_then(|h| h.wall_fraction);
        self.hud = Some(CampNightHud { text, wall_fraction, danger });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camp_nights::{CampNightInput, CampNightsConfig, NightZombie};
    use glam::Vec3;

    fn input<'a>(day: i32, hour: f32, zombies: &'a [NightZombie<'a>]) -> CampNightInput<'a> {
        CampNightInput {
            dt: 1.0,
            day,
            hour,
            camp_center: Vec3::ZERO,
            camp_yaw: 0.0,
            wall_radius: 20.0,
            player: Vec3::ZERO,
            walls_level: 1,
            wall_hp: 500.0,
            wall_hp_max: 500.0,
            zombies,
        }
    }

    #[test]
    fn blood_moon_night_runs_waves_through_the_siege_flow() {
        let cfg = CampNightsConfig::from_repo().expect("data/camp_nights.json must load");
        let mut nights = CampNights::new(cfg);

        // Dusk on night 7: red sky warning, no attack yet.
        let mut dusk_events = Vec::new();
        for _ in 0..2 {
            dusk_events.extend(nights.tick(input(7, 19.0, &[])).events);
        }
        assert!(dusk_events.contains(&CampNightEvent::BloodMoonDusk));

        // 20:00: the Blood Moon night is a siege; after the delay the first wave spawns.
        let mut wave = None;
        for _ in 0..40 {
            for ev in nights.tick(input(7, 20.0, &[])).events {
                if let CampNightEvent::BloodWave { wave: w, size, .. } = ev {
                    wave = Some((w, size));
                }
            }
        }
        assert_eq!(wave.map(|(w, _)| w), Some(1), "first blood wave starts");
        assert!(wave.is_some_and(|(_, size)| size > 0), "wave has zombies");
        assert!(nights.blood_moon_sky().is_some(), "red sky at night");
    }
}
