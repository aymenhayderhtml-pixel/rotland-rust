//! Play-side statistics: camp, map, dogs, and profile.

use engine::GameStats;

use super::super::state::{ActorsState, PlaySide, WorldState};

/// Campfires, the dog and camp car, map progress, hints, and the camp's guards and solids.
pub fn play_state_stats(play: &PlaySide, world: &WorldState, actors: &ActorsState) -> GameStats {
    let mut s = GameStats::new();
    if let Some(play_state) = &play.play {
        s.insert(
            "campfires".into(),
            play_state.camp.campfires.campfires().len().into(),
        );
        if let Some(g) = actors.dogs.as_ref().and_then(|d| d.sim.dog()) {
            s.insert(
                "dogPosition".into(),
                format!("{:.2} {:.2} {:.2}", g.position().x, g.position().y, g.position().z).into(),
            );
            s.insert("dogClip".into(), g.current_clip().to_string().into());
        }
        if let Some(car) = actors.cars.as_ref().and_then(|c| c.get(game::CAMP_CAR_ID)) {
            let at = car.body.position;
            s.insert(
                "campCar".into(),
                format!(
                    "{:.2} {:.2} {:.2} {:.0}kmh fuel {:.1}",
                    at.x,
                    at.y,
                    at.z,
                    car.speed_kmh(),
                    car.tank.litres()
                )
                .into(),
            );
        }
        s.insert("mapChunks".into(), play_state.map.explore.chunk_count().into());
        s.insert("hint".into(), play.hint_text.clone().unwrap_or_default().into());
        s.insert("felledTrees".into(), world.trees.fallen.len().into());
        s.insert(
            "guardShots".into(),
            actors.camp_guards.as_ref().map_or(0, |g| g.total_shots_fired()).into(),
        );
        s.insert("parkedSolids".into(), actors.car_solids.count().into());
        s.insert("mapBuildings".into(), play_state.map.found.len().into());
        s.insert(
            "strayDogs".into(),
            actors.dogs.as_ref().map_or(0, |d| d.sim.strays().len()).into(),
        );
    }
    s
}

/// The player's profile, camp chat bubbles, and lit campfires.
pub fn play_camp_stats(actors: &ActorsState, play: &PlaySide) -> GameStats {
    let mut s = GameStats::new();
    if let Some(play_state) = &play.play {
        s.insert(
            "profile".into(),
            format!(
                "kills {} headshots {} deaths {} distance {:.0}",
                play_state.stats.kills(),
                play_state.stats.headshots(),
                play_state.stats.deaths(),
                play_state.stats.distance_metres()
            )
            .into(),
        );
        s.insert(
            "bubbles".into(),
            actors.camp_npcs.as_ref().map_or(0, |c| {
                c.director
                    .residents()
                    .iter()
                    .filter(|r| r.visible && r.bubble.is_saying())
                    .count()
            })
            .into(),
        );
        s.insert(
            "campChats".into(),
            actors.camp_npcs.as_ref().map_or(0, |c| c.director.chats().len()).into(),
        );
        s.insert(
            "campfiresLit".into(),
            play_state
                .camp
                .campfires
                .campfires()
                .iter()
                .filter(|f| f.is_lit())
                .count()
                .into(),
        );
    }
    s
}
