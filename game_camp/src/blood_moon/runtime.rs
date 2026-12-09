//! Blood Moon run state: dusk warning, three camp waves, heat, the awake-cap queue and the dawn reward.

use super::config::BloodMoonConfig;
use super::rules::{
    heat_zombies, is_blood_moon_night, is_blood_window, spawn_now, tint_strength, wave_size,
    wave_specials,
};

/// Events the Blood Moon sends to the camp-night messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BloodMoonEvent {
    /// Dusk: the red sky starts and the horde gathers.
    Dusk,
    /// The assault started (the player is at the camp).
    Started,
    /// Dawn: the night is over and the reward waits at the camp gate.
    Ended,
}

/// One tick's inputs for the Blood Moon.
#[derive(Clone, Copy, Debug)]
pub struct BloodMoonInput {
    pub dt: f32,
    pub day: i32,
    pub hour: f32,
    pub player_near: bool,
}

/// What one tick produced.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BloodMoonOut {
    pub events: Vec<BloodMoonEvent>,
}

/// One wave's spawn plan, already capped by the awake limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BloodWavePlan {
    /// 1-based wave number.
    pub wave: usize,
    /// Zombies to spawn now.
    pub size: usize,
    /// How many of `size` are special kinds.
    pub specials: usize,
}

/// HUD line for the Blood Moon.
#[derive(Clone, Debug, PartialEq)]
pub struct BloodMoonHud {
    pub text: String,
    pub danger: bool,
}

/// Blood Moon state kept inside `CampNights`.
#[derive(Clone, Debug)]
pub struct BloodMoon {
    cfg: BloodMoonConfig,
    /// Night day of the running Blood Moon (`None` = not running).
    night: Option<i32>,
    /// Waves started tonight.
    wave: usize,
    /// Zombies of the current wave waiting for room under the awake cap.
    queued: usize,
    /// Heat from generators and gunfire (extra zombies per wave).
    heat: f32,
    generators_running: bool,
    pending_shots: u32,
    reward: bool,
    dusk_warned: bool,
    tint: f32,
    hud: Option<BloodMoonHud>,
}

impl BloodMoon {
    /// Creates the Blood Moon state with the given tuning.
    pub fn new(cfg: BloodMoonConfig) -> Self {
        Self {
            cfg,
            night: None,
            wave: 0,
            queued: 0,
            heat: 0.0,
            generators_running: false,
            pending_shots: 0,
            reward: false,
            dusk_warned: false,
            tint: 0.0,
            hud: None,
        }
    }

    pub fn config(&self) -> &BloodMoonConfig {
        &self.cfg
    }

    /// Feeds this frame's heat sources (running generators, gunshots at the camp).
    pub fn set_heat_inputs(&mut self, generators_running: bool, gunshots: u32) {
        self.generators_running = generators_running;
        self.pending_shots = self.pending_shots.saturating_add(gunshots);
    }

    /// The assault is running (the player was at the camp during a Blood Moon night).
    pub fn active(&self) -> bool {
        self.night.is_some()
    }

    /// Red sky strength this frame (0 by day).
    pub fn tint(&self) -> f32 {
        self.tint
    }

    /// HUD line for this frame, if any.
    pub fn hud(&self) -> Option<&BloodMoonHud> {
        self.hud.as_ref()
    }

    /// Heat collected so far (extra zombies at the next wave).
    pub fn heat(&self) -> f32 {
        self.heat
    }

    /// Waves started tonight (1-based after the first spawn).
    pub fn wave(&self) -> usize {
        self.wave
    }

    /// The reward crate is waiting for the player.
    pub fn reward_pending(&self) -> bool {
        self.reward
    }

    /// Advances the calendar, heat, warning and HUD by one frame.
    pub fn tick(&mut self, input: BloodMoonInput) -> BloodMoonOut {
        let mut out = BloodMoonOut::default();
        let dt = input.dt.max(0.0);
        let (every, dusk, dawn) = (self.cfg.every_nights, self.cfg.dusk_hour, self.cfg.dawn_hour);
        let (gen_per_sec, shot_heat, decay, heat_max) = (
            self.cfg.heat.generator_per_sec,
            self.cfg.heat.gunshot,
            self.cfg.heat.decay_per_sec,
            self.cfg.heat.max,
        );
        let nd = crate::camp_nights::night_day(input.day, input.hour);
        let tonight = is_blood_moon_night(nd, every);
        let window = is_blood_window(input.hour, dusk, dawn);
        self.tint = if tonight {
            tint_strength(input.hour, dusk, dawn)
        } else {
            0.0
        };

        // Heat: running generators and gunfire at the camp bring more zombies.
        let gen_on = if self.generators_running { 1.0 } else { 0.0 };
        let gain = gen_per_sec.max(0.0) * gen_on * dt + shot_heat.max(0.0) * self.pending_shots as f32;
        self.pending_shots = 0;
        self.heat = (self.heat + gain - decay.max(0.0) * dt).clamp(0.0, heat_max.max(0.0));

        if tonight && window && input.player_near {
            if self.night != Some(nd) {
                self.night = Some(nd);
                self.wave = 0;
                self.queued = 0;
                self.dusk_warned = false;
                out.events.push(BloodMoonEvent::Started);
            }
            if !self.dusk_warned {
                self.dusk_warned = true;
                out.events.push(BloodMoonEvent::Dusk);
            }
        } else if self.night.is_some() && !window {
            // Dawn: the night is over and the reward crate appears at the camp.
            self.night = None;
            self.wave = 0;
            self.queued = 0;
            self.reward = true;
            out.events.push(BloodMoonEvent::Ended);
        }

        let waves = self.cfg.waves.max(1) as usize;
        self.hud = if self.night.is_some() {
            let text = if self.wave == 0 {
                "BLOOD MOON: the horde gathers".to_string()
            } else if self.wave < waves || !self.wave_cleared() {
                format!("BLOOD MOON: wave {}/{}", self.wave.min(waves), waves)
            } else {
                format!("BLOOD MOON: {waves} waves survived")
            };
            Some(BloodMoonHud { text, danger: true })
        } else if tonight && window {
            Some(BloodMoonHud { text: "BLOOD MOON rises at dusk".to_string(), danger: false })
        } else {
            None
        };
        out
    }

    /// Starts the next wave: spawns what fits under the awake cap and queues the rest.
    pub fn begin_wave(&mut self, day: i32, awake: usize) -> Option<BloodWavePlan> {
        if !self.active() || self.wave >= self.cfg.waves as usize || self.queued > 0 {
            return None;
        }
        let index = self.wave;
        let total = wave_size(index, day, &self.cfg) + heat_zombies(self.heat);
        self.wave += 1;
        let size = spawn_now(total, awake, self.cfg.max_awake);
        self.queued = total - size;
        Some(BloodWavePlan {
            wave: self.wave,
            size,
            specials: wave_specials(index, size, &self.cfg),
        })
    }

    /// Spawns the next queued batch of the current wave once there is room.
    pub fn reinforce(&mut self, awake: usize) -> Option<(usize, usize)> {
        if self.wave == 0 {
            return None;
        }
        let size = spawn_now(self.queued, awake, self.cfg.max_awake);
        if size == 0 {
            return None;
        }
        self.queued -= size;
        Some((size, wave_specials(self.wave - 1, size, &self.cfg)))
    }

    /// Every zombie of the current wave has spawned.
    pub fn wave_cleared(&self) -> bool {
        self.queued == 0
    }

    /// The running Blood Moon has another wave to start.
    pub fn wants_next_wave(&self) -> bool {
        self.active() && self.wave < self.cfg.waves as usize && self.queued == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blood() -> BloodMoon {
        BloodMoon::new(BloodMoonConfig::default())
    }

    fn tick_at(blood: &mut BloodMoon, day: i32, hour: f32, near: bool) -> BloodMoonOut {
        blood.tick(BloodMoonInput { dt: 1.0, day, hour, player_near: near })
    }

    #[test]
    fn dusk_starts_the_warning_and_dawn_ends_with_reward() {
        let mut blood = blood();
        let dusk = tick_at(&mut blood, 7, 19.0, true);
        assert_eq!(dusk.events, vec![BloodMoonEvent::Started, BloodMoonEvent::Dusk]);
        assert!(blood.active());
        assert!((blood.tint() - 0.0).abs() < 1e-4, "dusk starts the fade");
        tick_at(&mut blood, 7, 22.0, true);
        assert_eq!(blood.tint(), 1.0);
        let morning = tick_at(&mut blood, 8, 6.0, true);
        assert_eq!(morning.events, vec![BloodMoonEvent::Ended]);
        assert!(!blood.active());
        assert!(blood.reward_pending());
    }

    #[test]
    fn no_events_on_a_normal_night() {
        let mut blood = blood();
        let out = tick_at(&mut blood, 3, 22.0, true);
        assert!(out.events.is_empty());
        assert!(!blood.active());
        assert_eq!(blood.tint(), 0.0);
    }

    #[test]
    fn waves_spawn_and_queue_under_the_awake_cap() {
        let mut blood = blood();
        tick_at(&mut blood, 7, 22.0, true);
        // Wave 1: 8 + day 7 = 15 zombies; 35 are already awake so only 5 fit.
        let plan = blood.begin_wave(7, 35).expect("wave 1 starts");
        assert_eq!(plan, BloodWavePlan { wave: 1, size: 5, specials: 0 });
        assert!(!blood.wave_cleared(), "10 wait in the queue");
        assert_eq!(blood.reinforce(38), Some((2, 0)));
        assert_eq!(blood.reinforce(40), None, "no room under the cap");
        assert_eq!(blood.reinforce(0), Some((8, 0)));
        assert!(blood.wave_cleared());
        assert!(blood.wants_next_wave());

        // Wave 2 starts with specials, wave 3 after it.
        let plan2 = blood.begin_wave(7, 0).expect("wave 2 starts");
        assert_eq!(plan2.wave, 2);
        assert_eq!(plan2.size, 19);
        assert_eq!(plan2.specials, 6);
        assert!(blood.wants_next_wave());
        let plan3 = blood.begin_wave(7, 0).expect("wave 3 starts");
        assert_eq!(plan3.wave, 3);
        assert_eq!(plan3.size, 23);
        assert!(!blood.wants_next_wave(), "no wave 4");
    }

    #[test]
    fn heat_from_generators_and_gunfire_adds_zombies() {
        let mut blood = blood();
        tick_at(&mut blood, 3, 22.0, true); // not a blood night, heat still builds
        blood.set_heat_inputs(true, 5);
        tick_at(&mut blood, 3, 22.0, true);
        // 0.5 (one generator second) + 5 (shots) - 0.15 decay = 5.35
        let heat = blood.heat();
        assert!((heat - 5.35).abs() < 1e-3, "heat {heat}");
        blood.set_heat_inputs(false, 0);
        for _ in 0..200 {
            tick_at(&mut blood, 3, 22.0, true);
        }
        assert!(blood.heat() < 1.0, "heat decays when the camp is quiet");
    }

    #[test]
    fn heat_is_added_to_the_next_wave() {
        let mut blood = blood();
        tick_at(&mut blood, 7, 22.0, true);
        blood.set_heat_inputs(false, 8);
        tick_at(&mut blood, 7, 22.0, true);
        // 8 heat - 0.15 decay -> rounds to 8 extra, 15 + 8 = 23.
        let plan = blood.begin_wave(7, 0).expect("wave 1 starts");
        assert_eq!(plan.size, 23);
    }
}
