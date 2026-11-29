//! The rowing boats on the lake: where each one is, how it moves, and where the renderer and maps find it.
//! Rules live in `game_player::boats`; this is the game-loop glue.

use game::boats::{Boat, BoatConfig, BoatControls, float_y, step};
use glam::{Vec2, Vec3};
use world::LakeLayout;

/// All rowing boats in the world (one per dock until the player moves them).
pub struct BoatWorld {
    pub boats: Vec<Boat>,
    cfg: BoatConfig,
    /// `--boat=trip` test route is running: the rower is steered to the far shore (R49-06b).
    pub trip: bool,
}

/// One boat as the renderer draws it: floor position on the water and yaw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoatDraw {
    pub pos: Vec3,
    pub yaw: f32,
}

impl BoatWorld {
    /// Boats from a save value (`systems.extra["boats"]`), or the dock spots when it is missing.
    pub fn new(lake: &LakeLayout, save_value: Option<&serde_json::Value>, cfg: BoatConfig) -> Self {
        let boats = game::boats::restore(save_value, lake, &cfg);
        Self { boats, cfg, trip: false }
    }

    /// The tuning every boat uses.
    pub fn cfg(&self) -> &BoatConfig {
        &self.cfg
    }

    /// Advances every boat by `dt`. `controls` pairs a boat index with its rowing input;
    /// a boat with no entry gets zero controls (it floats and drifts to a stop).
    pub fn step(&mut self, dt: f32, lake: &LakeLayout, controls: &[(usize, BoatControls)]) {
        for (i, boat) in self.boats.iter_mut().enumerate() {
            let input = controls
                .iter()
                .find(|(j, _)| *j == i)
                .map(|(_, c)| *c)
                .unwrap_or_default();
            step(boat, input, dt, lake, &self.cfg);
        }
    }

    /// Where each boat is drawn: floor height from `float_y` (the water line minus the draft).
    pub fn instances(&self, lake: &LakeLayout) -> Vec<BoatDraw> {
        let y = float_y(lake);
        self.boats
            .iter()
            .map(|b| BoatDraw {
                pos: Vec3::new(b.pos.x, y, b.pos.y),
                yaw: b.yaw,
            })
            .collect()
    }

    /// Flat (x, z) position and yaw of each boat, for the big map and the mini-map.
    pub fn map_marks(&self) -> Vec<(Vec2, f32)> {
        self.boats.iter().map(|b| (b.pos, b.yaw)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gen_world() -> world::WorldGenerator {
        world::WorldGenerator::from_data_dir(42, paths::repo_path("data")).unwrap()
    }

    #[test]
    fn boat_world_new_gives_one_boat_per_dock() {
        let wgen = gen_world();
        let lake = wgen.lake().unwrap();
        let bw = BoatWorld::new(lake, None, BoatConfig::default());
        assert_eq!(bw.boats.len(), lake.docks.len());
        assert_eq!(bw.boats.len(), 3);
    }

    #[test]
    fn boat_world_save_round_trip_keeps_count_and_positions() {
        let wgen = gen_world();
        let lake = wgen.lake().unwrap();
        let cfg = BoatConfig::default();
        let bw = BoatWorld::new(lake, None, cfg);
        let value = game::boats::to_json(&bw.boats);
        let back = BoatWorld::new(lake, Some(&value), cfg);
        assert_eq!(back.boats.len(), bw.boats.len());
        for (a, b) in bw.boats.iter().zip(&back.boats) {
            assert_eq!(a.id, b.id);
            assert!(a.pos.distance(b.pos) < 1e-4);
            assert!((a.yaw - b.yaw).abs() < 1e-4);
        }
    }

    #[test]
    fn boat_world_zero_controls_stay_put() {
        let wgen = gen_world();
        let lake = wgen.lake().unwrap();
        let mut bw = BoatWorld::new(lake, None, BoatConfig::default());
        let before: Vec<Vec2> = bw.boats.iter().map(|b| b.pos).collect();
        for _ in 0..120 {
            bw.step(1.0 / 30.0, lake, &[]);
        }
        for (b, p) in bw.boats.iter().zip(before) {
            assert!(b.pos.distance(p) < 1e-5, "boat moved with zero controls");
            assert_eq!(b.speed, 0.0);
        }
    }

    #[test]
    fn boat_world_instances_sit_at_float_y() {
        let wgen = gen_world();
        let lake = wgen.lake().unwrap();
        let bw = BoatWorld::new(lake, None, BoatConfig::default());
        let draws = bw.instances(lake);
        assert_eq!(draws.len(), bw.boats.len());
        for d in draws {
            assert_eq!(d.pos.y, float_y(lake));
        }
    }
}
