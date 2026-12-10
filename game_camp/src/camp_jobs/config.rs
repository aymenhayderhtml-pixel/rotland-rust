//! Job list and work rates, read from `data/camp_jobs.json`.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use super::job::JobKind;

/// One assignable job in the Workers list.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct JobDef {
    /// Name shown in the panel.
    pub name: String,
    /// One line about what the job does (shown on hover).
    pub desc: String,
    /// Where the worker stands, in camp-local metres `[x, z]`.
    pub spot: [f32; 2],
    /// Most camp members that can do this job at once.
    pub max_workers: usize,
}

impl JobDef {
    /// The built-in entry for a job the data file does not name.
    pub fn fallback(kind: JobKind) -> Self {
        Self {
            name: kind.name().to_string(),
            desc: String::new(),
            spot: kind.fallback_spot(),
            max_workers: 2, // data: camp_jobs.json jobs.*.maxWorkers
        }
    }
}

impl Default for JobDef {
    fn default() -> Self {
        Self {
            name: String::new(),
            desc: String::new(),
            spot: [0.0, 0.0],
            max_workers: 2, // data: camp_jobs.json jobs.*.maxWorkers
        }
    }
}

/// Shape of `data/camp_jobs.json`: the work rates and the five job entries.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CampJobsConfigData {
    /// Ore one smelter uses per game hour.
    pub smelt_ore_per_hour: u32,
    /// Ore needed for one ingot.
    pub ore_per_ingot: u32,
    /// Farm yield added per farmer per game hour.
    pub farm_yield_per_hour: f32,
    /// Wall HP repaired per repairer per game hour.
    pub repair_hp_per_hour: f32,
    /// Ore a hauler carries from storage to the furnace per game hour.
    pub haul_ore_per_hour: u32,
    /// Defence points a guard adds per game hour.
    pub guard_defense_per_hour: f32,
    /// Extra crop growth per farmer (0.25 = +25% growth for each farmer).
    pub farm_growth_per_worker: f32,
    /// The jobs by id ("guard", "farm", "smelt", "repair", "haul").
    pub jobs: BTreeMap<String, JobDef>,
}

impl Default for CampJobsConfigData {
    fn default() -> Self {
        Self {
            smelt_ore_per_hour: 2,  // data: camp_jobs.json smeltOrePerHour
            ore_per_ingot: 3,       // data: camp_jobs.json orePerIngot
            farm_yield_per_hour: 0.5, // data: camp_jobs.json farmYieldPerHour
            repair_hp_per_hour: 15.0, // data: camp_jobs.json repairHpPerHour
            haul_ore_per_hour: 4,   // data: camp_jobs.json haulOrePerHour
            guard_defense_per_hour: 1.0, // data: camp_jobs.json guardDefensePerHour
            farm_growth_per_worker: 0.25, // data: camp_jobs.json farmGrowthPerWorker
            jobs: BTreeMap::new(),
        }
    }
}

impl CampJobsConfigData {
    /// Parses camp_jobs.json text. A file with no keys gives the defaults.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// Loads and checks `data/camp_jobs.json` from the repository root.
    pub fn from_repo() -> Result<Self, std::io::Error> {
        let path = paths::repo_path("data/camp_jobs.json");
        let text = std::fs::read_to_string(path)?;
        let data: Self = Self::from_json(&text)
            .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
        data.validate()
            .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
        Ok(data)
    }

    /// Reads and checks a camp_jobs.json at `path`.
    pub fn load(path: &Path) -> Result<Self, std::io::Error> {
        let text = std::fs::read_to_string(path)?;
        let data: Self = Self::from_json(&text)
            .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
        data.validate()
            .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
        Ok(data)
    }

    /// Checks the rates are positive and every job exists with a sane spot and cap.
    pub fn validate(&self) -> Result<(), String> {
        if self.smelt_ore_per_hour == 0
            || self.ore_per_ingot == 0
            || self.haul_ore_per_hour == 0
            || self.farm_yield_per_hour < 0.0
            || self.repair_hp_per_hour < 0.0
            || self.guard_defense_per_hour < 0.0
        {
            return Err("camp_jobs rates must be positive".into());
        }
        for kind in JobKind::ALL {
            let Some(job) = self.jobs.get(kind.id()) else {
                return Err(format!("camp_jobs is missing the job '{}'", kind.id()));
            };
            if job.max_workers == 0 {
                return Err(format!("camp_jobs job '{}' allows no workers", kind.id()));
            }
            // new: DECISIONS 2026-12-10 (job spots stay inside the camp wall radius)
            if job.spot[0].abs() > 24.0 || job.spot[1].abs() > 24.0 {
                return Err(format!("camp_jobs job '{}' spot is outside the camp", kind.id()));
            }
        }
        Ok(())
    }

    /// The job's entry, or a built-in fallback when the file does not name it.
    pub fn job(&self, kind: JobKind) -> JobDef {
        self.jobs
            .get(kind.id())
            .cloned()
            .unwrap_or_else(|| JobDef::fallback(kind))
    }
}
