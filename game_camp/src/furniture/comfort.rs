//! Furniture comfort: how cozy the placed pieces near a spot are.
//!
//! Added to the comfort score in `game_camp::comfort` (the Rested buff).

use glam::Vec3;

use crate::building::BaseState;

use super::config::FurnitureConfig;

/// Comfort points from furniture within `radius_m` of `at`, capped at `maxComfort`.
pub fn comfort_at(at: Vec3, radius_m: f32, base: &BaseState, cfg: &FurnitureConfig) -> u32 {
    if !radius_m.is_finite() || radius_m < 0.0 {
        return 0;
    }
    let total: u32 = base
        .parts_in_radius(at, radius_m)
        .iter()
        .map(|p| cfg.comfort(&p.part))
        .sum();
    total.min(cfg.max_comfort)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building::PlacedPart;

    fn part(id: u32, part: &str, at: Vec3) -> PlacedPart {
        PlacedPart {
            id,
            part: part.to_string(),
            position: at,
            ..PlacedPart::default()
        }
    }

    #[test]
    fn comfort_counts_only_pieces_in_radius() {
        let cfg = FurnitureConfig::shared();
        let mut base = BaseState::default();
        base.place_part(part(1, "furn_bed", Vec3::new(1.0, 0.0, 0.0)));
        base.place_part(part(2, "furn_table", Vec3::new(2.0, 0.0, 0.0)));
        base.place_part(part(3, "furn_sofa", Vec3::new(50.0, 0.0, 0.0)));
        base.place_part(part(4, "wall", Vec3::new(1.5, 0.0, 0.0)));
        let near = comfort_at(Vec3::ZERO, 10.0, &base, cfg);
        assert_eq!(near, 5, "bed 3 + table 2, sofa out of range, wall gives nothing");
    }

    #[test]
    fn comfort_is_capped() {
        let cfg = FurnitureConfig::shared();
        let mut base = BaseState::default();
        for (i, id) in ["furn_bed", "furn_bunk", "furn_sofa", "furn_couch", "furn_armchair"]
            .iter()
            .enumerate()
        {
            base.place_part(part(i as u32 + 1, id, Vec3::ZERO));
        }
        assert_eq!(comfort_at(Vec3::ZERO, 10.0, &base, cfg), cfg.max_comfort);
    }

    #[test]
    fn comfort_bad_radius_is_zero() {
        let cfg = FurnitureConfig::shared();
        let base = BaseState::default();
        assert_eq!(comfort_at(Vec3::ZERO, -1.0, &base, cfg), 0);
        assert_eq!(comfort_at(Vec3::ZERO, f32::NAN, &base, cfg), 0);
    }
}
