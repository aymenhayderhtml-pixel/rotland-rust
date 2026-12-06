//! Road/path route graph and A* shortest paths via `pathfinding`.

use glam::Vec2;
use pathfinding::prelude::astar;
use world::TownSite;
use world::roads::RoadNetwork;

use super::config::MegaHerdConfig;

/// Fixed-point scale (centimetres per metre) for integer A* edge costs and heuristic.
const DIST_COST_SCALE: f32 = 100.0; // new: DECISIONS 2026-12-06 (integer A* cost precision)
const SEGMENT_SAMPLE_STEPS: usize = 4; // new: DECISIONS 2026-12-06 (camp exclusion segment check)

/// Graph of map road waypoints connecting outer towns and highways, excluding the camp safe zone.
#[derive(Clone, Debug, Default)]
pub struct RouteGraph {
    nodes: Vec<Vec2>,
    adj: Vec<Vec<(usize, u64)>>,
    edges: Vec<(usize, usize)>,
    town_nodes: Vec<usize>,
}

impl RouteGraph {
    /// Builds the route graph from the world's `RoadNetwork`, `TownSite`s, and optional extra roads
    /// (such as New Halden's highway). Any waypoint or edge inside `camp_excl_radius_m` of
    /// `camp_center` is excluded so routes never enter the camp safe zone.
    pub fn from_world(
        roads: &RoadNetwork,
        towns: &[TownSite],
        extra_roads: &[&[Vec2]],
        cfg: &MegaHerdConfig,
        camp_center: Option<Vec2>,
        safe_zone_half: f32,
    ) -> Self {
        let mut polylines: Vec<&[Vec2]> = roads.roads().iter().map(|r| r.points.as_slice()).collect();
        polylines.extend_from_slice(extra_roads);
        let town_centers: Vec<Vec2> = towns.iter().map(|t| t.center).collect();
        let excl = cfg.min_dist_from_camp_m.max(safe_zone_half + cfg.camp_safe_padding_m);
        Self::build(
            &polylines,
            &town_centers,
            cfg.node_spacing_m,
            cfg.junction_merge_m,
            camp_center,
            excl,
        )
    }

    /// Builds a route graph from arbitrary XZ polylines and town centres.
    pub fn build(
        polylines: &[&[Vec2]],
        town_centers: &[Vec2],
        node_spacing_m: f32,
        junction_merge_m: f32,
        camp_center: Option<Vec2>,
        camp_excl_radius_m: f32,
    ) -> Self {
        let mut graph = Self::default();
        let spacing = node_spacing_m.max(1.0);
        let merge_sq = junction_merge_m.max(0.5) * junction_merge_m.max(0.5);

        for poly in polylines {
            if poly.len() < 2 {
                continue;
            }
            let sampled = sample_polyline(poly, spacing);
            let mut prev_node: Option<usize> = None;
            for pt in sampled {
                if is_excluded(pt, camp_center, camp_excl_radius_m) {
                    prev_node = None;
                    continue;
                }
                let idx = graph.add_or_merge_node(pt, merge_sq);
                if let Some(prev) = prev_node
                    && prev != idx
                    && !segment_enters_exclusion(
                        graph.nodes[prev],
                        graph.nodes[idx],
                        camp_center,
                        camp_excl_radius_m,
                    )
                {
                    graph.add_edge(prev, idx);
                }
                prev_node = Some(idx);
            }
        }

        for &tc in town_centers {
            if is_excluded(tc, camp_center, camp_excl_radius_m) {
                continue;
            }
            if let Some(idx) = graph.nearest_node(tc)
                && !graph.town_nodes.contains(&idx)
            {
                graph.town_nodes.push(idx);
            }
        }
        graph.town_nodes.sort_unstable();
        graph
    }

    fn add_or_merge_node(&mut self, pt: Vec2, merge_sq: f32) -> usize {
        if let Some((idx, _)) = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.distance_squared(pt) <= merge_sq)
            .min_by(|a, b| a.1.distance_squared(pt).total_cmp(&b.1.distance_squared(pt)))
        {
            return idx;
        }
        let idx = self.nodes.len();
        self.nodes.push(pt);
        self.adj.push(Vec::new());
        idx
    }

    fn add_edge(&mut self, a: usize, b: usize) {
        let cost = ((self.nodes[a].distance(self.nodes[b]) * DIST_COST_SCALE).round() as u64).max(1);
        if !self.adj[a].iter().any(|&(n, _)| n == b) {
            self.adj[a].push((b, cost));
        }
        if !self.adj[b].iter().any(|&(n, _)| n == a) {
            self.adj[b].push((a, cost));
        }
        let pair = if a < b { (a, b) } else { (b, a) };
        if !self.edges.contains(&pair) {
            self.edges.push(pair);
        }
    }

    /// Shortest path from `start` to `goal` using `pathfinding::prelude::astar`.
    pub fn shortest_path(&self, start: usize, goal: usize) -> Option<Vec<usize>> {
        if start >= self.nodes.len() || goal >= self.nodes.len() {
            return None;
        }
        if start == goal {
            return Some(vec![start]);
        }
        let goal_pos = self.nodes[goal];
        astar(
            &start,
            |&n| self.adj[n].iter().copied(),
            |&n| (self.nodes[n].distance(goal_pos) * DIST_COST_SCALE).round() as u64,
            |&n| n == goal,
        )
        .map(|(path, _cost)| path)
    }

    pub fn nodes(&self) -> &[Vec2] {
        &self.nodes
    }

    pub fn edges(&self) -> &[(usize, usize)] {
        &self.edges
    }

    pub fn town_nodes(&self) -> &[usize] {
        &self.town_nodes
    }

    pub fn node_pos(&self, idx: usize) -> Option<Vec2> {
        self.nodes.get(idx).copied()
    }

    pub fn nearest_node(&self, pos: Vec2) -> Option<usize> {
        self.nodes
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| a.distance_squared(pos).total_cmp(&b.distance_squared(pos)))
            .map(|(i, _)| i)
    }

    /// Shortest Euclidean distance from `pos` to any edge (or node) of the route graph.
    pub fn distance_to_route(&self, pos: Vec2) -> f32 {
        if self.edges.is_empty() {
            return self
                .nodes
                .iter()
                .map(|n| n.distance(pos))
                .fold(f32::INFINITY, f32::min);
        }
        self.edges
            .iter()
            .map(|&(a, b)| point_to_segment_dist(pos, self.nodes[a], self.nodes[b]))
            .fold(f32::INFINITY, f32::min)
    }
}

fn sample_polyline(poly: &[Vec2], spacing: f32) -> Vec<Vec2> {
    let mut out = vec![poly[0]];
    let mut accum = 0.0;
    for pair in poly.windows(2) {
        accum += pair[0].distance(pair[1]);
        if accum >= spacing {
            out.push(pair[1]);
            accum = 0.0;
        }
    }
    if let Some(&last) = poly.last()
        && out.last().is_none_or(|&p| p != last)
    {
        out.push(last);
    }
    out
}

fn is_excluded(pt: Vec2, camp_center: Option<Vec2>, excl_radius: f32) -> bool {
    camp_center.is_some_and(|c| pt.distance(c) < excl_radius)
}

fn segment_enters_exclusion(a: Vec2, b: Vec2, camp_center: Option<Vec2>, excl_radius: f32) -> bool {
    let Some(c) = camp_center else { return false };
    for step in 0..=SEGMENT_SAMPLE_STEPS {
        let t = step as f32 / SEGMENT_SAMPLE_STEPS as f32;
        if a.lerp(b, t).distance(c) < excl_radius {
            return true;
        }
    }
    false
}

fn point_to_segment_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_squared();
    if len_sq < 1e-8 {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}
