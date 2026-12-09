//! Timer-based crafting queue of one workstation (V10-W3 B5).
//!
//! Jobs run one at a time in order. A finished job moves its outputs into a
//! `ready` buffer that the player collects with E.

use serde::{Deserialize, Serialize};

use super::config::{StationItem, StationRecipeDef};

/// One queued job with its own timer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueuedJob {
    pub recipe_id: String,
    pub name: String,
    pub inputs: Vec<StationItem>,
    pub outputs: Vec<StationItem>,
    pub seconds: f32,
    /// Seconds already spent on this job.
    #[serde(default)]
    pub elapsed: f32,
    #[serde(default)]
    pub xp_skill: String,
    #[serde(default)]
    pub xp: f32,
}

impl QueuedJob {
    /// A fresh job from a recipe definition.
    pub fn new(def: &StationRecipeDef) -> Self {
        Self {
            recipe_id: def.id.clone(),
            name: def.name.clone(),
            inputs: def.inputs.clone(),
            outputs: def.outputs.clone(),
            seconds: def.seconds,
            elapsed: 0.0,
            xp_skill: def.xp.as_ref().map(|x| x.skill.clone()).unwrap_or_default(),
            xp: def.xp.as_ref().map(|x| x.amount).unwrap_or(0.0),
        }
    }

    /// Seconds left on this job (never below 0).
    pub fn remaining(&self) -> f32 {
        (self.seconds - self.elapsed).max(0.0)
    }

    /// Share done from 0.0 to 1.0.
    pub fn progress(&self) -> f32 {
        if self.seconds <= 0.0 {
            1.0
        } else {
            (self.elapsed / self.seconds).clamp(0.0, 1.0)
        }
    }
}

/// A job that just finished, reported by [`StationQueue::tick`].
#[derive(Clone, Debug, PartialEq)]
pub struct FinishedJob {
    pub recipe_id: String,
    pub name: String,
    pub outputs: Vec<StationItem>,
    pub xp_skill: String,
    pub xp: f32,
}

/// Adds `count` of `id` into a list, merging with an existing line.
pub fn merge_item(list: &mut Vec<StationItem>, id: &str, count: u32) {
    if count == 0 {
        return;
    }
    if let Some(line) = list.iter_mut().find(|l| l.id == id) {
        line.count += count;
    } else {
        list.push(StationItem::new(id, count));
    }
}

/// Ordered jobs and the finished outputs waiting to be picked up.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StationQueue {
    #[serde(default)]
    jobs: Vec<QueuedJob>,
    /// Outputs of finished jobs, collected with E.
    #[serde(default)]
    ready: Vec<StationItem>,
}

impl StationQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn jobs(&self) -> &[QueuedJob] {
        &self.jobs
    }

    pub fn ready(&self) -> &[StationItem] {
        &self.ready
    }

    pub fn ready_mut(&mut self) -> &mut Vec<StationItem> {
        &mut self.ready
    }

    pub fn len(&self) -> usize {
        self.jobs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.jobs.is_empty()
    }

    /// The job running right now (the first in line).
    pub fn front(&self) -> Option<&QueuedJob> {
        self.jobs.first()
    }

    /// Adds a job at the back of the line.
    pub fn enqueue(&mut self, def: &StationRecipeDef) {
        self.jobs.push(QueuedJob::new(def));
    }

    /// Advances the front job by `dt` seconds. Returns every job that finished
    /// (a long dt can finish more than one) with its outputs moved to `ready`.
    pub fn tick(&mut self, dt: f32) -> Vec<FinishedJob> {
        let mut done = Vec::new();
        let mut left = dt.max(0.0);
        while let Some(front) = self.jobs.first() {
            let need = front.remaining();
            if left < need {
                if let Some(front) = self.jobs.first_mut() {
                    front.elapsed += left;
                }
                break;
            }
            left -= need;
            let job = self.jobs.remove(0);
            for out in &job.outputs {
                merge_item(&mut self.ready, &out.id, out.count);
            }
            done.push(FinishedJob {
                recipe_id: job.recipe_id,
                name: job.name,
                outputs: job.outputs,
                xp_skill: job.xp_skill,
                xp: job.xp,
            });
        }
        done
    }

    /// Takes all finished outputs out of the queue.
    pub fn take_ready(&mut self) -> Vec<StationItem> {
        std::mem::take(&mut self.ready)
    }

    /// Drops every job and finished output.
    pub fn clear(&mut self) {
        self.jobs.clear();
        self.ready.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recipe(id: &str, seconds: f32, out: &str, count: u32) -> StationRecipeDef {
        StationRecipeDef {
            id: id.to_string(),
            name: id.to_string(),
            inputs: vec![StationItem::new("coal", 1)],
            outputs: vec![StationItem::new(out, count)],
            seconds,
            xp: None,
        }
    }

    #[test]
    fn a_job_finishes_after_its_time() {
        let mut q = StationQueue::new();
        q.enqueue(&recipe("smelt", 10.0, "iron_ingot", 1));
        assert!(q.tick(4.0).is_empty());
        assert!((q.front().unwrap().progress() - 0.4).abs() < 1e-6);
        let done = q.tick(6.0);
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].outputs[0].id, "iron_ingot");
        assert!(q.is_empty());
        assert_eq!(q.ready(), &[StationItem::new("iron_ingot", 1)]);
    }

    #[test]
    fn jobs_run_in_order() {
        let mut q = StationQueue::new();
        q.enqueue(&recipe("first", 5.0, "a", 1));
        q.enqueue(&recipe("second", 5.0, "b", 1));
        let done = q.tick(5.0);
        assert_eq!(done[0].recipe_id, "first");
        let done = q.tick(5.0);
        assert_eq!(done[0].recipe_id, "second");
        assert_eq!(q.ready().len(), 2);
    }

    #[test]
    fn a_long_tick_finishes_several_jobs() {
        let mut q = StationQueue::new();
        q.enqueue(&recipe("a", 2.0, "a", 1));
        q.enqueue(&recipe("b", 2.0, "b", 1));
        q.enqueue(&recipe("c", 2.0, "c", 1));
        let done = q.tick(5.0);
        assert_eq!(done.len(), 2);
        assert_eq!(q.len(), 1);
        // The leftover second goes into the third job
        assert!((q.front().unwrap().elapsed - 1.0).abs() < 1e-6);
    }

    #[test]
    fn ready_outputs_merge() {
        let mut q = StationQueue::new();
        q.enqueue(&recipe("a", 1.0, "iron_ingot", 1));
        q.enqueue(&recipe("b", 1.0, "iron_ingot", 2));
        q.tick(5.0);
        assert_eq!(q.ready(), &[StationItem::new("iron_ingot", 3)]);
        assert_eq!(q.take_ready(), vec![StationItem::new("iron_ingot", 3)]);
        assert!(q.ready().is_empty());
    }

    #[test]
    fn a_zero_tick_does_nothing() {
        let mut q = StationQueue::new();
        q.enqueue(&recipe("a", 1.0, "a", 1));
        assert!(q.tick(0.0).is_empty());
        assert_eq!(q.front().unwrap().elapsed, 0.0);
    }

    #[test]
    fn save_round_trip_keeps_progress() {
        let mut q = StationQueue::new();
        q.enqueue(&recipe("a", 10.0, "a", 1));
        q.tick(3.0);
        let text = serde_json::to_string(&q).unwrap();
        let back: StationQueue = serde_json::from_str(&text).unwrap();
        assert_eq!(back, q);
    }
}
