use super::*;

impl MegaHerdManager {
    pub(super) fn pick_goal_from(&mut self, current: usize) -> usize {
        let towns = self.graph.town_nodes();
        let candidates: Vec<usize> = if towns.len() > 1 {
            towns.iter().copied().filter(|&n| n != current).collect()
        } else {
            (0..self.graph.nodes().len()).filter(|&n| n != current).collect()
        };
        if candidates.is_empty() {
            return current;
        }
        let pick = self.next_u32() as usize % candidates.len();
        candidates[pick]
    }

    pub(super) fn advance_new_goal(&mut self, herd_id: u32) {
        let Some(pos) = self.herds.iter().find(|h| h.id == herd_id).map(|h| h.position) else {
            return;
        };
        let Some(start) = self.graph.nearest_node(pos) else {
            return;
        };
        let goal = self.pick_goal_from(start);
        let path = self
            .graph
            .shortest_path(start, goal)
            .unwrap_or_else(|| vec![start]);
        if let Some(h) = self.herds.iter_mut().find(|h| h.id == herd_id) {
            h.goal_node = goal;
            h.route_cursor = usize::from(path.len() > 1);
            h.route_nodes = path;
        }
    }

    pub(super) fn replan_from_nearest(&mut self, herd_id: u32) {
        let Some((pos, goal_node)) = self
            .herds
            .iter()
            .find(|h| h.id == herd_id)
            .map(|h| (h.position, h.goal_node))
        else {
            return;
        };
        let Some(start) = self.graph.nearest_node(pos) else {
            return;
        };
        let goal = if start == goal_node || goal_node >= self.graph.nodes().len() {
            self.pick_goal_from(start)
        } else {
            goal_node
        };
        let path = self
            .graph
            .shortest_path(start, goal)
            .unwrap_or_else(|| vec![start]);
        if let Some(h) = self.herds.iter_mut().find(|h| h.id == herd_id) {
            h.goal_node = goal;
            h.route_cursor = usize::from(path.len() > 1);
            h.route_nodes = path;
        }
    }

    pub(super) fn waypoint_pos(&self, herd: &MegaHerd) -> Option<Vec2> {
        herd.route_nodes
            .get(herd.route_cursor)
            .and_then(|&n| self.graph.node_pos(n))
    }

    pub(super) fn clamp_outside_camp(&self, pos: Vec2) -> Vec2 {
        let Some(c) = self.camp_center else { return pos };
        let offset = pos - c;
        let dist = offset.length();
        if dist >= self.camp_excl_radius_m {
            return pos;
        }
        let dir = if dist > 1e-4 { offset / dist } else { Vec2::X };
        c + dir * self.camp_excl_radius_m
    }
}

pub(super) fn advance_towards(pos: Vec2, target: Vec2, max_step: f32) -> Vec2 {
    let delta = target - pos;
    let dist = delta.length();
    if dist <= max_step || dist < 1e-6 {
        target
    } else {
        pos + (delta / dist) * max_step
    }
}
