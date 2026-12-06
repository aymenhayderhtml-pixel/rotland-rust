//! Crowd spreading (R78 S-crowd, R79 ring fix): zombies near each other keep a loose ring instead of a clump.
//! Two parts: a radial spacing push (zombies closer than `min_spacing` push apart, even when standing still)
//! and the `dodgy_2d` ORCA solver (MIT or Apache-2.0) that uses each neighbour's real velocity. Walls are NOT
//! in this solver: the body still moves through the physics mover, which stops it at walls.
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
    /// Zombies closer than this (m, centre to centre) push apart even when they stand still.
    pub min_spacing: f32,
}

/// One other zombie as the crowd sees it: where it is and how fast it moves (m, m/s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Neighbour {
    pub pos: Vec2,
    pub vel: Vec2,
}

/// Sideways-corrected velocity for one zombie. Each neighbour counts with its own velocity. A push away
/// from every neighbour closer than `min_spacing` is added first, then ORCA avoids real collisions over
/// `time_horizon`. `dt` is the frame time. Returns `preferred` unchanged when no neighbour is in range.
pub fn spread_velocity(me: Vec2, preferred: Vec2, others: &[Neighbour], cfg: &CrowdConfig, dt: f32) -> Vec2 {
    let mut near: Vec<(f32, Neighbour)> = others
        .iter()
        .map(|&n| (n.pos.distance(me), n))
        .filter(|(d, _)| *d > 1e-3 && *d <= cfg.neighbour_range)
        .collect();
    if near.is_empty() {
        return preferred;
    }
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(cfg.max_neighbours.max(1));

    let wanted = preferred + spacing_push(me, &near, cfg);
    let agent = Agent {
        position: me,
        velocity: wanted,
        radius: cfg.radius,
        avoidance_responsibility: 1.0,
    };
    let neighbours: Vec<Cow<'_, Agent>> = near
        .iter()
        .map(|&(_, n)| {
            Cow::Owned(Agent {
                position: n.pos,
                velocity: n.vel,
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
    agent.compute_avoiding_velocity(&neighbours, &[], wanted, max_speed, dt.max(1e-3), &options)
}

/// The radial push away from the neighbours that are closer than `min_spacing`: a neighbour right on top of
/// the zombie pushes with `max_push`, one at the edge of the spacing pushes with nothing. Summed, capped at
/// `max_push`.
fn spacing_push(me: Vec2, near: &[(f32, Neighbour)], cfg: &CrowdConfig) -> Vec2 {
    if cfg.min_spacing <= 0.0 {
        return Vec2::ZERO;
    }
    let mut push = Vec2::ZERO;
    for &(d, n) in near {
        if d < cfg.min_spacing {
            let away = (me - n.pos) / d;
            push += away * ((cfg.min_spacing - d) / cfg.min_spacing) * cfg.max_push;
        }
    }
    if push.length() > cfg.max_push {
        push = push.normalize_or_zero() * cfg.max_push;
    }
    push
}

/// The pull an attacker feels toward its target. Zero inside `attack_range * hold_fraction`, then it grows
/// by `pull_per_metre` for each metre further out, capped at `speed`. This keeps a ring of attackers near
/// their bite reach when the spacing push would push them out.
pub fn hold_pull(dist: f32, attack_range: f32, hold_fraction: f32, pull_per_metre: f32, speed: f32) -> f32 {
    let hold = attack_range * hold_fraction;
    if dist <= hold {
        0.0
    } else {
        ((dist - hold) * pull_per_metre).min(speed)
    }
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
        min_spacing: 0.8,
    };

    fn still(p: Vec2) -> Neighbour {
        Neighbour { pos: p, vel: Vec2::ZERO }
    }

    #[test]
    fn lone_zombie_keeps_its_preferred_velocity() {
        let pref = Vec2::new(1.5, 0.0);
        let v = spread_velocity(Vec2::ZERO, pref, &[still(Vec2::new(40.0, 0.0))], &CFG, 0.1);
        assert_eq!(v, pref);
    }

    #[test]
    fn head_on_pair_steers_apart() {
        // two zombies walking straight at each other; the push is sideways, not a stop
        let a = Vec2::new(-1.0, 0.0);
        let b = Vec2::new(1.0, 0.0);
        let va = spread_velocity(a, Vec2::new(1.5, 0.0), &[still(b)], &CFG, 0.1);
        assert!(va.length() > 0.2, "{va:?}");
        assert!(va.y.abs() > 0.05 || va.x < 1.5, "no push {va:?}");
    }

    #[test]
    fn two_standing_zombies_too_close_push_apart_with_no_preferred_move() {
        let a = Vec2::new(0.0, 0.0);
        let b = Vec2::new(0.3, 0.0);
        let va = spread_velocity(a, Vec2::ZERO, &[still(b)], &CFG, 0.1);
        assert!(va.x < -0.1, "should be pushed away from b: {va:?}");
    }

    #[test]
    fn spacing_push_is_zero_at_min_spacing_and_capped() {
        let me = Vec2::ZERO;
        let edge = [(0.8, still(Vec2::new(0.8, 0.0)))];
        assert_eq!(spacing_push(me, &edge, &CFG), Vec2::ZERO);
        let on_top = [(0.01, still(Vec2::new(0.01, 0.0)))];
        assert!(spacing_push(me, &on_top, &CFG).length() <= CFG.max_push + 1e-4);
    }

    #[test]
    fn hold_pull_is_zero_inside_the_hold_ring_and_capped() {
        assert_eq!(hold_pull(0.5, 1.4, 0.6, 2.0, 2.2), 0.0);
        let mid = hold_pull(1.2, 1.4, 0.6, 2.0, 2.2);
        assert!(mid > 0.0 && mid < 2.2, "{mid}");
        assert_eq!(hold_pull(20.0, 1.4, 0.6, 2.0, 2.2), 2.2);
    }

    /// N zombies start on a ring and walk to the centre. Their sideways push must keep them apart
    /// while they approach (gaps counted beyond 2 m from the centre), and each one must still get close
    /// to the centre (they are not frozen). Neighbour velocities are the last step's real velocities.
    fn run_ring(n: usize, steps: usize) -> (f32, f32) {
        let dt = 0.1;
        let radius = 6.0;
        let mut pos: Vec<Vec2> = (0..n)
            .map(|i| {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                Vec2::new(radius * a.cos(), radius * a.sin())
            })
            .collect();
        let mut vel = vec![Vec2::ZERO; n];
        let mut min_gap = f32::MAX;
        for _ in 0..steps {
            let snapshot = pos.clone();
            for i in 0..n {
                let to_centre = -snapshot[i];
                let dist = to_centre.length();
                let pref = if dist > 0.5 { to_centre / dist * 1.2 } else { Vec2::ZERO };
                let others: Vec<Neighbour> = (0..n)
                    .filter(|j| *j != i)
                    .map(|j| Neighbour { pos: snapshot[j], vel: vel[j] })
                    .collect();
                let v = spread_velocity(snapshot[i], pref, &others, &CFG, dt);
                vel[i] = v;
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

    /// R79: N attackers around one target (the player). Each walks in until its bite reach, then holds
    /// with `hold_pull` and the spacing push. After settling, every attacker must still be inside its
    /// bite reach and no two may be closer than `min_spacing` (with a small tolerance).
    fn run_attackers(n: usize, range: f32, steps: usize) -> (f32, usize) {
        let dt = 0.05;
        let target = Vec2::ZERO;
        let mut pos: Vec<Vec2> = (0..n)
            .map(|i| {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                Vec2::new(5.0 * a.cos(), 5.0 * a.sin())
            })
            .collect();
        let mut vel = vec![Vec2::ZERO; n];
        let speed = 2.2;
        for _ in 0..steps {
            let snapshot = pos.clone();
            for i in 0..n {
                let to_target = target - snapshot[i];
                let dist = to_target.length();
                let dir = to_target / dist.max(1e-3);
                let pull = hold_pull(dist, range, 0.6, 2.0, speed);
                let pref = dir * pull;
                let others: Vec<Neighbour> = (0..n)
                    .filter(|j| *j != i)
                    .map(|j| Neighbour { pos: snapshot[j], vel: vel[j] })
                    .collect();
                let v = spread_velocity(snapshot[i], pref, &others, &CFG, dt);
                vel[i] = v;
                pos[i] = snapshot[i] + v * dt;
            }
        }
        let min_gap = (0..n)
            .flat_map(|i| ((i + 1)..n).map(move |j| (i, j)))
            .map(|(i, j)| pos[i].distance(pos[j]))
            .fold(f32::MAX, f32::min);
        let in_reach = pos.iter().filter(|p| p.distance(target) <= range + 0.3).count();
        (min_gap, in_reach)
    }

    #[test]
    fn eight_attackers_around_the_player_keep_spacing_and_all_get_reach() {
        let (min_gap, in_reach) = run_attackers(8, 1.4, 240);
        assert!(min_gap >= CFG.min_spacing * 0.8, "clumped: min gap {min_gap}");
        assert_eq!(in_reach, 8, "some attackers lost their reach");
    }
}
