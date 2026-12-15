//! Who works which job and what each game hour of work produces.

use glam::Vec3;
use game_core::items::Inventory;

use super::config::{CampJobsConfigData, JobDef};
use super::job::JobKind;

/// What one game hour of camp work produced.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CampJobEffects {
    /// Guards on duty this hour.
    pub guards: u32,
    /// Farm yield added this hour.
    pub farm_bonus: f32,
    /// Ore carried from storage to the furnace.
    pub ore_hauled: u32,
    /// Ore the smelters used.
    pub ore_smelted: u32,
    /// Ingots put in storage.
    pub ingots: u32,
    /// Wall HP repaired.
    pub wall_healed: f32,
}

/// Job assignments of the camp members and the pools their work fills (V10 B6).
#[derive(Clone, Debug)]
pub struct CampJobsState {
    pub(super) config: CampJobsConfigData,
    /// Job per resident index; `None` = no job.
    pub(super) assignments: Vec<Option<JobKind>>,
    /// Last whole game hour that was paid out (day * 24 + hour).
    pub(super) last_hour: Option<i64>,
    /// Ore the haulers brought to the furnace and the smelters have not used yet.
    pub(super) furnace_ore: u32,
    /// Ore carried over until it makes a full ingot.
    pub(super) smelt_remainder: u32,
    pub(super) farm_bonus: f32,
    pub(super) repair_total: f32,
    pub(super) guard_hours: u32,
    pub(super) ingots_total: u32,
}

impl CampJobsState {
    /// Item the smelters turn into ingots.
    pub const ORE_ITEM: &str = "iron_ore";
    /// Item the smelters make.
    pub const INGOT_ITEM: &str = "iron_ingot";

    pub fn new(config: CampJobsConfigData) -> Self {
        Self {
            config,
            assignments: Vec::new(),
            last_hour: None,
            furnace_ore: 0,
            smelt_remainder: 0,
            farm_bonus: 0.0,
            repair_total: 0.0,
            guard_hours: 0,
            ingots_total: 0,
        }
    }

    /// Loads `data/camp_jobs.json`, falling back to the built-in numbers when it fails.
    pub fn from_repo() -> Self {
        Self::new(CampJobsConfigData::from_repo().unwrap_or_default())
    }

    pub fn config(&self) -> &CampJobsConfigData {
        &self.config
    }

    /// The job's entry from the data file (or the built-in fallback).
    pub fn job_def(&self, kind: JobKind) -> JobDef {
        self.config.job(kind)
    }

    /// How many camp members do this job.
    pub fn worker_count(&self, kind: JobKind) -> u32 {
        self.assignments
            .iter()
            .filter(|assigned| **assigned == Some(kind))
            .count() as u32
    }

    /// The job of one camp member, by resident index.
    pub fn job_of(&self, worker: usize) -> Option<JobKind> {
        self.assignments.get(worker).copied().flatten()
    }

    /// Gives a camp member a job (`None` clears it). Fails when the job is full.
    pub fn assign(&mut self, worker: usize, job: Option<JobKind>) -> Result<(), String> {
        if let Some(kind) = job {
            let max = self.job_def(kind).max_workers;
            let already_here = usize::from(self.job_of(worker) == Some(kind));
            if self.worker_count(kind) as usize - already_here >= max {
                return Err(format!("{} already has {} workers", kind.name(), max));
            }
        }
        if self.assignments.len() <= worker {
            self.assignments.resize(worker + 1, None);
        }
        self.assignments[worker] = job;
        Ok(())
    }

    /// Where a worker of this job stands, in world space (camp local rotated by the camp yaw).
    pub fn spot(&self, kind: JobKind, center: Vec3, yaw: f32) -> Vec3 {
        let [x, z] = self.job_def(kind).spot;
        let (sin, cos) = yaw.sin_cos();
        center + Vec3::new(cos * x + sin * z, 0.0, -sin * x + cos * z)
    }

    /// Pays out one game hour of work. Returns `None` when this hour was already paid.
    /// Haulers carry ore out of `storage`, smelters add ingots back, repairers heal `wall_hp`.
    pub fn tick_hour(
        &mut self,
        hour_index: i64,
        storage: &mut Inventory,
        wall_hp: &mut f32,
        wall_max: f32,
    ) -> Option<CampJobEffects> {
        self.tick_hour_scaled(hour_index, storage, wall_hp, wall_max, &[])
    }

    /// Same as `tick_hour`, but each worker's output is scaled by their morale work speed
    /// (`speeds` by resident index, missing = 1.0) (V10 P3 RG).
    pub fn tick_hour_scaled(
        &mut self,
        hour_index: i64,
        storage: &mut Inventory,
        wall_hp: &mut f32,
        wall_max: f32,
        speeds: &[f32],
    ) -> Option<CampJobEffects> {
        if self.last_hour == Some(hour_index) {
            return None;
        }
        self.last_hour = Some(hour_index);
        let mut fx = CampJobEffects::default();

        // Effective workers: one per worker, times their morale work speed.
        let effective = |assignments: &[Option<JobKind>], kind: JobKind| -> f32 {
            assignments
                .iter()
                .enumerate()
                .filter(|(_, a)| **a == Some(kind))
                .map(|(i, _)| speeds.get(i).copied().unwrap_or(1.0))
                .sum()
        };
        let guards = effective(&self.assignments, JobKind::Guard);
        let farmers = effective(&self.assignments, JobKind::Farm);
        let haulers = effective(&self.assignments, JobKind::Haul);
        let smelters = effective(&self.assignments, JobKind::Smelt);
        let repairers = effective(&self.assignments, JobKind::Repair);

        self.guard_hours += guards.round() as u32;
        fx.guards = guards.round() as u32;

        let farm = farmers * self.config.farm_yield_per_hour;
        self.farm_bonus += farm;
        fx.farm_bonus = farm;

        let carried = take_item(storage, Self::ORE_ITEM, (haulers * self.config.haul_ore_per_hour as f32) as u32);
        self.furnace_ore += carried;
        fx.ore_hauled = carried;

        let used = self.furnace_ore.min((smelters * self.config.smelt_ore_per_hour as f32) as u32);
        self.furnace_ore -= used;
        fx.ore_smelted = used;
        self.smelt_remainder += used;
        let per_ingot = self.config.ore_per_ingot.max(1);
        let made = self.smelt_remainder / per_ingot;
        self.smelt_remainder %= per_ingot;
        if made > 0 {
            let kept = made - storage.add(Self::INGOT_ITEM, made);
            self.ingots_total += kept;
            fx.ingots = kept;
        }

        let wanted = repairers * self.config.repair_hp_per_hour;
        if wanted > 0.0 && wall_max > 0.0 {
            let missing = (wall_max - *wall_hp).max(0.0);
            let healed = wanted.min(missing);
            *wall_hp += healed;
            self.repair_total += healed;
            fx.wall_healed = healed;
        }

        Some(fx)
    }

    /// Farm yield the camp farmers have raised so far.
    pub fn farm_bonus(&self) -> f32 {
        self.farm_bonus
    }

    /// Wall HP the camp repairers have healed so far.
    pub fn repair_total(&self) -> f32 {
        self.repair_total
    }

    /// Guard-hours worked so far.
    pub fn guard_hours(&self) -> u32 {
        self.guard_hours
    }

    /// Ingots the smelters have made so far.
    pub fn ingots_total(&self) -> u32 {
        self.ingots_total
    }

    /// Ore waiting at the furnace.
    pub fn furnace_ore(&self) -> u32 {
        self.furnace_ore
    }
}

/// Takes up to `want` of an item out of an inventory and returns how many moved.
fn take_item(storage: &mut Inventory, id: &str, want: u32) -> u32 {
    let take = storage.count(id).min(want);
    if take > 0 {
        storage.remove(id, take);
    }
    take
}
