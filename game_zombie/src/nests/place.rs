//! Seeded nest placement in towns and the city (pure: only centres and radii are needed).

use glam::Vec2;
use world::random::DotnetRandom;

use super::config::NestConfigData;

/// A place nests may be put in: an outer town or the city square.
#[derive(Clone, Debug, PartialEq)]
pub struct NestAnchor {
    /// Town key, or `city` for the city.
    pub id: String,
    /// XZ centre.
    pub center: Vec2,
    /// Usable radius in metres.
    pub radius: f32,
}

/// One nest placed in the world (XZ metres).
#[derive(Clone, Debug, PartialEq)]
pub struct NestSpot {
    /// Stable id (`nest_<anchor>_<index>`), used by the save.
    pub id: String,
    /// Town id whose threat this nest raises (the nearest town for city nests).
    pub town: String,
    pub position: Vec2,
}

/// Places `perTown` nests in every town and `perCity` in the city, deterministic from the seed.
/// A spawn keeps `minSpacingM` from the others; after `placeTries` tries it falls back to the centre.
pub fn place_nests(
    seed: i32,
    towns: &[NestAnchor],
    city: Option<&NestAnchor>,
    cfg: &NestConfigData,
) -> Vec<NestSpot> {
    let mut rng = DotnetRandom::new(seed);
    let mut spots: Vec<NestSpot> = Vec::new();
    for town in towns {
        place_in(&mut rng, &mut spots, town, cfg.per_town, cfg, &town.id);
    }
    if let Some(city) = city {
        let mut anchor = city.clone();
        anchor.radius *= cfg.city_radius_fraction.clamp(0.0, 1.0);
        let town = nearest_town(towns, anchor.center).unwrap_or_else(|| city.id.clone());
        place_in(&mut rng, &mut spots, &anchor, cfg.per_city, cfg, &town);
    }
    spots
}

/// The id of the town whose centre is nearest, if there is one.
fn nearest_town(towns: &[NestAnchor], p: Vec2) -> Option<String> {
    towns
        .iter()
        .min_by(|a, b| a.center.distance_squared(p).total_cmp(&b.center.distance_squared(p)))
        .map(|t| t.id.clone())
}

/// Places `count` nests around one anchor, keeping the spacing from every nest placed so far.
fn place_in(
    rng: &mut DotnetRandom,
    spots: &mut Vec<NestSpot>,
    anchor: &NestAnchor,
    count: u32,
    cfg: &NestConfigData,
    town: &str,
) {
    for index in 0..count {
        let mut chosen = None;
        for _ in 0..cfg.place_tries.max(1) {
            let angle = rng.next_double() as f32 * std::f32::consts::TAU;
            let inner = cfg.town_margin_m.min(anchor.radius * 0.5).max(0.0);
            let outer = (anchor.radius - cfg.town_margin_m).max(inner);
            let dist = inner + (outer - inner) * (rng.next_double() as f32).sqrt();
            let p = anchor.center + Vec2::new(angle.cos(), angle.sin()) * dist;
            if spots.iter().all(|s| s.position.distance(p) >= cfg.min_spacing_m) {
                chosen = Some(p);
                break;
            }
        }
        spots.push(NestSpot {
            id: format!("nest_{}_{}", anchor.id, index),
            town: town.to_string(),
            position: chosen.unwrap_or(anchor.center),
        });
    }
}
