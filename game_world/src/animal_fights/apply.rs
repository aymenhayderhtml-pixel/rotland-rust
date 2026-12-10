//! Applies the fight plan to the live animal simulation.

use glam::Vec3;

use game_core::damage::DamageInfo;

use crate::animals::{AnimalState, Animals};

use super::fight::{AnimalFightHit, AnimalFights, AnimalRow};

impl AnimalFights {
    /// One frame: plans a fight tick (every `checkInterval`) and applies the animal side
    /// (damage and flee). Returns the hits on zombies: the caller applies them to the zombies.
    pub fn update(
        &mut self,
        dt: f32,
        player: Vec3,
        animals: &mut Animals,
        zombies: &[(u64, Vec3, bool)],
    ) -> Vec<AnimalFightHit> {
        if !self.ready(dt) {
            return Vec::new();
        }
        let frame = {
            let rows: Vec<AnimalRow<'_>> = animals
                .list
                .iter()
                .filter(|a| !a.retired)
                .map(|a| AnimalRow {
                    id: a.id,
                    species: a.species_id.as_str(),
                    position: a.position,
                    dead: a.is_dead(),
                })
                .collect();
            self.plan(player, &rows, zombies)
        };
        for hit in frame.hits.iter().filter(|h| !h.by_predator) {
            let mut damage = DamageInfo::new(hit.damage);
            damage.hit_point = hit.hit_point;
            damage.damage_type = "zombie".into();
            animals.hit(hit.animal_id, damage, hit.knockback);
        }
        for (animal_id, threat) in frame.flee {
            flee_animal(animals, animal_id, threat);
        }
        frame.hits.into_iter().filter(|h| h.by_predator).collect()
    }
}

/// Startles one animal away from a zombie. A dangerous species would charge on `react`, so the
/// alert is started directly (the same `start_alert` a noise uses).
fn flee_animal(animals: &mut Animals, id: u64, threat: Vec3) {
    let behaviour = animals.config.behaviour.clone();
    if let Some(a) = animals.list.iter_mut().find(|a| a.id == id)
        && a.ai.state == AnimalState::Calm
    {
        let _ = a.ai.start_alert(threat, false, &a.species_data, &behaviour);
    }
}
