//! Species with `fleesZombies` run from live zombies nearby, the same way they run from a noise (R93).

use glam::Vec3;

use super::ai::{AnimalAI, AnimalAIOutput};
use super::config::{AnimalBehaviourData, AnimalSpeciesData};
use super::motion::AnimalMotion;

/// Position of the nearest live zombie within `range` metres (flat distance) of `pos`.
/// `zombies` is (id, position, is_dead); dead zombies are ignored.
pub fn nearest_live_zombie(pos: Vec3, range: f32, zombies: &[(u64, Vec3, bool)]) -> Option<Vec3> {
    zombies
        .iter()
        .filter(|(_, _, dead)| !*dead)
        .map(|(_, zp, _)| (AnimalMotion::flat(*zp - pos).length(), *zp))
        .filter(|(d, _)| *d <= range)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, zp)| zp)
}

/// Startles a calm animal when a live zombie is within its sense range, as if a noise came from it.
/// Returns None for species without `fleesZombies`, animals that are not calm, or no zombie near.
pub fn flee_from_zombies(
    ai: &mut AnimalAI,
    pos: Vec3,
    sp: &AnimalSpeciesData,
    b: &AnimalBehaviourData,
    zombies: &[(u64, Vec3, bool)],
) -> Option<AnimalAIOutput> {
    if !sp.flees_zombies {
        return None;
    }
    let zombie = nearest_live_zombie(pos, sp.zombie_sense_range, zombies)?;
    ai.react(zombie, false, sp, b)
}
