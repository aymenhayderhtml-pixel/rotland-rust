//! Stateful camp-nights simulation: rhythm, warning, attacks, breach, and save/load.

use glam::{Vec2, Vec3};

use super::config::CampNightsConfig;
use super::learning::{SiegeLearningConfig, SiegeMemory, SiegeSide};
use super::messages::{build_hud, build_map_warning};
use super::rules::{
    away_siege_damage, bang_wall_damage, first_siege_day, guard_anchor_point, hours_until_siege,
    inside_ring, is_night_hour, night_day, to_local, wall_attack_spot,
};
use super::state::{
    AttackerOrder, CampNightEvent, CampNightHud, CampNightInput, CampNightOut, CampNightsSave,
    NightKind, NightZombie,
};

/// Pure camp-nights state machine updated once per frame.
#[derive(Clone, Debug)]
pub struct CampNights {
    cfg: CampNightsConfig,
    save: CampNightsSave,
    test_mode: bool,
    attack: Option<(NightKind, bool)>,
    timer: f32,
    attackers: Vec<u64>,
    /// Probe attackers that have started their one bang (`probeBangsOnce`); cleared per night.
    banged: Vec<u64>,
    spawned: bool,
    breach: bool,
    warned: bool,
    hud: Option<CampNightHud>,
    map: Option<String>,
    smoke: bool,
    anchor: Option<Vec3>,
    learn_cfg: SiegeLearningConfig,
    side_defences: [f32; 4],
    siege_hits: [f32; 4],
    siege_undefended: [f32; 4],
    active_focus: Option<SiegeSide>,
    recorded_this_siege: bool,
}

impl CampNights {
    /// Creates a new camp-nights controller with the given config.
    pub fn new(cfg: CampNightsConfig) -> Self {
        let learn_cfg = SiegeLearningConfig::from_repo().unwrap_or_default();
        Self {
            cfg, save: CampNightsSave::default(), test_mode: false, attack: None, timer: 0.0,
            attackers: Vec::new(), banged: Vec::new(), spawned: false, breach: false, warned: false,
            hud: None, map: None, smoke: false, anchor: None,
            learn_cfg, side_defences: [0.0; 4], siege_hits: [0.0; 4], siege_undefended: [0.0; 4],
            active_focus: None, recorded_this_siege: false,
        }
    }

    pub fn config(&self) -> &CampNightsConfig { &self.cfg }
    pub fn siege_memory(&self) -> &SiegeMemory { &self.save.learning }
    pub fn set_side_defences(&mut self, defences: [f32; 4]) { self.side_defences = defences; }
    pub fn set_next_siege_focus(&mut self, side: Option<SiegeSide>) {
        self.save.learning.next_focus = side;
        self.active_focus = side;
    }
    pub fn next_siege_focus(&self) -> Option<SiegeSide> {
        self.save.learning.next_focus
    }
    pub fn attack_focus_side(&self) -> Option<SiegeSide> {
        self.active_focus.or(self.save.learning.next_focus)
    }
    /// Short pre-siege hint text (e.g. `"They are coming from the east gate"`) during warning or pending siege.
    pub fn pre_siege_hint(&self) -> Option<String> {
        let pending_siege = matches!(self.attack, Some((NightKind::Siege, false)));
        if !self.warned && !pending_siege {
            return None;
        }
        let side = self
            .active_focus
            .or(self.save.learning.next_focus)
            .unwrap_or_else(|| self.save.learning.pick_focus(&self.side_defences, &self.learn_cfg));
        Some(self.learn_cfg.format_hint(side))
    }
    pub fn set_test_mode(&mut self, on: bool) { self.test_mode = on; }
    pub fn attack_kind(&self) -> Option<NightKind> { self.attack.map(|(k, _)| k) }
    pub fn attack_active(&self) -> bool { matches!(self.attack, Some((_, true))) }
    pub fn attackers(&self) -> &[u64] { &self.attackers }
    pub fn hud(&self) -> Option<&CampNightHud> { self.hud.as_ref() }
    pub fn map_warning(&self) -> Option<&str> { self.map.as_deref() }
    pub fn red_smoke(&self) -> bool { self.smoke }
    pub fn traders_open(&self) -> bool { !self.breach }
    pub fn camp_safe(&self) -> bool { !self.breach }
    pub fn guard_anchor(&self) -> Option<Vec3> { self.anchor }

    /// Registers the spawned attacker zombie IDs for the current started attack.
    pub fn set_attackers(&mut self, ids: Vec<u64>) {
        self.attackers = ids;
        self.banged.clear();
        self.spawned = true;
    }

    /// Forces tonight (relative to `(day, hour)`) to run as a probe or siege.
    pub fn force_tonight(&mut self, kind: NightKind, day: i32, hour: f32) {
        let nd = night_day(day, hour);
        let every = self.cfg.siege_every_nights.max(1);
        self.save.next_siege_day = match kind {
            NightKind::Siege => nd,
            NightKind::Probe => nd + every,
        };
        self.save.last_night_day = nd - 1;
        self.clear_attack();
        self.warned = false;
    }

    /// Starts an immediate active siege with already-spawned attacker IDs (used by scene `setup.siege_count`).
    pub fn start_siege_with_attackers(&mut self, day: i32, hour: f32, ids: Vec<u64>) {
        let nd = night_day(day, hour);
        let every = self.cfg.siege_every_nights.max(1);
        self.save.last_night_day = nd;
        self.save.next_siege_day = nd + every;
        self.clear_attack();
        let focus = self
            .save
            .learning
            .next_focus
            .unwrap_or_else(|| self.save.learning.pick_focus(&self.side_defences, &self.learn_cfg));
        self.active_focus = Some(focus);
        self.save.learning.next_focus = Some(focus);
        self.siege_hits = [0.0; 4];
        self.siege_undefended = [0.0; 4];
        self.recorded_this_siege = false;
        self.attack = Some((NightKind::Siege, true));
        self.set_attackers(ids);
        self.warned = false;
    }

    /// Advances the camp-nights simulation by `input.dt` seconds.
    pub fn tick(&mut self, input: CampNightInput<'_>) -> CampNightOut {
        let mut out = CampNightOut::default();
        let dt = input.dt.max(0.0);
        let nd = night_day(input.day, input.hour);
        let is_night = is_night_hour(input.hour);
        let player_near = Vec2::new(input.player.x - input.camp_center.x, input.player.z - input.camp_center.z)
            .length()
            <= self.cfg.near_camp_m;

        if self.save.next_siege_day <= 0 && self.save.last_night_day >= 0 {
            self.save.next_siege_day = first_siege_day(input.day, self.cfg.siege_every_nights);
        }

        let hours_left = hours_until_siege(input.day, input.hour, self.save.next_siege_day);
        let warning = hours_left > 0.0 && hours_left <= self.cfg.warning_hours;
        if warning && !self.warned {
            self.warned = true;
            if self.save.learning.next_focus.is_none() {
                self.save.learning.next_focus = Some(
                    self.save.learning.pick_focus(&self.side_defences, &self.learn_cfg),
                );
            }
            out.events.push(CampNightEvent::WarningStarted { hours_left });
        } else if !warning {
            self.warned = false;
        }

        if is_night && nd != self.save.last_night_day {
            self.save.last_night_day = nd;
            let kind = if nd >= self.save.next_siege_day {
                self.save.next_siege_day += self.cfg.siege_every_nights.max(1);
                NightKind::Siege
            } else {
                NightKind::Probe
            };
            self.clear_attack();
            self.attack = Some((kind, false));
        }

        let mut just_breached = self.step_pending(dt, is_night, player_near, &input, &mut out);
        let mut just_spawned_yard = false;
        if self.save.pending_yard && player_near {
            self.save.pending_yard = false;
            just_spawned_yard = true;
            out.events.push(CampNightEvent::SpawnYard { size: self.cfg.probe_size });
        }

        let attack_was_started = matches!(self.attack, Some((_, true)));
        if let Some((kind, true)) = self.attack {
            self.step_started(kind, dt, &input, &mut out, is_night);
        }

        let any_inside = input
            .zombies
            .iter()
            .any(|z| inside_ring(input.camp_center, input.camp_yaw, input.wall_radius, z.position));
        if attack_was_started
            && !self.breach
            && ((input.walls_level > 0 && input.wall_hp - out.wall_damage <= 0.0)
                || (input.walls_level == 0 && any_inside))
        {
            self.set_breach(true);
            just_breached = true;
            if matches!(self.attack, Some((NightKind::Siege, true))) {
                self.record_siege_outcome();
            }
            out.events.push(CampNightEvent::WallsBreached);
        }
        if self.breach && !just_breached && !self.save.pending_yard && !just_spawned_yard && !any_inside && self.attackers.is_empty() {
            self.set_breach(false);
            out.events.push(CampNightEvent::YardCleared);
        }

        self.update_outputs(warning, hours_left, &input, out.wall_damage);
        out
    }

    fn step_pending(
        &mut self,
        dt: f32,
        is_night: bool,
        player_near: bool,
        input: &CampNightInput<'_>,
        out: &mut CampNightOut,
    ) -> bool {
        let Some((kind, false)) = self.attack else { return false };
        if !is_night {
            self.clear_attack();
            return false;
        }
        self.timer += dt;
        let delay = if self.test_mode { self.cfg.test_mode.attack_delay_sec } else { self.cfg.attack_delay_sec };
        if self.timer < delay {
            return false;
        }
        if player_near {
            let (size, brutes) = match kind {
                NightKind::Probe => (self.cfg.probe_size, 0),
                NightKind::Siege => (self.cfg.siege_size, self.cfg.siege_brutes),
            };
            let spawn_dist = if self.test_mode { self.cfg.test_mode.spawn_dist_m } else { self.cfg.spawn_dist_m };
            self.clear_attack();
            if kind == NightKind::Siege {
                let focus = self
                    .save
                    .learning
                    .next_focus
                    .unwrap_or_else(|| self.save.learning.pick_focus(&self.side_defences, &self.learn_cfg));
                self.active_focus = Some(focus);
                self.save.learning.next_focus = Some(focus);
                self.siege_hits = [0.0; 4];
                self.siege_undefended = [0.0; 4];
                self.recorded_this_siege = false;
            }
            self.attack = Some((kind, true));
            out.events.push(CampNightEvent::SpawnAttack { kind, size, brutes, spawn_dist });
            return false;
        }
        let wall_damage = if kind == NightKind::Siege && input.walls_level > 0 {
            away_siege_damage(input.wall_hp, input.wall_hp_max, self.cfg.away_siege_wall_damage_frac)
        } else {
            0.0
        };
        out.wall_damage += wall_damage;
        if kind == NightKind::Siege {
            if wall_damage > 0.0 {
                let focus = self
                    .save
                    .learning
                    .next_focus
                    .unwrap_or_else(|| self.save.learning.pick_focus(&self.side_defences, &self.learn_cfg));
                self.siege_hits[focus.index()] += wall_damage;
            }
            self.record_siege_outcome();
        }
        out.events.push(CampNightEvent::AwayResolved { kind, wall_damage });
        self.clear_attack();
        if kind == NightKind::Siege && input.walls_level > 0 && input.wall_hp - out.wall_damage <= 0.0 && !self.breach {
            self.set_breach(true);
            self.save.pending_yard = true;
            out.events.push(CampNightEvent::WallsBreached);
            return true;
        }
        false
    }

    fn step_started(
        &mut self,
        kind: NightKind,
        dt: f32,
        input: &CampNightInput<'_>,
        out: &mut CampNightOut,
        is_night: bool,
    ) {
        self.attackers.retain(|id| input.zombies.iter().any(|z| z.id == *id));
        let walls_up = input.walls_level > 0 && input.wall_hp > 0.0;
        // Test-run multiplier: siege and breach nights only (probes keep the real damage, see R58-09)
        let mult = match (self.test_mode, kind) {
            (false, _) => 1.0,
            (true, NightKind::Siege) => self.cfg.test_mode.wall_damage_mult,
            (true, NightKind::Probe) => self.cfg.test_mode.probe_wall_damage_mult,
        };
        let once = self.cfg.probe_bangs_once && kind == NightKind::Probe;
        let mut bangers = 0usize;
        let mut started: Vec<u64> = Vec::new();
        let mut finished: Vec<u64> = Vec::new();

        for &id in &self.attackers {
            let Some(z): Option<&NightZombie<'_>> = input.zombies.iter().find(|z| z.id == id) else { continue };
            if once && self.banged.contains(&id) {
                // The one bang is running (or just ended): damage only, never ordered again.
                if walls_up {
                    out.wall_damage += bang_wall_damage(&self.cfg, input, z, dt, mult, &mut bangers);
                }
                if !z.banging {
                    finished.push(id);
                }
                continue;
            }
            if !walls_up {
                out.orders.push((id, AttackerOrder::EnterYard(input.camp_center)));
                continue;
            }
            let spot = wall_attack_spot(input.camp_center, input.camp_yaw, input.wall_radius, z.position, self.cfg.attack_spot_out_m);
            out.orders.push((id, AttackerOrder::BangAt(spot)));
            let dmg = bang_wall_damage(&self.cfg, input, z, dt, mult, &mut bangers);
            out.wall_damage += dmg;
            if kind == NightKind::Siege && dmg > 0.0 {
                let local = to_local(input.camp_center, input.camp_yaw, z.position);
                let side = SiegeSide::from_local(local.x, local.y);
                self.siege_hits[side.index()] += dmg;
            }
            if once && z.banging {
                started.push(id);
            }
        }
        if kind == NightKind::Siege && dt > 0.0 {
            let max_def = self.side_defences.iter().copied().fold(0.0_f32, f32::max);
            for i in 0..4 {
                self.siege_undefended[i] += (max_def - self.side_defences[i]).max(0.0) * dt;
            }
        }
        self.banged.extend(started);
        self.attackers.retain(|id| !finished.contains(id));

        if (self.spawned && self.attackers.is_empty()) || !is_night {
            if kind == NightKind::Siege {
                self.record_siege_outcome();
            }
            out.events.push(CampNightEvent::AttackOver { kind });
            self.clear_attack();
        }
    }

    fn update_outputs(&mut self, warning: bool, hours_left: f32, input: &CampNightInput<'_>, dmg: f32) {
        let attack_started = match self.attack { Some((k, true)) => Some(k), _ => None };
        self.anchor = (attack_started.is_some() || self.breach).then(|| {
            guard_anchor_point(input.camp_center, input.camp_yaw, input.wall_radius, self.cfg.guard_post_inset_m)
        });
        self.smoke = warning || matches!(attack_started, Some(NightKind::Siege));
        let effective_hp = (input.wall_hp - dmg).max(0.0);
        self.hud = build_hud(self.breach, attack_started, warning, hours_left, effective_hp, input.wall_hp_max);
        self.map = build_map_warning(self.breach, attack_started, warning, hours_left);
    }

    fn record_siege_outcome(&mut self) {
        if self.recorded_this_siege {
            return;
        }
        self.recorded_this_siege = true;
        self.save.learning.record_siege(
            self.siege_hits,
            self.siege_undefended,
            &self.side_defences,
            &self.learn_cfg,
        );
    }

    fn clear_attack(&mut self) {
        self.attack = None;
        self.timer = 0.0;
        self.attackers.clear();
        self.banged.clear();
        self.spawned = false;
        self.active_focus = None;
    }

    fn set_breach(&mut self, breached: bool) {
        self.breach = breached;
        self.save.breached = breached;
    }

    pub fn to_save(&self) -> serde_json::Value {
        serde_json::to_value(&self.save).unwrap_or(serde_json::Value::Null)
    }

    /// Loads save state from JSON. Resets to defaults and returns `false` on bad data.
    pub fn load_save(&mut self, v: &serde_json::Value) -> bool {
        self.clear_attack();
        self.warned = false;
        self.hud = None;
        self.map = None;
        self.smoke = false;
        self.anchor = None;
        match serde_json::from_value::<CampNightsSave>(v.clone()) {
            Ok(save) => {
                self.save = save;
                let breached = self.save.breached || self.save.pending_yard;
                self.set_breach(breached);
                true
            }
            Err(_) => {
                self.save = CampNightsSave::default();
                self.breach = false;
                false
            }
        }
    }
}
