//! The horse dealer's spot (R52-08): a stand in front of the town's gun shop, where the owner buys
//! a horse and a saddle. Numbers come from `data/towns.json` (`horseDealer`).

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

use super::{TownSite, TownsData};

/// Lot-local spot of the horse dealer: `x` = right of the shop, `y` = forward (both in m, like the
/// shopkeeper spot). The default stands 7.5 m in front of the gun shop's centre, outside its footprint.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HorseDealerSpot {
    pub x: f32,
    pub y: f32,
    pub floor_y: f32,
    pub yaw: f32,
}

impl Default for HorseDealerSpot {
    fn default() -> Self {
        Self {
            // data: towns.json horseDealer
            x: 0.0,
            // data: towns.json horseDealer
            y: -7.5,
            // data: towns.json horseDealer
            floor_y: 0.0,
            // data: towns.json horseDealer
            yaw: 0.0,
        }
    }
}

/// World-space spot of the horse dealer in one town.
#[derive(Debug, Clone, PartialEq)]
pub struct HorseDealerPlace {
    pub position: Vec3,
    pub yaw: f32,
}

/// Where the horse dealer stands in `site`, on the ground at `ground_y`. `None` when the town has
/// no gun shop (the dealer stands by the gun shop).
pub fn horse_dealer_spawn(site: &TownSite, data: &TownsData, ground_y: f32) -> Option<HorseDealerPlace> {
    let lot = site.gun_shop_lot()?;
    let spot = &data.horse_dealer;
    let forward = lot.forward();
    let right = Vec2::new(-forward.y, forward.x);
    let world_xz = lot.pos + right * spot.x + forward * spot.y;
    Some(HorseDealerPlace {
        position: Vec3::new(world_xz.x, ground_y + spot.floor_y, world_xz.y),
        yaw: lot.yaw + spot.yaw,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::towns::lots::generate_lots;

    #[test]
    fn horse_care_play_dealer_spot_is_in_the_town_and_off_every_building() {
        let data = TownsData::load_embedded();
        assert!(data.horse_dealer.y.abs() > 5.0, "the dealer stands outside the gun shop's footprint");
        for def in &data.towns {
            let center = Vec2::new(100.0, -50.0);
            let street_dir = Vec2::new(0.6, -0.8).normalize();
            for seed in [0, 42, 99, 1337] {
                let lots = generate_lots(def, &data, center, street_dir, seed);
                let site = TownSite {
                    key: def.key.clone(),
                    name: def.name.clone(),
                    biome: def.biome_id().unwrap(),
                    center,
                    radius: def.radius,
                    street_dir,
                    lots,
                };
                let place = horse_dealer_spawn(&site, &data, 12.0).expect("the town has a gun shop");
                let p = Vec2::new(place.position.x, place.position.z);
                assert!((place.position.y - 12.0).abs() < 1e-4, "the dealer stands on the ground");
                assert!(site.contains_point(p), "the dealer is inside '{}' (seed {seed})", def.key);
                assert!(!site.indoors(p), "the dealer is not inside a building in '{}' (seed {seed})", def.key);
            }
        }
    }
}
