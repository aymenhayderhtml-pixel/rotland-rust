//! The camp-nights tick, attack stepping, outcomes and save/load.

use glam::Vec2;

use super::super::learning::SiegeSide;
use super::super::messages::{build_hud, build_map_warning};
use super::super::rules::{
    away_siege_damage, bang_wall_damage, first_siege_day, guard_anchor_point, hours_until_siege,
    inside_ring, is_night_hour, night_day, to_local, wall_attack_spot,
};
use super::super::state::{
    AttackerOrder, CampNightEvent, CampNightInput, CampNightOut, CampNightsSave, NightKind,
    NightZombie,
};
use super::CampNights;

impl CampNights {
    /// Advances the camp-nights simulation by `input.dt` seconds.
    pub fn tick(&mut self, input: CampNightInput<'_>) -> CampNightOut {
        let mut out = CampNightOut::default();
        let dt = input.dt.max(0.0);
        let nd = night_day(input.day, input.hour);
        let is_night = is_night_hour(input.hour);
        let player_near = Vec2::new(input.player.x - input.camp_center.x, input.player.z - input.camp_center.z)
            .length()
            <= self.cfg.near_camp_m;

        // V10-W3: the Blood Moon rides on the camp-night rhythm (every 7th night).
        out.events.extend(self.tick_blood_moon(&input));
        let blood_assault = self.blood.active() && player_near;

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
            let scheduled = nd >= self.save.next_siege_day;
            if scheduled {
                self.save.next_siege_day += self.cfg.siege_every_nights.max(1);
            }
            // A Blood Moon night is a siege with more waves when the player is at the camp.
            let kind = if blood_assault || scheduled {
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
            // V10-W3: on a Blood Moon the wave plan (specials, heat, awake cap) replaces the
            // plain siege size; the wall/breach flow below stays the same siege attack.
            let blood = self.begin_blood_wave(input.day, input.zombies.len());
            let (kind, size, brutes, specials) = match blood {
                Some(plan) => (NightKind::Siege, plan.size, 0, plan.specials),
                None => match kind {
                    NightKind::Probe => (NightKind::Probe, self.cfg.probe_size, 0, 0),
                    NightKind::Siege => (NightKind::Siege, self.cfg.siege_size, self.cfg.siege_brutes, 0),
                },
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
            match blood {
                Some(plan) => out.events.push(CampNightEvent::BloodWave {
                    wave: plan.wave,
                    size,
                    specials,
                    spawn_dist,
                }),
                None => out.events.push(CampNightEvent::SpawnAttack { kind, size, brutes, spawn_dist }),
            }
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

        // V10-W3: keep the Blood Moon wave fed under the awake cap.
        if self.blood.active()
            && let Some((size, specials)) = self.reinforce_blood_wave(input.zombies.len())
        {
            let spawn_dist = if self.test_mode { self.cfg.test_mode.spawn_dist_m } else { self.cfg.spawn_dist_m };
            out.events.push(CampNightEvent::BloodWave {
                wave: self.blood_wave(),
                size,
                specials,
                spawn_dist,
            });
            self.spawned = false;
        }

        if (self.spawned && self.attackers.is_empty() && self.blood_wave_cleared()) || !is_night {
            if is_night && self.blood_wants_next_wave() {
                // The next Blood Moon wave spawns through `step_pending` after a short pause.
                self.attack = Some((NightKind::Siege, false));
                self.timer = 0.0;
                self.spawned = false;
                return;
            }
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
        self.merge_blood_hud();
        if self.blood.active() {
            self.map = Some("Blood Moon!".to_string());
        }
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
