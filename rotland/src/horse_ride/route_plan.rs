//! Route planner for the scripted `--horse=ride` run (R52-11). Test only.
//!
//! A grid A* over the ridden horse's terrain rules. An edge is blocked when a sample every
//! `SAMPLE_M` along it is blocked (water deeper than the wade limit, indoors, metro), or when the
//! uphill grade over one sample step is steeper than `maxSlopeDeg` (the game reads the slope over
//! 1 m ahead). Props (trees, fences, cars) are not planned: the run's steer-aside handles them.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use glam::Vec2;

/// Grid cell size (m). A node is a cell centre.
// new: DECISIONS 2026-12-03 (R52-11 planner cell size: 10 m, quick over a 3.5 km trip)
const CELL_M: f32 = 10.0;
/// Each edge is sampled this often (m): the game reads the slope over 1 m.
// new: DECISIONS 2026-12-03 (R52-11 planner sample step, the game's 1 m slope look-ahead)
const SAMPLE_M: f32 = 1.0;
/// The search box reaches this far beyond the start and the goal (m).
// new: DECISIONS 2026-12-03 (R52-11 planner margin around start and goal)
const MARGIN_M: f32 = 300.0;
/// A node this close to the goal ends the search (m). The run arrives within 25 m.
// new: DECISIONS 2026-12-03 (R52-11 planner goal radius, inside the run's arrive_m)
const GOAL_M: f32 = 10.0;
/// The string pull looks at most this many nodes ahead (keeps the checks quick).
// new: DECISIONS 2026-12-03 (R52-11 planner string-pull window)
const PULL_WINDOW: usize = 60;

/// The terrain the planner reads: where the horse may not stand, and the ground height.
pub struct Terrain<'a> {
    pub blocked: &'a dyn Fn(Vec2) -> bool,
    pub ground: &'a dyn Fn(Vec2) -> f32,
}

/// Open-list entry, ordered so the cheapest estimate pops first.
#[derive(PartialEq)]
struct Open {
    f: f32,
    node: usize,
}

impl Eq for Open {}

impl Ord for Open {
    fn cmp(&self, other: &Self) -> Ordering {
        other.f.total_cmp(&self.f)
    }
}

impl PartialOrd for Open {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// True when the straight walk from `a` to `b` is legal for the horse.
pub fn edge_ok(a: Vec2, b: Vec2, max_grade: f32, t: &Terrain) -> bool {
    if (t.blocked)(a) {
        return false;
    }
    let steps = (a.distance(b) / SAMPLE_M).ceil().max(1.0) as usize;
    let mut prev = a;
    let mut prev_h = (t.ground)(a);
    for k in 1..=steps {
        let p = a.lerp(b, k as f32 / steps as f32);
        if (t.blocked)(p) {
            return false;
        }
        let h = (t.ground)(p);
        let run = prev.distance(p);
        if run > 0.0 && (h - prev_h) / run > max_grade {
            return false;
        }
        prev = p;
        prev_h = h;
    }
    true
}

/// A route from `from` to within `GOAL_M` of `to`, as waypoints (the first is near `from`). `None`
/// when no legal route is found inside the search box.
pub fn plan_route(from: Vec2, to: Vec2, max_slope_deg: f32, t: &Terrain) -> Option<Vec<Vec2>> {
    let max_grade = max_slope_deg.to_radians().tan();
    let origin = from.min(to) - Vec2::splat(MARGIN_M);
    let far = from.max(to) + Vec2::splat(MARGIN_M);
    let nx = ((far.x - origin.x) / CELL_M).ceil() as usize + 1;
    let ny = ((far.y - origin.y) / CELL_M).ceil() as usize + 1;
    let pos = |i: usize| origin + Vec2::new((i % nx) as f32, (i / nx) as f32) * CELL_M;
    let cell = |p: Vec2| {
        let c = ((p - origin) / CELL_M).round();
        let x = c.x.clamp(0.0, (nx - 1) as f32) as usize;
        let y = c.y.clamp(0.0, (ny - 1) as f32) as usize;
        y * nx + x
    };
    let start = cell(from);
    if (t.blocked)(pos(start)) {
        return None;
    }
    let total = nx * ny;
    let mut best = vec![f32::INFINITY; total];
    let mut parent = vec![usize::MAX; total];
    let mut closed = vec![false; total];
    let mut open = BinaryHeap::new();
    best[start] = 0.0;
    open.push(Open { f: pos(start).distance(to), node: start });
    let mut goal = None;
    while let Some(Open { node, .. }) = open.pop() {
        if closed[node] {
            continue;
        }
        closed[node] = true;
        let p = pos(node);
        if p.distance(to) <= GOAL_M {
            goal = Some(node);
            break;
        }
        let (ix, iy) = ((node % nx) as i64, (node / nx) as i64);
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                let (jx, jy) = (ix + dx, iy + dy);
                if (dx == 0 && dy == 0) || jx < 0 || jy < 0 || jx >= nx as i64 || jy >= ny as i64 {
                    continue;
                }
                let next = jy as usize * nx + jx as usize;
                if closed[next] {
                    continue;
                }
                let q = pos(next);
                if !edge_ok(p, q, max_grade, t) {
                    continue;
                }
                let g = best[node] + p.distance(q);
                if g < best[next] {
                    best[next] = g;
                    parent[next] = node;
                    open.push(Open { f: g + q.distance(to), node: next });
                }
            }
        }
    }
    let mut node = goal?;
    let mut path = vec![pos(node)];
    while node != start {
        node = parent[node];
        path.push(pos(node));
    }
    path.reverse();
    Some(string_pull(&path, max_grade, t))
}

/// Drops the nodes a straight legal walk can skip: from each waypoint, the farthest node in the
/// window that the horse can walk to directly.
fn string_pull(path: &[Vec2], max_grade: f32, t: &Terrain) -> Vec<Vec2> {
    let mut out = vec![path[0]];
    let mut i = 0;
    while i + 1 < path.len() {
        let mut j = (i + PULL_WINDOW).min(path.len() - 1);
        while j > i + 1 && !edge_ok(path[i], path[j], max_grade, t) {
            j -= 1;
        }
        out.push(path[j]);
        i = j;
    }
    out
}
