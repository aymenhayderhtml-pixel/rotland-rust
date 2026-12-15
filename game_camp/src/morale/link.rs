//! Glue between the morale roster and the camp director (V10 N3 wiring).
//! Adds members for new residents, applies work speed, runs the dawn night report and
//! gives the Workers panel its line. The roster stays keyed by resident id.

use crate::camp::CampLifeDirector;

use super::config::MoraleConfig;
use super::rules;
use super::state::NightReport;

/// Hour when the night report runs (dawn).
const DAWN_HOUR: f32 = 5.0;

/// Stable 0..1 number from a text and a salt (FNV-1a), so no RNG state is needed.
fn roll01(text: &str, salt: u32) -> f32 {
    let mut h: u32 = 2_166_136_261 ^ salt;
    for b in text.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(16_777_619);
    }
    (h % 10_000) as f32 / 10_000.0
}

impl CampLifeDirector {
    /// Adds a roster member for each visible resident who has none yet.
    /// The profession and traits come from data/camp_morale.json.
    pub fn morale_sync(&mut self) {
        let Some(cfg) = self.morale_cfg.as_ref() else {
            return;
        };
        let mut professions: Vec<&String> = cfg.professions.keys().collect();
        professions.sort();
        if professions.is_empty() {
            return;
        }
        for r in &mut self.residents {
            // Members who died for good stay hidden and never rejoin
            if self.morale.is_dead(&r.id) {
                r.visible = false;
                continue;
            }
            // Members who left camp are hidden and must not come back
            if !r.visible || self.morale.member(&r.id).is_some() {
                continue;
            }
            let pick = (roll01(&r.id, 11) * professions.len() as f32) as usize;
            let profession = professions[pick.min(professions.len() - 1)].clone();
            let mut n = 0u32;
            let traits = rules::pick_traits(cfg, || {
                n += 1;
                roll01(&r.id, 100 + n)
            });
            self.morale.add_member(cfg, &r.id, &profession, traits);
        }
    }

    /// Sets every resident's job speed from their roster entry (1.0 when not in it).
    pub fn morale_apply_speed(&mut self) {
        let Some(cfg) = self.morale_cfg.as_ref() else {
            return;
        };
        for r in self.residents.iter_mut() {
            r.work_mult = self.morale.member(&r.id).map_or(1.0, |m| rules::work_speed(m, cfg));
        }
    }

    /// Records that a night attack reached camp. Read at the next dawn.
    pub fn morale_note_attack(&mut self, attacked: bool) {
        self.morale_attacked |= attacked;
    }

    /// Once per frame: sync members and speeds. At dawn (once per game day) runs the night
    /// report: beds, comfort and the attack flag move morale, and unhappy members may leave.
    /// `food_kinds` and `hungry` come from the camp pantry and the player's needs (QF).
    pub fn morale_tick(&mut self, day: i32, hour: f32, beds: u32, comfort: bool, food_kinds: u32, hungry: bool) {
        if self.morale_cfg.is_none() {
            return;
        }
        self.morale_sync();
        if hour >= DAWN_HOUR && self.morale_day != day {
            self.morale_day = day;
            let report = NightReport {
                food_kinds,
                comfort,
                beds,
                hungry,
                raided: self.morale_attacked,
                won: self.morale_attacked,
                deaths: 0,
            };
            self.morale_attacked = false;
            if let Some(cfg) = self.morale_cfg.as_ref() {
                let mut n = 0u32;
                let leavers = self.morale.end_night(cfg, &report, || {
                    n += 1;
                    roll01("leave", n)
                });
                for r in self.residents.iter_mut() {
                    if leavers.contains(&r.id) {
                        r.visible = false;
                    }
                }
            }
        }
        self.morale_apply_speed();
    }

    /// Restores the roster from the save value (an old save or damaged data gives an empty roster).
    pub fn morale_from_save(&mut self, value: &serde_json::Value) {
        if let Some(cfg) = self.morale_cfg.as_ref() {
            self.morale.from_save(value, cfg);
        }
        let dead = self.morale.dead.clone();
        self.morale_hide_dead(&dead);
    }

    /// The roster as a save value (`systems.extra["camp_morale"]`).
    pub fn morale_to_save(&self) -> serde_json::Value {
        self.morale.to_save()
    }

    /// One Workers panel line, e.g. "farmer | Brave | morale 60 (ok)".
    pub fn morale_line(&self, id: &str) -> Option<String> {
        let cfg = self.morale_cfg.as_ref()?;
        self.morale.member(id).map(|m| rules::member_summary(m, cfg))
    }

    /// One frame of a night attack (V10 P3 RG): while the camp is breached, members are downed
    /// one at a time. Returns the newly downed member id.
    pub fn morale_down_frame(&mut self, dt: f32, breached_attack: bool) -> Option<String> {
        let cfg = self.morale_cfg.as_ref()?;
        let candidates: Vec<String> = self
            .residents
            .iter()
            .filter(|r| r.visible)
            .map(|r| r.id.clone())
            .collect();
        self.morale.siege_frame(cfg, dt, breached_attack, &candidates)
    }

    /// Counts down downed members. Returns the ids that died for good.
    pub fn morale_tick_downed(&mut self, dt: f32) -> Vec<String> {
        let Some(cfg) = self.morale_cfg.as_ref() else {
            return Vec::new();
        };
        let mut n = 0u32;
        self.morale.tick_downed(cfg, dt, || {
            n += 1;
            roll01("downed", n)
        })
    }

    /// Helps a downed member up. Returns true when one was helped.
    pub fn morale_help(&mut self, id: &str) -> bool {
        self.morale.help_downed(id)
    }

    /// The members downed and waiting for help.
    pub fn morale_downed(&self) -> &[crate::morale::DownedMember] {
        self.morale.downed_members()
    }

    /// Hides the residents who died for good.
    pub fn morale_hide_dead(&mut self, ids: &[String]) {
        for r in self.residents.iter_mut() {
            if ids.contains(&r.id) {
                r.visible = false;
            }
        }
    }
}

/// Loads the morale data for a new director. `None` turns morale off (the data file is missing or broken).
pub fn load_morale_config() -> Option<MoraleConfig> {
    MoraleConfig::from_repo().ok()
}
