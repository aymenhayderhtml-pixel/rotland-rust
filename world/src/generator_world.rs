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
use crate::bunker::{BunkerConfig, BunkerPlacement, SiteInputs as BunkerSiteInputs};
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

    /// V10 W4B: places the Sector 4 Bunker's hatch once per world, after the mine (it keeps clear of
    /// the mine's whole footprint). The site search runs on the terrain without the bunker.
    pub fn attach_bunker(&mut self) {
        let cfg = match BunkerConfig::load() {
            Ok(cfg) => cfg,
            Err(e) => {
                eprintln!("warning: {e}; the world has no bunker");
                return;
            }
        };
        let centre = self.origin + Vec2::from(cfg.site.search_centre);
        let clear = cfg.site.clear_m;
        // Keep the hatch clear of the mine's whole footprint (its tunnels span far from the mouth).
        let mine_area = self.mine.as_ref().map(|m| {
            let (lo, hi) = m.site.world_xz_bounds(&m.cfg);
            (lo - Vec2::splat(clear), hi + Vec2::splat(clear))
        });
        let found = {
            let natural = |x: f32, z: f32| self.height_unpadded(x, z);
            let biome = |x: f32, z: f32| self.biome(x, z);
            let is_blocked = |x: f32, z: f32| {
                let p = Vec2::new(x, z);
                let over_mine = mine_area.is_some_and(|(lo, hi)| p.cmpge(lo).all() && p.cmple(hi).all());
                self.mine_blocked(x, z, clear) || over_mine
            };
            let inputs =
                BunkerSiteInputs { natural: &natural, biome: &biome, is_blocked: &is_blocked, centre };
            crate::bunker::find_site(&cfg, self.seed, &inputs)
        };
        self.bunker = Some(BunkerPlacement { cfg, site: found.site });
    }

    /// V10 W5 W4C: places the New Halden Sewers' manhole on the city street nearest the city
    /// centre. The sewers live under the city, so a world without a city has none.
    pub fn attach_sewers(&mut self) {
        let cfg = match crate::sewers::SewersConfig::load() {
            Ok(cfg) => cfg,
            Err(e) => {
                eprintln!("warning: {e}; the world has no sewers");
                return;
            }
        };
        let Some(city) = self.city.as_ref() else {
            return;
        };
        let ground = |x: f32, z: f32| self.height(x, z);
        let Some(site) = crate::sewers::place_in_city(&cfg, city, ground) else {
            eprintln!("warning: no New Halden street for the sewers manhole");
            return;
        };
        self.sewers = Some(crate::sewers::SewerPlacement { cfg, site });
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
