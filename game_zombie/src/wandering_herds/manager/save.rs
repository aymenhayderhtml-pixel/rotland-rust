use super::*;

impl MegaHerdManager {
    /// Exports group state for saving in `systems.extra["mega_herds"]`.
    pub fn to_save_state(&self) -> MegaHerdSaveState {
        MegaHerdSaveState {
            version: MEGA_HERD_SAVE_VERSION,
            herds: self
                .herds
                .iter()
                .map(|h| MegaHerdRecord {
                    id: h.id,
                    position: [h.position.x, h.position.y],
                    heading: h.heading,
                    size: h.total_size(),
                    speed: h.speed,
                    goal_node: h.goal_node,
                    lure_target: h.lure_target.map(|t| [t.x, t.y]),
                    lure_timer: h.lure_timer,
                })
                .collect(),
        }
    }

    /// Restores herds from a save. An empty list (e.g. default/old save) keeps initial herds.
    pub fn from_save_state(&mut self, save: &MegaHerdSaveState) {
        if save.herds.is_empty() {
            return;
        }
        self.herds = save
            .herds
            .iter()
            .map(|r| {
                let pos = self.clamp_outside_camp(Vec2::new(r.position[0], r.position[1]));
                let goal = if r.goal_node < self.graph.nodes().len() {
                    r.goal_node
                } else {
                    self.graph.nearest_node(pos).unwrap_or(0)
                };
                MegaHerd {
                    id: r.id,
                    position: pos,
                    heading: r.heading,
                    speed: r.speed.max(0.1),
                    route_nodes: Vec::new(),
                    route_cursor: 0,
                    goal_node: goal,
                    lure_target: r
                        .lure_target
                        .map(|t| self.clamp_outside_camp(Vec2::new(t[0], t[1]))),
                    lure_timer: r.lure_timer.max(0.0),
                    active: false,
                    virtual_reserve: r.size,
                    spawned_real: 0,
                }
            })
            .collect();
        let ids: Vec<u32> = self.herds.iter().map(|h| h.id).collect();
        for id in ids {
            self.replan_from_nearest(id);
        }
    }
}
