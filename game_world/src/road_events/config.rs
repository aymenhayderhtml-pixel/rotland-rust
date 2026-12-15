//! The roadside event numbers, read from `data/road_events.json`.

use serde::{Deserialize, Serialize};

/// What a roadside event does once it fires.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RoadEventKind {
    /// Only a message, nothing spawns.
    #[default]
    Message,
    /// Loot lands on the road a little ahead of the player.
    DropAhead,
    /// Items land at the player's feet (a reward for a good deed).
    DropAtPlayer,
    /// A group of zombies comes up the road ahead.
    Zombies,
    /// A wounded stray dog waits ahead; E adopts it with food.
    WoundedDog,
    /// A survivor waits ahead; E gives food for reputation and an item.
    Survivor,
    /// Raiders come out of cover ahead.
    Raiders,
}

/// One item an event may drop: a count in `min..=max`, rolled with its own chance.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RoadDrop {
    /// Item id from `data/items.json`.
    pub item: String,
    /// Fewest copies dropped.
    pub min: u32,
    /// Most copies dropped.
    pub max: u32,
    /// Chance the item drops at all (0..=1).
    pub chance: f32,
}

/// One roadside event definition.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RoadEventDef {
    /// Unique id, also the key stored in the save ("seen" list).
    pub id: String,
    /// What it does.
    pub kind: RoadEventKind,
    /// Short title shown in front of the text.
    pub title: String,
    /// The HUD line.
    pub text: String,
    /// Relative chance when picked among the events not seen yet.
    pub weight: f32,
    /// Zombie kind for `zombies` events (e.g. "walker").
    pub zombie: String,
    /// How many zombies or the loot count for `zombies`.
    pub count: u32,
    /// Items for the drop kinds.
    pub drops: Vec<RoadDrop>,
    /// Survivor event: the item the survivor asks for.
    pub food: String,
    /// Survivor event: the faction that gains reputation.
    pub faction: String,
    /// Survivor event: reputation gained when the survivor is fed.
    pub rep: i32,
}

/// Root data shape of `data/road_events.json`.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RoadEventsConfig {
    /// Metres of road walked or driven between two rolls.
    pub distance_per_roll_m: f32,
    /// Chance that a roll fires an event at all.
    pub roll_chance: f32,
    /// How far ahead along the road loot and zombies appear.
    pub spawn_ahead_m: f32,
    /// How long the HUD line stays up (seconds).
    pub hud_seconds: f32,
    /// Every roadside event.
    pub events: Vec<RoadEventDef>,
}

impl RoadEventsConfig {
    /// Parses and checks JSON text.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads `data/road_events.json` from the repository path.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/road_events.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Checks every number and id.
    pub fn validate(&self) -> Result<(), String> {
        if self.distance_per_roll_m <= 0.0 {
            return Err("distance_per_roll_m must be > 0".into());
        }
        if !(0.0..=1.0).contains(&self.roll_chance) {
            return Err("roll_chance must be 0..=1".into());
        }
        if self.events.is_empty() {
            return Err("no road events".into());
        }
        let mut ids = std::collections::HashSet::new();
        for ev in &self.events {
            if ev.id.is_empty() || !ids.insert(ev.id.as_str()) {
                return Err(format!("bad or duplicate road event id '{}'", ev.id));
            }
            if ev.weight < 0.0 {
                return Err(format!("{}: weight < 0", ev.id));
            }
            if ev.kind == RoadEventKind::Zombies && ev.zombie.is_empty() {
                return Err(format!("{}: zombies event needs a zombie kind", ev.id));
            }
            if ev.kind == RoadEventKind::Survivor && ev.food.is_empty() {
                return Err(format!("{}: survivor event needs a food item", ev.id));
            }
            if ev.kind == RoadEventKind::Raiders && ev.count == 0 {
                return Err(format!("{}: raiders event needs a count", ev.id));
            }
            for d in &ev.drops {
                if d.min > d.max || !(0.0..=1.0).contains(&d.chance) {
                    return Err(format!("{}: bad drop for {}", ev.id, d.item));
                }
            }
        }
        Ok(())
    }
}
