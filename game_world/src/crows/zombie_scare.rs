//! Crows startle when a live zombie comes close, the same way they startle for the player (R93).

use glam::Vec3;

/// Position of the nearest live zombie within `radius` metres of the perch, if any.
/// `zombies` holds live zombie positions only (the caller drops dead ones).
pub fn zombie_startle_from(perch: Vec3, zombies: &[Vec3], radius: f32) -> Option<Vec3> {
    let r_sq = radius * radius;
    zombies
        .iter()
        .map(|z| (perch.distance_squared(*z), *z))
        .filter(|(d_sq, _)| *d_sq <= r_sq)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, z)| z)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_zombie_in_radius_wins() {
        let perch = Vec3::ZERO;
        let zombies = [Vec3::new(9.0, 0.0, 0.0), Vec3::new(4.0, 0.0, 0.0), Vec3::new(30.0, 0.0, 0.0)];
        assert_eq!(zombie_startle_from(perch, &zombies, 15.0), Some(Vec3::new(4.0, 0.0, 0.0)));
        assert_eq!(zombie_startle_from(perch, &zombies[2..], 15.0), None);
        assert_eq!(zombie_startle_from(perch, &[], 15.0), None);
    }
}
