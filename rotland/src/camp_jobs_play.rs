//! V10 B6: camp member jobs - the hourly work payout and the Workers panel wiring.

use game::camp_jobs::{JobKind, farm_growth_boost};
use rotland_ui::camp_ui::{CampJobChoice, CampJobWorker, CampJobsView};

use crate::app::state::{ActorsState, PlaySide};

/// Pays one game hour of camp jobs into the camp bank and the camp walls.
pub fn update(play: &mut PlaySide, actors: &mut ActorsState) {
    let hour_index = play.clock.day as i64 * 24 + play.hour.floor() as i64;
    let boost = farm_boost(actors);
    let Some(npcs) = actors.camp_npcs.as_mut() else {
        return;
    };
    let Some(play_state) = play.play.as_mut() else {
        return;
    };
    // V10 PG: farm workers speed up the camp crops every frame (a loaded save applies at once)
    play_state.camp.farm.set_worker_boost(boost);
    let wall_max = play_state.camp.effects().wall_hp_max;
    // V10 P3 RG: each worker's morale work speed scales their hourly payout
    // (dead, gone or downed: 0).
    let downed: Vec<String> = npcs.director.morale_downed().iter().map(|d| d.id.clone()).collect();
    let speeds: Vec<f32> = npcs
        .director
        .residents()
        .iter()
        .map(|r| if r.visible && !downed.contains(&r.id) { r.work_mult } else { 0.0 })
        .collect();
    let _ = npcs.director.jobs.tick_hour_scaled(
        hour_index,
        play_state.camp.bank.items_mut(),
        &mut play_state.camp.upgrades.wall_hp,
        wall_max,
        &speeds,
    );
}

/// The Workers panel snapshot from the camp director, or `None` before a camp exists.
pub fn view(actors: &ActorsState) -> Option<CampJobsView> {
    let npcs = actors.camp_npcs.as_ref()?;
    let jobs = &npcs.director.jobs;
    let workers = npcs
        .director
        .residents()
        .iter()
        .enumerate()
        .map(|(index, resident)| CampJobWorker {
            id: resident.id.clone(),
            name: format!("{} {}", title_case(&resident.role), index + 1),
            role: resident.role.clone(),
            job: jobs.job_of(index).map(|job| job.id().to_string()),
            morale: npcs.director.morale_line(&resident.id).unwrap_or_default(),
        })
        .collect();
    let choices = JobKind::ALL
        .into_iter()
        .map(|kind| {
            let def = jobs.job_def(kind);
            CampJobChoice {
                id: kind.id().to_string(),
                name: def.name,
                desc: def.desc,
                workers: jobs.worker_count(kind),
                max: def.max_workers as u32,
            }
        })
        .collect();
    Some(CampJobsView {
        workers,
        jobs: choices,
        furnace_ore: jobs.furnace_ore(),
        ingots: jobs.ingots_total(),
        farm_bonus: jobs.farm_bonus(),
        repair_total: jobs.repair_total(),
        guard_hours: jobs.guard_hours(),
    })
}

/// Gives or clears a camp member's job; returns the line for the panel status bar.
pub fn apply(worker: &str, job: Option<&str>, actors: &mut ActorsState) -> Option<String> {
    let npcs = actors.camp_npcs.as_mut()?;
    let index = npcs.director.residents().iter().position(|r| r.id == worker)?;
    let kind = match job {
        Some(id) => Some(JobKind::from_id(id)?),
        None => None,
    };
    Some(match npcs.director.jobs.assign(index, kind) {
        Ok(()) => match kind {
            Some(kind) => format!("{worker}: {}", kind.name()),
            None => format!("{worker}: no job"),
        },
        Err(reason) => reason,
    })
}

/// Crop growth multiplier from the camp farmers (1.0 with no camp or no farmers).
pub fn farm_boost(actors: &ActorsState) -> f32 {
    actors.camp_npcs.as_ref().map_or(1.0, |npcs| {
        let jobs = &npcs.director.jobs;
        farm_growth_boost(jobs.worker_count(JobKind::Farm), jobs.config().farm_growth_per_worker)
    })
}

/// The camp jobs as a save value, or `None` before a camp exists.
pub fn to_save(actors: &ActorsState) -> Option<serde_json::Value> {
    actors.camp_npcs.as_ref().map(|npcs| npcs.director.jobs.to_save())
}

/// "villager" -> "Villager".
fn title_case(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}
