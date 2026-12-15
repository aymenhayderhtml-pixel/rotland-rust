//! Where the story notes and tapes lie (V10 P3 RB): each note's position in data/main_quest.json
//! is in its inside world's own metres, so it is turned into world metres by that world's site,
//! exactly like the world's loot containers.

use glam::{Vec2, Vec3};
use game::main_quest::MainQuestConfig;
use world::LootSpot;

use crate::app::state::WorldState;
use crate::mine::MineWorld;

/// One story note in the world: which note it is, the model drawn and where it lies.
#[derive(Clone, Debug, PartialEq)]
pub struct StorySpot {
    pub note_id: String,
    pub model: String,
    pub scale: f32,
    pub position: Vec3,
    pub yaw: f32,
}

impl StorySpot {
    /// The note as an interactable spot (E reads it): a loot spot named `mq:<note id>` that draws
    /// no crate of its own, because the main quest draws the note prop.
    pub fn loot_spot(&self) -> LootSpot {
        let mut spot = LootSpot::new(
            format!("mq:{}", self.note_id),
            self.position,
            self.yaw,
            world::BiomeId::Plains, // never rolled: a story spot gives its own note
        );
        spot.model = Some(String::new());
        spot
    }
}

/// Every story note of the inside worlds in this session, in world metres. The mine lives in the
/// render state, so it is passed apart.
pub(crate) fn all_spots(config: &MainQuestConfig, world: &WorldState, mine: Option<&MineWorld>) -> Vec<StorySpot> {
    let mut out = Vec::new();
    if let Some(h) = &world.hospital {
        out.extend(spots_for(config, "hospital", |local| h.local_to_world(local)));
    }
    if let Some(s) = &world.sewers {
        out.extend(spots_for(config, "sewers", |local| s.local_to_world(local)));
    }
    if let Some(b) = &world.bunker {
        out.extend(spots_for(config, "bunker", |local| b.local_to_world(local)));
    }
    if let Some(m) = &world.mall {
        out.extend(spots_for(config, "mall", |local| m.local_to_world(local)));
    }
    if let Some(m) = mine {
        out.extend(spots_for(config, "mine", |local| m.local_to_world(local)));
    }
    out
}

/// The story notes of one inside world: `to_world` turns the data's local metres into world metres.
fn spots_for(config: &MainQuestConfig, world_id: &str, to_world: impl Fn(Vec3) -> Vec3) -> Vec<StorySpot> {
    config
        .acts
        .iter()
        .filter(|act| act.world == world_id)
        .flat_map(|act| act.notes.iter())
        .map(|note| StorySpot {
            note_id: note.id.clone(),
            model: config.note_prop(note).to_string(),
            scale: config.props.scale,
            position: to_world(Vec3::from_array(note.pos)),
            // A sheet on the floor reads the same from every side.
            yaw: 0.0,
        })
        .collect()
}

/// The map position of an inside world (its entrance), for the pin an act leaves.
pub fn pin_position(world: &WorldState, mine: Option<&MineWorld>, world_id: &str) -> Option<Vec2> {
    let at = match world_id {
        "hospital" => world.hospital.as_ref()?.inside().portal,
        "sewers" => world.sewers.as_ref()?.inside().portal,
        "bunker" => world.bunker.as_ref()?.inside().portal,
        "mall" => world.mall.as_ref()?.inside().portal,
        "mine" => mine?.inside().portal,
        _ => return None,
    };
    Some(Vec2::new(at.x, at.z))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_positions_use_the_world_frame() {
        let config = MainQuestConfig::from_repo().expect("data/main_quest.json");
        let offset = Vec3::new(100.0, 5.0, -40.0);
        let spots = spots_for(&config, "hospital", |local| local + offset);
        assert_eq!(spots.len(), 3);
        let note = &config.acts[0].notes[0];
        assert_eq!(spots[0].note_id, note.id);
        assert_eq!(spots[0].position, Vec3::from_array(note.pos) + offset);
        assert!(spots.iter().all(|s| s.scale > 0.0 && !s.model.is_empty()));
        assert_eq!(spots[0].loot_spot().crate_id, format!("mq:{}", note.id));
    }

    #[test]
    fn an_unknown_world_has_no_notes() {
        let config = MainQuestConfig::from_repo().expect("data/main_quest.json");
        assert!(spots_for(&config, "nowhere", |local| local).is_empty());
    }
}
