//! Region / danger-tier entry banner state machine.
//!
//! Checks the player's biome & tier twice a second with a 3 s hysteresis cooldown
//! so borders do not flicker, and shows a 3 s centre-top banner on transitions.

mod state;
mod tracker;

pub use tracker::RegionBannerTracker;

#[cfg(test)]
mod tests {
    use super::*;
    use world::BiomeId;
    use world::biome::layout::BiomeSample;

    fn core_sample(biome: BiomeId) -> BiomeSample {
        BiomeSample {
            primary: biome,
            secondary: biome,
            blend: 0.0,
            outer: 0.0,
            tier: 0,
        }
    }

    fn outer_sample(biome: BiomeId, tier: u8) -> BiomeSample {
        BiomeSample {
            primary: biome,
            secondary: biome,
            blend: 0.0,
            outer: 1.0,
            tier,
        }
    }

    fn display_name(id: BiomeId) -> String {
        match id {
            BiomeId::Plains => "Plains",
            BiomeId::Forest => "Forest",
            BiomeId::Desert => "Desert",
            BiomeId::Snow => "Snow",
            BiomeId::Swamp => "Swamp",
            BiomeId::Mountains => "Mountains",
            BiomeId::Badlands => "Badlands",
            BiomeId::CoastalCliffs => "Coastal Cliffs",
            BiomeId::Taiga => "Taiga",
            BiomeId::BirchWoods => "Birch Woods",
        }
        .to_string()
    }

    #[test]
    fn no_banner_on_start_or_between_core_biomes() {
        let mut tracker = RegionBannerTracker::default();
        tracker.update(
            0.016,
            || core_sample(BiomeId::Plains),
            display_name,
            || None,
            || None,
        );
        assert!(tracker.active().is_none());

        for _ in 0..10 {
            tracker.update(
                0.5,
                || core_sample(BiomeId::Forest),
                display_name,
                || None,
                || None,
            );
            assert!(tracker.active().is_none());
        }
    }

    #[test]
    fn entering_outer_biome_shows_banner_and_danger_for_tier_2_plus() {
        let mut tracker = RegionBannerTracker::default();
        tracker.update(
            0.016,
            || core_sample(BiomeId::Plains),
            display_name,
            || None,
            || None,
        );

        // Before 0.5 s check interval, no sample is taken.
        tracker.update(
            0.25,
            || outer_sample(BiomeId::Desert, 1),
            display_name,
            || None,
            || None,
        );
        assert!(tracker.active().is_none());

        // Crossing 0.5 s triggers tier 1 Desert banner (no Danger line).
        tracker.update(
            0.3,
            || outer_sample(BiomeId::Desert, 1),
            display_name,
            || None,
            || None,
        );
        let b1 = tracker.active().expect("desert tier 1 banner");
        assert_eq!(b1.title, "Entering: Desert");
        assert_eq!(b1.subtitle, None);

        // Wait past 3 s hysteresis and enter tier 3.
        tracker.update(
            3.5,
            || outer_sample(BiomeId::Desert, 3),
            display_name,
            || None,
            || None,
        );
        let b2 = tracker.active().expect("desert tier 3 banner");
        assert_eq!(b2.title, "Entering: Desert");
        assert_eq!(b2.subtitle.as_deref(), Some("Danger 3"));
    }

    #[test]
    fn hysteresis_blocks_border_flicker_and_return_to_core_shows_home_lands() {
        let mut tracker = RegionBannerTracker::default();
        tracker.update(
            0.016,
            || core_sample(BiomeId::Plains),
            display_name,
            || None,
            || None,
        );
        tracker.update(
            0.5,
            || outer_sample(BiomeId::Snow, 2),
            display_name,
            || None,
            || None,
        );
        assert_eq!(tracker.active().unwrap().title, "Entering: Snow");

        // Stepping back into core within 3 s hysteresis does not replace the banner.
        tracker.update(
            1.0,
            || core_sample(BiomeId::Plains),
            display_name,
            || None,
            || None,
        );
        assert_eq!(tracker.active().unwrap().title, "Entering: Snow");

        // After 3 s total, banner expires and hysteresis clears -> returning to core announces it.
        tracker.update(
            2.1,
            || core_sample(BiomeId::Plains),
            display_name,
            || None,
            || None,
        );
        let back = tracker.active().expect("back in home lands");
        assert_eq!(back.title, "Back in home lands");
        assert_eq!(back.subtitle, None);

        // After 3 s display time, banner disappears.
        tracker.update(
            3.0,
            || core_sample(BiomeId::Plains),
            display_name,
            || None,
            || None,
        );
        assert!(tracker.active().is_none());
    }

    #[test]
    fn entering_town_shows_banner_and_leaving_shows_nothing() {
        let mut tracker = RegionBannerTracker::default();
        tracker.update(
            0.016,
            || outer_sample(BiomeId::Desert, 2),
            display_name,
            || None,
            || None,
        );
        assert!(tracker.active().is_none());

        tracker.update(
            0.5,
            || outer_sample(BiomeId::Desert, 2),
            display_name,
            || Some("Dusthollow".to_string()),
            || None,
        );
        let b = tracker.active().expect("town banner");
        assert_eq!(b.title, "Entering: Dusthollow");
        assert_eq!(b.subtitle.as_deref(), Some("Danger 2"));

        // Wait for banner & hysteresis to expire, then leave town -> no banner.
        tracker.update(
            3.5,
            || outer_sample(BiomeId::Desert, 2),
            display_name,
            || Some("Dusthollow".to_string()),
            || None,
        );
        assert!(tracker.active().is_none());

        tracker.update(
            0.5,
            || outer_sample(BiomeId::Desert, 2),
            display_name,
            || None,
            || None,
        );
        assert!(tracker.active().is_none());
    }

    #[test]
    fn entering_new_halden_shows_its_banner_and_holds_through_hysteresis() {
        let mut tracker = RegionBannerTracker::default();
        tracker.update(
            0.016,
            || core_sample(BiomeId::Swamp),
            display_name,
            || None,
            || None,
        );
        tracker.update(
            0.5,
            || outer_sample(BiomeId::Swamp, 2),
            display_name,
            || None,
            || Some("New Halden".to_string()),
        );
        let b = tracker.active().expect("metro banner");
        assert_eq!(b.title, "Entering: New Halden");
        assert_eq!(b.subtitle.as_deref(), Some("Danger 2"));

        // Stepping out inside the 3 s hysteresis keeps the banner on screen.
        tracker.update(
            1.0,
            || outer_sample(BiomeId::Swamp, 2),
            display_name,
            || None,
            || None,
        );
        assert_eq!(tracker.active().unwrap().title, "Entering: New Halden");
    }

    #[test]
    fn leaving_new_halden_shows_nothing() {
        let mut tracker = RegionBannerTracker::default();
        tracker.update(
            0.016,
            || core_sample(BiomeId::Swamp),
            display_name,
            || None,
            || None,
        );
        tracker.update(
            0.5,
            || outer_sample(BiomeId::Swamp, 1),
            display_name,
            || None,
            || Some("New Halden".to_string()),
        );
        tracker.update(
            3.5,
            || outer_sample(BiomeId::Swamp, 1),
            display_name,
            || None,
            || Some("New Halden".to_string()),
        );
        assert!(tracker.active().is_none());

        tracker.update(
            0.5,
            || outer_sample(BiomeId::Swamp, 1),
            display_name,
            || None,
            || None,
        );
        assert!(tracker.active().is_none());
    }
}
