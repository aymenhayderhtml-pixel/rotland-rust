//! Crowd spreading (R78 S-crowd): zombies near each other push apart instead of stacking.
//! Uses the `dodgy_2d` ORCA solver (MIT or Apache-2.0) for the sideways push only. Walls are NOT in this
//! solver: the body still moves through the physics mover, which stops it at walls.
//! Pure: positions in metres on the ground plane (x, z). Numbers: `data/zombies.json` behaviour `crowd*`.

use std::borrow::Cow;

use dodgy_2d::{Agent, AvoidanceOptions, Vec2};

/// Tuning for the crowd push (from data).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrowdConfig {
    /// Body radius of one zombie in metres.
    pub radius: f32,
    /// How far ahead (seconds) two zombies look for a collision.
    pub time_horizon: f32,
    /// Only zombies within this many metres take part; far ones are skipped (cheap).
    pub neighbour_range: f32,
    /// At most this many neighbours are considered (the closest ones).
    pub max_neighbours: usize,
    /// The fastest push a crowd can ask for (m/s); the ORCA result is capped at this.
    pub max_push: f32,
}

/// Sideways-corrected velocity for one zombie. `others` are the other zombies' ground positions. Each
/// neighbour is treated as standing still (its velocity is not known here), which is enough to keep
/// bodies apart. `dt` is the frame time: an overlap is resolved over one frame. Returns `preferred`
/// unchanged when no neighbour is in range.
pub fn spread_velocity(
    me: Vec2,
    preferred: Vec2,
    others: &[Vec2],
    cfg: &CrowdConfig,
    dt: f32,
) -> Vec2 {
    let mut near: Vec<(f32, Vec2)> = others
        .iter()
        .map(|&p| (p.distance(me), p))
        .filter(|(d, _)| *d > 1e-3 && *d <= cfg.neighbour_range)
        .collect();
    if near.is_empty() {
        return preferred;
    }
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(cfg.max_neighbours.max(1));

    let agent = Agent {
        position: me,
        velocity: preferred,
        radius: cfg.radius,
        avoidance_responsibility: 1.0,
    };
    let neighbours: Vec<Cow<'_, Agent>> = near
        .iter()
        .map(|&(_, p)| {
            Cow::Owned(Agent {
                position: p,
                velocity: Vec2::ZERO,
                radius: cfg.radius,
                avoidance_responsibility: 1.0,
            })
        })
        .collect();
    let options = AvoidanceOptions {
        obstacle_margin: 0.0,
        time_horizon: cfg.time_horizon,
        obstacle_time_horizon: cfg.time_horizon,
    };
    let max_speed = preferred.length().max(cfg.max_push);
    agent.compute_avoiding_velocity(&neighbours, &[], preferred, max_speed, dt.max(1e-3), &options)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CFG: CrowdConfig = CrowdConfig {
        radius: 0.35,
        time_horizon: 1.0,
        neighbour_range: 6.0,
        max_neighbours: 8,
        max_push: 1.2,
    };

    #[test]
    fn lone_zombie_keeps_its_preferred_velocity() {
        let pref = Vec2::new(1.5, 0.0);
        let v = spread_velocity(Vec2::ZERO, pref, &[Vec2::new(40.0, 0.0)], &CFG, 0.1);
        assert_eq!(v, pref);
    }

    #[test]
    fn head_on_pair_steers_apart() {
        // two zombies walking straight at each other; the push is sideways, not a stop
        let a = Vec2::new(-1.0, 0.0);
        let b = Vec2::new(1.0, 0.0);
        let va = spread_velocity(a, Vec2::new(1.5, 0.0), &[b], &CFG, 0.1);
        assert!(va.length() > 0.2, "{va:?}");
        assert!(va.y.abs() > 0.05 || va.x < 1.5, "no push {va:?}");
    }

    /// N zombies start on a ring and walk to the centre. Their sideways push must keep them apart
    /// while they approach (gaps counted beyond 2 m from the centre), and each one must still get close
    /// to the centre (they are not frozen).
    fn run_ring(n: usize, steps: usize) -> (f32, f32) {
        let dt = 0.1;
        let radius = 6.0;
        let mut pos: Vec<Vec2> = (0..n)
            .map(|i| {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                Vec2::new(radius * a.cos(), radius * a.sin())
            })
            .collect();
        let mut min_gap = f32::MAX;
        for _ in 0..steps {
            let snapshot = pos.clone();
            for i in 0..n {
                let to_centre = -snapshot[i];
                let dist = to_centre.length();
                let pref = if dist > 0.5 { to_centre / dist * 1.2 } else { Vec2::ZERO };
                let others: Vec<Vec2> = snapshot
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, p)| *p)
                    .collect();
                let v = spread_velocity(snapshot[i], pref, &others, &CFG, dt);
                pos[i] = snapshot[i] + v * dt;
            }
            // Only the approach counts: at the centre they must bunch up, that is the goal.
            for i in 0..n {
                for j in (i + 1)..n {
                    if pos[i].length() > 2.0 && pos[j].length() > 2.0 {
                        min_gap = min_gap.min(pos[i].distance(pos[j]));
                    }
                }
            }
        }
        let closest_to_centre = pos.iter().map(|p| p.length()).fold(f32::MAX, f32::min);
        (min_gap, closest_to_centre)
    }

    #[test]
    fn twelve_zombies_on_a_ring_stay_apart_and_still_arrive() {
        let (min_gap, closest) = run_ring(12, 300);
        // bodies may touch but must not sink into each other
        assert!(min_gap >= 2.0 * CFG.radius * 0.6, "stacked: min gap {min_gap}");
        assert!(closest < 1.5, "never arrived: closest {closest}");
    }

    #[test]
    fn twenty_zombies_keep_a_minimum_distance() {
        let (min_gap, closest) = run_ring(20, 400);
        assert!(min_gap >= 2.0 * CFG.radius * 0.5, "stacked: min gap {min_gap}");
        assert!(closest < 2.5, "never arrived: closest {closest}");
    }
}
