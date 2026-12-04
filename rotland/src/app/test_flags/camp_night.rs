//! `--camp-night=` and `--wall-hp=` test flags plus the pure scripted-run judge (R58-01).

// new: DECISIONS 2026-12-04 (scripted siege under 3 min)
const RUN_LIMIT_S: f32 = 150.0;
// new: DECISIONS 2026-12-04 (repair once walls lost 10%)
const REPAIR_AFTER_DROP_FRAC: f32 = 0.1;

/// Every `--camp-night=` mode, as the warning and docs list them.
pub const CAMP_NIGHT_FLAG_NAMES: &str = "warn|probe|siege|breach|siege_view";

/// Test mode for `--camp-night=<mode>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CampNightFlag {
    Warn,
    Probe,
    Siege,
    Breach,
    SiegeView,
}

impl CampNightFlag {
    /// Parses a `CAMP_NIGHT_FLAG_NAMES` entry (case-insensitive). Anything else is `None`.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "warn" => Some(Self::Warn),
            "probe" => Some(Self::Probe),
            "siege" => Some(Self::Siege),
            "breach" => Some(Self::Breach),
            "siege_view" => Some(Self::SiegeView),
            _ => None,
        }
    }

    /// The flag name as typed on the command line.
    pub fn key(self) -> &'static str {
        match self {
            Self::Warn => "warn",
            Self::Probe => "probe",
            Self::Siege => "siege",
            Self::Breach => "breach",
            Self::SiegeView => "siege_view",
        }
    }
}

/// Parses `--wall-hp=<0..1>`. Rejects anything outside `0.0..=1.0` or non-numeric.
pub fn parse_wall_hp(raw: &str) -> Option<f32> {
    raw.trim().parse::<f32>().ok().filter(|v| (0.0..=1.0).contains(v))
}

/// Starting wall HP fraction for `--camp-night` / `--wall-hp`.
pub fn start_wall_frac(flag: Option<CampNightFlag>, wall_hp: Option<f32>) -> Option<f32> {
    if wall_hp.is_some() {
        return wall_hp;
    }
    if flag == Some(CampNightFlag::Breach) {
        // new: DECISIONS 2026-12-04 (breach test starts at 5% walls)
        return Some(0.05);
    }
    None
}

/// Pure per-frame judge for `--camp-night=probe|siege|breach`.
#[derive(Clone, Debug, PartialEq)]
pub struct CampNightRun {
    pub flag: CampNightFlag,
    pub elapsed: f32,
    pub attack_seen: bool,
    pub max_attackers: usize,
    pub hp_start: Option<f32>,
    pub hp_min: f32,
    pub wall_max: f32,
    pub repair_asked: bool,
    pub repair_done: bool,
    pub hp_before_repair: f32,
    pub hp_after_repair: f32,
    pub breached_seen: bool,
    pub traders_closed_seen: bool,
    pub reported: bool,
    done: bool,
}

impl CampNightRun {
    /// Starts a scripted run for `Probe`, `Siege` or `Breach`. Returns `None` for picture-only modes.
    pub fn new(flag: CampNightFlag) -> Option<Self> {
        if !matches!(flag, CampNightFlag::Probe | CampNightFlag::Siege | CampNightFlag::Breach) {
            return None;
        }
        Some(Self {
            flag,
            elapsed: 0.0,
            attack_seen: false,
            max_attackers: 0,
            hp_start: None,
            hp_min: f32::INFINITY,
            wall_max: 0.0,
            repair_asked: false,
            repair_done: false,
            hp_before_repair: 0.0,
            hp_after_repair: 0.0,
            breached_seen: false,
            traders_closed_seen: false,
            reported: false,
            done: false,
        })
    }

    /// Advances the scripted run by one frame.
    pub fn step(&mut self, dt: f32, attack_active: bool, attackers: usize, wall_hp: f32, wall_max: f32, traders_open: bool) {
        if self.done {
            return;
        }
        self.elapsed += dt;
        if attack_active && !self.attack_seen {
            self.attack_seen = true;
            self.hp_start = Some(wall_hp);
        }
        self.max_attackers = self.max_attackers.max(attackers);
        self.hp_min = self.hp_min.min(wall_hp);
        self.wall_max = self.wall_max.max(wall_max);
        self.breached_seen |= wall_max > 0.0 && wall_hp <= 0.0 && self.attack_seen;
        self.traders_closed_seen |= !traders_open;
        if self.flag == CampNightFlag::Siege
            && !self.repair_asked
            && wall_max > 0.0
            && let Some(start) = self.hp_start
            && start - wall_hp >= REPAIR_AFTER_DROP_FRAC * wall_max
        {
            self.repair_asked = true;
        }
        let goal_done = match self.flag {
            CampNightFlag::Siege => self.repair_done,
            CampNightFlag::Probe => self.attack_seen && !attack_active,
            CampNightFlag::Breach => self.traders_closed_seen,
            CampNightFlag::Warn | CampNightFlag::SiegeView => false,
        };
        if goal_done || self.elapsed >= RUN_LIMIT_S {
            self.done = true;
        }
    }

    /// True once walls have lost 10% during a siege and repair has not been recorded yet.
    pub fn wants_repair(&self) -> bool {
        self.repair_asked && !self.repair_done
    }

    /// Records the wall HP before and after the scripted repair.
    pub fn note_repair(&mut self, hp_before: f32, hp_after: f32) {
        self.repair_done = true;
        self.hp_before_repair = hp_before;
        self.hp_after_repair = hp_after;
        if self.flag == CampNightFlag::Siege {
            self.done = true;
        }
    }

    /// True once the run reached its goal or hit the 150 s limit.
    pub fn is_done(&self) -> bool {
        self.done
    }

    /// Checks whether every goal for this mode passed, naming the first missing condition on failure.
    pub fn verdict(&self) -> Result<(), String> {
        if !self.attack_seen {
            return Err(format!("no attack in {RUN_LIMIT_S:.0} s"));
        }
        if self.max_attackers < 1 {
            return Err("no attackers spawned".to_string());
        }
        match self.flag {
            CampNightFlag::Siege => {
                let drop = self.hp_start.map_or(0.0, |s| s - self.hp_min);
                if self.wall_max <= 0.0 || drop < REPAIR_AFTER_DROP_FRAC * self.wall_max {
                    return Err("walls did not lose 10%".to_string());
                }
                if !self.repair_done {
                    return Err("repair did not run".to_string());
                }
                if self.hp_after_repair <= self.hp_before_repair {
                    return Err("repair did not raise wall HP".to_string());
                }
            }
            CampNightFlag::Probe if self.breached_seen => return Err("walls breached during probe".to_string()),
            CampNightFlag::Breach => {
                if !self.breached_seen {
                    return Err("walls were not breached".to_string());
                }
                if !self.traders_closed_seen {
                    return Err("traders did not close".to_string());
                }
            }
            CampNightFlag::Probe | CampNightFlag::Warn | CampNightFlag::SiegeView => {}
        }
        Ok(())
    }

    /// Two console lines summarizing the run and its PASS / FAIL verdict.
    pub fn report(&self) -> Vec<String> {
        let hp_start = self.hp_start.unwrap_or(0.0);
        let hp_min = if self.hp_min.is_finite() { self.hp_min } else { 0.0 };
        let summary = format!(
            "camp night: mode={} t={:.1} attackers={} hp_start={:.0} hp_min={:.0} repair={:.0}->{:.0} breached={} traders_closed={}",
            self.flag.key(), self.elapsed, self.max_attackers, hp_start, hp_min,
            self.hp_before_repair, self.hp_after_repair, self.breached_seen, self.traders_closed_seen,
        );
        let verdict = match self.verdict() {
            Ok(()) => "camp night: PASS".to_string(),
            Err(why) => format!("camp night: FAIL: {why}"),
        };
        vec![summary, verdict]
    }
}
