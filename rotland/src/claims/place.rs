//! Using the Claim Flag: claim the building the player stands in, or release the claim.

use game::claims::{claim_check, ClaimBlock};
use glam::Vec3;

use super::ClaimsPlay;

impl ClaimsPlay {
    /// The Claim Flag was used at `at`: claim the building, or release the claim there.
    /// `zombies_near` counts zombies within the claim radius (a cleared building has none).
    pub fn try_claim(&mut self, at: Vec3, indoors: bool, zombies_near: usize) -> String {
        let Some(cfg) = self.cfg.clone() else {
            return "Claims off: data/claims.json did not load".into();
        };
        // Using the flag inside one of your claims releases it (the flag is kept).
        if let Some(claim) = self.state.at(at, cfg.inside_radius_m) {
            let id = claim.id;
            self.state.remove(id);
            self.job = None;
            return cfg.prompts.released;
        }
        match claim_check(&self.state, at, indoors, zombies_near, &cfg) {
            Ok(()) => match self.state.add(at, cfg.max_claims) {
                Some(_) => Self::fill(
                    &cfg.prompts.claimed,
                    &[
                        ("count", self.state.len().to_string()),
                        ("max", cfg.max_claims.to_string()),
                    ],
                ),
                None => Self::fill(&cfg.prompts.full, &[("max", cfg.max_claims.to_string())]),
            },
            Err(ClaimBlock::NotIndoors) => cfg.prompts.not_indoors.clone(),
            Err(ClaimBlock::ZombiesNear(near)) => Self::fill(
                &cfg.prompts.zombies_near,
                &[
                    ("count", near.to_string()),
                    ("radius", format!("{:.0}", cfg.claim_radius_m)),
                ],
            ),
            Err(ClaimBlock::Full) => {
                Self::fill(&cfg.prompts.full, &[("max", cfg.max_claims.to_string())])
            }
            Err(ClaimBlock::AlreadyClaimed) => cfg.prompts.already.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    #[test]
    fn claims_place_needs_indoors_and_a_clear_building() {
        let mut p = ClaimsPlay::load();
        let text = p.try_claim(Vec3::ZERO, false, 0);
        assert!(text.contains("inside"), "outside: {text}");
        let text = p.try_claim(Vec3::ZERO, true, 2);
        assert!(text.contains('2'), "zombies: {text}");
        assert!(p.state.is_empty());
        p.try_claim(Vec3::ZERO, true, 0);
        assert_eq!(p.state.len(), 1);
    }

    #[test]
    fn claims_place_releases_inside_a_claim() {
        let mut p = ClaimsPlay::load();
        p.state.add(Vec3::new(10.0, 0.0, 10.0), 3).expect("claim");
        p.try_claim(Vec3::new(10.5, 0.0, 10.0), true, 0);
        assert!(p.state.is_empty());
    }

    #[test]
    fn claims_place_stops_at_the_max() {
        let mut p = ClaimsPlay::load();
        for i in 0..3 {
            assert!(p.state.add(Vec3::new(i as f32 * 50.0, 0.0, 0.0), 3).is_some());
        }
        let text = p.try_claim(Vec3::new(500.0, 0.0, 0.0), true, 0);
        assert!(text.contains('3'), "full: {text}");
        assert_eq!(p.state.len(), 3);
    }
}
