//! The river boat inside `BoatWorld` (R50-08): adding it, moving it on the river, and its float height.
//! The river boat is one more entry of `BoatWorld.boats` (id `river`); the lake code skips it.

use game::boats::{Boat, BoatControls, RIVER_BOAT_ID, river_step};
use glam::Vec2;
use world::{LakeLayout, WorldGenerator};

use crate::boat_river::{RiverReach, float_height, river_spot, river_water};
use crate::boat_world::BoatWorld;

impl BoatWorld {
    /// Adds the river boat once (a saved record keeps its place; otherwise it is moored at the stretch).
    pub fn add_river_boat(&mut self, reach: RiverReach, wgen: &WorldGenerator) {
        if !self.boats.iter().any(|b| b.id == RIVER_BOAT_ID) {
            let spot = river_spot(&reach, wgen, self.cfg());
            self.boats.push(spot);
        }
        self.river = Some(reach);
        self.refresh_river_level(wgen);
    }

    /// Index of the river boat in `boats`, if it exists.
    pub fn river_index(&self) -> Option<usize> {
        self.boats.iter().position(|b| b.id == RIVER_BOAT_ID)
    }

    /// Re-reads the river surface under the river boat (its float height).
    fn refresh_river_level(&mut self, wgen: &WorldGenerator) {
        if let Some(i) = self.river_index() {
            self.river_level = float_height(wgen, &self.boats[i], self.river_level);
        }
    }

    /// Moves the river boat with the rower's controls (zero when nobody rows) and refreshes its float height.
    pub fn step_river(&mut self, dt: f32, wgen: &WorldGenerator, controls: &[(usize, BoatControls)]) {
        let Some(i) = self.river_index() else {
            return;
        };
        let cfg = *self.cfg();
        if let Some(reach) = self.river.as_ref() {
            let input = controls
                .iter()
                .find(|(j, _)| *j == i)
                .map(|(_, c)| *c)
                .unwrap_or_default();
            let water = river_water(wgen, reach.cfg.min_depth_m);
            let in_stretch = |p: Vec2| reach.in_stretch(p);
            river_step(&mut self.boats[i], input, dt, &water, &in_stretch, &cfg);
        }
        self.refresh_river_level(wgen);
    }

    /// The float height of a boat's model: the river surface for the river boat, else the lake's.
    pub fn float_for(&self, boat: &Boat, lake: &LakeLayout) -> f32 {
        if boat.id == RIVER_BOAT_ID {
            self.river_level
        } else {
            game::boats::float_y(lake)
        }
    }
}
