//! World assembly: data-file construction, city/lake/outer-world attachment, and road heights.
//!
//! Split by topic; the public API stays reachable as `crate::generator_world::WorldGenerator`.

mod construction;
mod constructors;
mod defaults;
mod road_field;

pub(crate) use road_field::RoadHeightField;

use glam::Vec2;

use crate::biome::BiomeId;
use crate::generator::WorldGenerator;
use crate::mine::{find_site, MineConfig, MinePlacement, SiteInputs};

impl WorldGenerator {
    /// MINE-2A: places the mineral mine once per world, after towns, roads, rivers, lake and metro.
    /// The site search runs on the terrain without the mine. Missing data: the world has no mine.
    pub fn attach_mine(&mut self) {
        let cfg = match MineConfig::load() {
            Ok(cfg) => cfg,
            Err(e) => {
                eprintln!("warning: {e}; the world has no mine");
                return;
            }
        };
        let biome = BiomeId::from_key(&cfg.site.biome);
        let centre = self.origin + Vec2::from(cfg.site.search_centre);
        let natural = |x: f32, z: f32| self.height_unpadded(x, z);
        let is_mountain = |x: f32, z: f32| Some(self.biome(x, z)) == biome;
        let is_blocked = |x: f32, z: f32| self.mine_blocked(x, z, cfg.site.clear_m);
        let found = find_site(
            &cfg,
            self.seed,
            &SiteInputs { natural: &natural, is_mountain: &is_mountain, is_blocked: &is_blocked, centre },
        );
        self.mine = Some(MinePlacement { cfg, site: found.site });
    }

    /// True where the mine pad must not go: water, lake shore, river banks, towns, roads, the metro city.
    fn mine_blocked(&self, x: f32, z: f32, clear_m: f32) -> bool {
        let p = Vec2::new(x, z);
        if self.rivers.carve(x, z).is_some() || self.rivers.water_at(x, z).is_some() {
            return true;
        }
        if self.lake.as_ref().is_some_and(|l| l.shore_distance(p) < clear_m) {
            return true;
        }
        if self.towns.iter().any(|t| t.center.distance(p) < t.radius + clear_m) {
            return true;
        }
        if self.roads.distance_to_road(p).is_some_and(|(d, _)| d < clear_m) {
            return true;
        }
        if self.metro_name_at(x, z).is_some() {
            return true;
        }
        self.city.as_ref().is_some_and(|c| c.contains(p))
    }
}
