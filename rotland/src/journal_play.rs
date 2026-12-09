//! V10 P6: the auto journal's hooks. Once a frame it records what is near the player
//! (zombie kinds, animal species, ore rocks) and what changed (faction standing), unlocking
//! the matching entries of data/journal.json. Recipes unlock where a craft finishes
//! (`frame_world`).

use glam::Vec3;

use crate::app::state::{ActorsState, PlaySide, WorldState};

/// Flat (XZ) distance, so a zombie on a roof or a rock up a slope still counts as seen.
fn flat_dist(a: Vec3, b: Vec3) -> f32 {
    let d = Vec3::new(a.x - b.x, 0.0, a.z - b.z);
    d.length()
}

/// Unlocks the journal entries for what the player has seen or done this frame.
pub fn update(world: &WorldState, actors: &ActorsState, play: &mut PlaySide) {
    let Some(play_state) = play.play.as_mut() else {
        return;
    };
    let player = actors.player;

    // Zombie kinds and animal species: close enough to be seen.
    let zombie_metres = play_state.journal.see_zombie_metres();
    if let Some(zombies) = &actors.zombies {
        for zombie in &zombies.list {
            if !zombie.health.is_dead() && flat_dist(zombie.position, player) <= zombie_metres {
                play_state.journal.see_zombie(&zombie.kind);
            }
        }
    }
    let animal_metres = play_state.journal.see_animal_metres();
    if let Some(wildlife) = &actors.wildlife {
        for animal in &wildlife.sim.list {
            if !animal.retired
                && !animal.is_dead()
                && flat_dist(animal.position, player) <= animal_metres
            {
                play_state.journal.see_animal(&animal.species_id);
            }
        }
    }

    // Ore rocks: seen up close (mining them also unlocks them, through this same check).
    let ore_metres = play_state.journal.see_ore_metres();
    if let Some(ore) = &world.ore {
        for node in ore.nodes() {
            if flat_dist(node.position, player) <= ore_metres {
                play_state.journal.mine_ore(game::ore_key(node.ore));
            }
        }
    }

    // Factions: met once you walk into one of their towns, or once their standing changes
    // (trade, jobs, kills).
    if let Some(world_gen) = world.world_gen.as_ref()
        && let Some(town) = world_gen.town_at(player.x, player.z)
        && let Some(faction) = play_state.camp.factions_config.towns.get(&town.key)
    {
        play_state.journal.meet_faction(faction);
    }
    let met: Vec<String> = play_state
        .camp
        .factions_config
        .factions
        .iter()
        .filter(|f| play_state.camp.factions.rep(&f.id) != f.start_rep)
        .map(|f| f.id.clone())
        .collect();
    for id in met {
        play_state.journal.meet_faction(&id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_distance_ignores_height() {
        let a = Vec3::new(1.0, 0.0, 2.0);
        let b = Vec3::new(4.0, 50.0, 6.0);
        assert_eq!(flat_dist(a, b), 5.0);
    }
}
