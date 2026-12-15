//! A chasing zombie must move: one that stays within 0.5 m for 10 s is stuck. Tracked every frame.

use std::collections::HashMap;
use std::time::Instant;

use glam::Vec3;

use crate::app::state::ActorsState;
use crate::sweep::thresholds;

const WINDOW_S: f32 = 10.0;
const MOVED_MIN_M: f32 = 0.5;
const MAX_LINES: usize = 5;

/// Per zombie id: where it was when its window started, and when that was.
#[derive(Default)]
pub struct Tracker {
    seen: HashMap<u64, (Vec3, Instant)>,
}

impl Tracker {
    pub fn clear(&mut self) {
        self.seen.clear();
    }

    /// Called once per frame. Returns detail lines for stuck chasers (at most 5, one per stuck window).
    pub fn track(&mut self, actors: &ActorsState) -> Vec<String> {
        let Some(zombies) = actors.zombies.as_ref() else { return Vec::new() };
        let now = Instant::now();
        let mut lines = Vec::new();
        let mut next = HashMap::new();
        for z in zombies.list.iter().filter(|z| z.brain.is_chasing()) {
            let (from, since) = self.seen.get(&z.id).copied().unwrap_or((z.position, now));
            let moved = (z.position - from).length();
            let waited = now.duration_since(since).as_secs_f32();
            if !z.position.is_finite() || moved >= MOVED_MIN_M {
                next.insert(z.id, (z.position, now));
            } else if thresholds::stuck(moved, waited, WINDOW_S, MOVED_MIN_M) {
                if lines.len() < MAX_LINES {
                    lines.push(format!("zombie {} ({}) chasing but did not move for 10 s at {:.1},{:.1}", z.id, z.kind, z.position.x, z.position.z));
                }
                next.insert(z.id, (from, now));
            } else {
                next.insert(z.id, (from, since));
            }
        }
        self.seen = next;
        lines
    }
}
