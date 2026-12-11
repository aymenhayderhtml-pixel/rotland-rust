//! Camp life director coordinating residents, chats, and guards (port of scripts/Settlement/CampLifeDirector.cs).

use std::path::Path;
use glam::Vec3;
use world::{CampLayoutConfigData, DotnetRandom, SettlementConfig, SettlementConfigData, SettlementSite};

use crate::camp::chat::CampChat;
use crate::camp::config::{CampLifeConfig, CampLifeData};
use crate::camp::guard::SettlementGuard;
use crate::camp::guard_posts::{is_tower_guard_id, tower_guard_positions, TOWER_GUARD_PREFIX};
use crate::camp::math::CampMath;
use crate::camp::npc::SettlementNpc;
use crate::camp::planner::CampPlanner;
use crate::camp::resident::{CampResident, ResidentOutput};
use crate::camp::types::{CampClock, CampEvent, CampJob, CampNext, CampState};
use crate::camp_jobs::CampJobsState;

// godot: Player/PlayerInteractor.cs:16
const INTERACT_RANGE_M: f32 = 2.5;
// godot: Player/PlayerInteractor.cs:18
const INTERACT_HALF_CONE_DEG: f32 = 35.0;

/// Runs the camp's living residents, marker NPCs, and guards (Godot: CampLifeDirector.cs).
pub struct CampLifeDirector {
    pub site: SettlementSite,
    pub data: CampLifeData,
    pub planner: CampPlanner,
    pub rng: DotnetRandom,
    pub residents: Vec<CampResident>,
    pub fixed_npcs: Vec<SettlementNpc>,
    pub guards: Vec<SettlementGuard>,
    pub chats: Vec<CampChat>,
    /// V10 B6: jobs the player gave the camp members (Workers tab).
    pub jobs: CampJobsState,
    /// V10 N3: camp member morale roster (keyed by resident id) and its tuning (None = off).
    pub morale: crate::morale::CampMorale,
    pub morale_cfg: Option<crate::morale::MoraleConfig>,
    pub morale_day: i32,
    pub morale_attacked: bool,
    pub manual_only: bool,
    pub day: i32,
    last_hour: f32,
}

impl CampLifeDirector {
    pub const GROUP_NAME: &'static str = "camp_life";

    pub fn new(site: SettlementSite, data: CampLifeData, cfg: &SettlementConfigData) -> Self {
        // godot: Settlement/CampLifeDirector.cs:49
        let rng_seed = CampMath::hash(&site.id, 7) as i32;
        let rng = DotnetRandom::new(rng_seed);
        let planner = CampPlanner::new(&site, &data);
        let fixed_npcs = SettlementNpc::default_settlement_npcs(&site, cfg);

        let mut guards = Vec::new();
        for npc in &fixed_npcs {
            if npc.role == "guard" {
                guards.push(SettlementGuard::new(&npc.id, npc.position, npc.yaw, cfg));
            }
        }

        let mut director = Self {
            site,
            data,
            planner,
            rng,
            residents: Vec::new(),
            fixed_npcs,
            guards,
            chats: Vec::new(),
            jobs: CampJobsState::from_repo(),
            morale: crate::morale::CampMorale::default(),
            morale_cfg: crate::morale::load_morale_config(),
            morale_day: -1,
            morale_attacked: false,
            manual_only: false,
            day: 1,
            // godot: Settlement/CampLifeDirector.cs:196
            last_hour: 12.0,
        };
        director.spawn();
        director
    }

    /// Loads configs from data/ directory and creates the director.
    pub fn from_data_dir(site: SettlementSite, data_dir: impl AsRef<Path>) -> Result<Self, String> {
        let dir = data_dir.as_ref();
        let camp_life_path = dir.join("camp_life.json");
        let settlements_path = dir.join("settlements.json");
        let data = CampLifeConfig::load_from_file(&camp_life_path)
            .map_err(|e| format!("{}: {e}", camp_life_path.display()))?;
        let cfg = SettlementConfig::load_from_file(&settlements_path)
            .map_err(|e| format!("{}: {e}", settlements_path.display()))?;
        Ok(Self::new(site, data, &cfg))
    }

    pub fn residents(&self) -> &[CampResident] { &self.residents }
    pub fn fixed_npcs(&self) -> &[SettlementNpc] { &self.fixed_npcs }
    pub fn guards(&self) -> &[SettlementGuard] { &self.guards }
    pub fn chats(&self) -> &[CampChat] { &self.chats }

    /// Number of residents currently in the given state.
    // Godot: CampLifeDirector.cs CountIn
    pub fn count_in(&self, state: CampState) -> usize {
        self.residents.iter().filter(|r| r.state == state).count()
    }

    /// Simulates camp life for a given duration in seconds with fixed step.
    // Godot: CampLifeDirector.cs Simulate
    pub fn simulate(&mut self, seconds: f32, step: f32, game_hour: f32) {
        let mut t = 0.0;
        while t < seconds {
            self.tick(step, game_hour, None);
            t += step;
        }
    }

    /// Ticks the camp and returns the render state of all residents for this frame.
    pub fn update(&mut self, dt: f32, game_hour: f32, player_pos: Option<Vec3>) -> Vec<ResidentOutput> {
        self.update_with_nav(dt, game_hour, player_pos, None, None)
    }

    /// Ticks the camp with optional navmesh pathing for blocked residents.
    pub fn update_with_nav(
        &mut self,
        dt: f32,
        game_hour: f32,
        player_pos: Option<Vec3>,
        nav: Option<&dyn game_core::nav::NavQuery>,
        physics: Option<&physics::PhysicsWorld>,
    ) -> Vec<ResidentOutput> {
        if !self.manual_only {
            self.tick_with_nav(dt, game_hour, player_pos, nav, physics);
        }
        self.resident_outputs(player_pos)
    }

    /// Collects active navmesh polylines of detouring camp residents for F1 display.
    pub fn active_nav_paths(&self, out: &mut Vec<Vec<Vec3>>) {
        for r in &self.residents {
            if r.visible
                && let Some(poly) = r.nav_path.active_polyline(r.position)
            {
                out.push(poly);
            }
        }
    }

    /// Advances camp residents, chats, and guards by dt seconds.
    // Godot: CampLifeDirector.cs Tick
    pub fn tick(&mut self, dt: f32, game_hour: f32, player_pos: Option<Vec3>) {
        self.tick_with_nav(dt, game_hour, player_pos, None, None);
    }

    /// Advances camp residents, chats, and guards with optional navmesh pathing.
    pub fn tick_with_nav(
        &mut self,
        dt: f32,
        game_hour: f32,
        player_pos: Option<Vec3>,
        nav: Option<&dyn game_core::nav::NavQuery>,
        physics: Option<&physics::PhysicsWorld>,
    ) {
        // new: DECISIONS 2026-12-07 (v2.0.1 audit: half-day wrap threshold for day increment)
        if game_hour < self.last_hour && (self.last_hour - game_hour) > 12.0 {
            self.day += 1;
        }
        self.last_hour = game_hour;

        // new: DECISIONS 2026-12-07 (v2.0.1 audit: camp resident sleep hours 20:00-05:00)
        let night = game_hour >= 20.0 || game_hour < 5.0;
        let clock = CampClock::from_hour(game_hour, night, self.day, self.data.fire_hour_from, self.data.fire_hour_to);

        let resident_count = self.residents.len();
        for r_idx in 0..resident_count {
            let r_pos = self.residents[r_idx].position;
            let dist = player_pos.map(|p| CampMath::flat(p, r_pos)).unwrap_or(0.0);
            if player_pos.is_some() && dist > self.data.far_range {
                continue;
            }

            self.residents[r_idx].bubble.tick(dt);

            if self.residents[r_idx].state == CampState::Hidden {
                if !clock.night {
                    self.planner.wake_up(r_idx, &mut self.residents, &self.data, &mut self.rng);
                }
                continue;
            }

            if let Some(p_pos) = player_pos
                && dist <= self.data.greet_range
                && !self.residents[r_idx].is_greeting()
                && self.residents[r_idx].last_greet_day != clock.day
            {
                self.residents[r_idx].last_greet_day = clock.day;
                self.residents[r_idx].greet(p_pos, self.data.greet_seconds);
            }

            match self.residents[r_idx].update_with_nav(dt, nav, physics) {
                CampEvent::Arrived => self.planner.arrive(r_idx, &mut self.residents, &self.data, &mut self.rng),
                CampEvent::TimerDone => self.planner.timer_done(r_idx, &mut self.residents, &mut self.chats, clock, &self.data, &mut self.rng),
                CampEvent::None => {}
            }
        }

        let mut ended_chat_ids = Vec::new();
        for chat in &mut self.chats {
            if chat.tick(dt, &mut self.residents, &self.data, &mut self.rng) {
                ended_chat_ids.push(chat.id);
            }
        }
        for chat_id in ended_chat_ids {
            if let Some(pos) = self.chats.iter().position(|c| c.id == chat_id) {
                let chat = self.chats.remove(pos);
                self.planner.end_chat(&chat, &mut self.residents, &self.data, &mut self.rng);
            }
        }

        // V10 B6: workers with a camp job go to their spot and work there.
        self.sync_jobs(clock.night);
    }

    /// V10 B6: camp job workers walk to their job spot and hold the work pose.
    fn sync_jobs(&mut self, night: bool) {
        if night {
            return;
        }
        for index in 0..self.residents.len() {
            let Some(job) = self.jobs.job_of(index) else {
                continue;
            };
            // A member with a camp job leaves the old woodcutter/carrier routine.
            self.residents[index].job = CampJob::None;
            if self.residents[index].is_greeting() {
                continue;
            }
            let spot = self.jobs.spot(job, self.planner.site_center, self.planner.site_yaw);
            if self.residents[index].state == CampState::Fire {
                self.planner.free_seat(index, &mut self.residents);
            }
            let resident = &mut self.residents[index];
            match resident.state {
                CampState::Work => {
                    resident.face_world(spot);
                    resident.animation = job.pose().to_string();
                }
                CampState::Idle | CampState::Fire => {
                    if CampMath::flat(resident.position, spot) <= 1.0 {
                        resident.stand(CampState::Work, 3.0, Some(job.pose().to_string()), Some(spot));
                    } else {
                        resident.walk(spot, CampNext::Work, Some(job.pose().to_string()));
                    }
                }
                _ => {}
            }
        }
    }

    /// Produces frame output for each resident so Claude can draw them with the humanoid animator.
    pub fn resident_outputs(&self, player_pos: Option<Vec3>) -> Vec<ResidentOutput> {
        self.residents
            .iter()
            .map(|r| {
                let near = player_pos.map(|p| CampMath::flat(p, r.position) <= self.data.bubble_range).unwrap_or(true);
                r.render_output(near)
            })
            .collect()
    }

    /// Finds the nearest interactable NPC or board in front of the player (Godot: Range = 2.5m, HalfCone = 35°).
    pub fn nearest_interactable(&self, player_pos: Vec3, facing: Vec3) -> Option<(String, String, String)> {
        let forward = Vec3::new(facing.x, 0.0, facing.z);
        let forward_len2 = forward.length_squared();
        if forward_len2 < 0.0001 {
            return None;
        }
        let forward = forward / forward_len2.sqrt();
        let range2 = INTERACT_RANGE_M * INTERACT_RANGE_M;

        let mut best: Option<(String, String, String)> = None;
        let mut best_angle = f32::MAX;

        for npc in &self.fixed_npcs {
            if npc.can_interact() {
                check_interactable(npc.position, &npc.id, &npc.role, &npc.prompt, player_pos, forward, range2, INTERACT_HALF_CONE_DEG, &mut best, &mut best_angle);
            }
        }
        for r in &self.residents {
            if r.can_interact() {
                let prompt = format!("[E] Talk to {}", r.role);
                check_interactable(r.position, &r.id, &r.role, &prompt, player_pos, forward, range2, INTERACT_HALF_CONE_DEG, &mut best, &mut best_angle);
            }
        }
        best
    }

    /// Sets the guard towers for a guard level: one tower guard per tower of that level.
    /// Returns true only when the tower guard list (ids or positions) changed.
    // new: DECISIONS 2026-12-04 (guard count = ground guards + one per guard tower)
    pub fn set_guard_level(
        &mut self,
        guards_level: u8,
        layout: &CampLayoutConfigData,
        cfg: &SettlementConfigData,
        wood_y: f32,
        metal_y: f32,
    ) -> bool {
        let posts = tower_guard_positions(&self.site, layout, guards_level, wood_y, metal_y);
        let current: Vec<(String, Vec3)> = self
            .fixed_npcs
            .iter()
            .filter(|n| is_tower_guard_id(&n.id))
            .map(|n| (n.id.clone(), n.position))
            .collect();
        let wanted: Vec<(String, Vec3)> = posts
            .iter()
            .enumerate()
            .map(|(i, (pos, _))| (format!("{TOWER_GUARD_PREFIX}{}", i + 1), *pos))
            .collect();
        if current == wanted {
            return false;
        }

        let model = cfg.npc_models.get("npc_guard").cloned().unwrap_or_else(|| "npc_guard".to_string());
        self.fixed_npcs.retain(|n| !is_tower_guard_id(&n.id));
        self.guards.retain(|g| !is_tower_guard_id(&g.id));
        for ((id, pos), (_, yaw)) in wanted.into_iter().zip(posts) {
            self.fixed_npcs.push(SettlementNpc::tower_guard(id.clone(), pos, yaw, model.clone()));
            self.guards.push(SettlementGuard::new(id, pos, yaw, cfg));
        }
        true
    }

    fn spawn(&mut self) {
        let mut models = Vec::with_capacity(self.data.resident_count);
        for i in 0..self.data.resident_count {
            models.push(if i % 2 == 0 { "npc_villager" } else { "npc_survivor" });
        }
        self.shuffle(&mut models);

        let mut spots = Vec::with_capacity(self.data.wander_points.len());
        for p in &self.data.wander_points {
            spots.push(self.planner.world_point(*p));
        }
        self.shuffle(&mut spots);

        for i in 0..self.data.resident_count {
            let model = models[i];
            let role = if model == "npc_villager" { "villager" } else { "survivor" };
            let pos = if i < spots.len() { spots[i] } else { self.site.center };
            let yaw = CampMath::yaw_toward(pos, self.site.center);
            let id = format!("camp_resident_{}", i + 1);

            let tempo = if role == "survivor" {
                let h = CampMath::hash(&id, 2);
                SettlementNpc::MIN_SURVIVOR_TEMPO + (SettlementNpc::MAX_SURVIVOR_TEMPO - SettlementNpc::MIN_SURVIVOR_TEMPO) * CampMath::unit(h)
            } else {
                1.0
            };

            let mut resident = CampResident::new(i, id, role, model, pos, yaw, self.data.walk_speed, tempo);
            resident.job = match i {
                0 => CampJob::Woodcutter,
                1 => CampJob::Carrier,
                _ => CampJob::None,
            };

            let initial_idle = CampMath::range(&mut self.rng, 0.0, self.data.idle_max_seconds);
            resident.stand(CampState::Idle, initial_idle, None, None);
            self.residents.push(resident);
        }
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.rng.next(i as i32 + 1) as usize;
            items.swap(i, j);
        }
    }
}

#[allow(clippy::too_many_arguments)] // mirrors Godot's helper; a struct would only rename the list
fn check_interactable(
    pos: Vec3,
    id: &str,
    role: &str,
    prompt: &str,
    player_pos: Vec3,
    forward: Vec3,
    range2: f32,
    half_cone_deg: f32,
    best: &mut Option<(String, String, String)>,
    best_angle: &mut f32,
) {
    let to_target = pos - player_pos;
    if to_target.length_squared() > range2 {
        return;
    }
    let flat_to = Vec3::new(to_target.x, 0.0, to_target.z);
    if flat_to.dot(forward) < 0.0 {
        return;
    }
    let flat_len2 = flat_to.length_squared();
    let angle = if flat_len2 < 0.0001 {
        0.0
    } else {
        let cos_angle = (flat_to.dot(forward) / flat_len2.sqrt()).clamp(-1.0, 1.0);
        cos_angle.acos().to_degrees()
    };
    if angle <= half_cone_deg && angle < *best_angle {
        *best_angle = angle;
        *best = Some((id.to_string(), role.to_string(), prompt.to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interact_cone_uses_config_angle() {
        // Target 2 m away at 30 deg off forward (-Z).
        let rad = 30.0_f32.to_radians();
        let target = Vec3::new(2.0 * rad.sin(), 0.0, -2.0 * rad.cos());
        let forward = Vec3::NEG_Z;
        let range2 = INTERACT_RANGE_M * INTERACT_RANGE_M;

        let mut best_wide = None;
        let mut angle_wide = f32::MAX;
        check_interactable(target, "npc_1", "trader", "[E] Trade", Vec3::ZERO, forward, range2, INTERACT_HALF_CONE_DEG, &mut best_wide, &mut angle_wide);
        assert!(best_wide.is_some(), "30 deg target should fit inside 35 deg half-cone");

        let mut best_narrow = None;
        let mut angle_narrow = f32::MAX;
        check_interactable(target, "npc_1", "trader", "[E] Trade", Vec3::ZERO, forward, range2, 20.0, &mut best_narrow, &mut angle_narrow);
        assert!(best_narrow.is_none(), "30 deg target should be rejected by 20 deg half-cone");
    }
}
