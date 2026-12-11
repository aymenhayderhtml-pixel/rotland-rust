//! World aging wiring (V10 W6): holds the aging config and the highest day seen, ticks it once
//! per game day (toast line), and answers lamp / vine / fresh-food questions for the draw and
//! loot side. The rules live in `game_camp::world_aging`.

use game::world_aging::{
    fresh_food_chance, journal_line, lamp_is_dead, vine_strips, VineStrip, WallSpot, WorldAgingConfig, WorldAgingSave,
};

/// Runtime state kept on `PlaySide` (`world_aging`).
#[derive(Debug, Default)]
pub struct WorldAgingState {
    cfg: Option<WorldAgingConfig>,
    save: WorldAgingSave,
    last_day: i32,
}

impl WorldAgingState {
    /// Loads `data/world_aging.json`; a broken file turns the aging off (no crash).
    pub fn new() -> Self {
        let cfg = WorldAgingConfig::from_repo().map_err(|e| log::warn!("data/world_aging.json: {e}")).ok();
        Self { cfg, save: WorldAgingSave::default(), last_day: 0 }
    }

    /// Restores the highest day seen (old saves have no key: day 0).
    pub fn load_from_save(&mut self, value: &serde_json::Value) {
        if let Ok(save) = serde_json::from_value::<WorldAgingSave>(value.clone()) {
            self.last_day = save.highest_day;
            self.save = save;
        }
    }

    /// The save block stored under `world_aging`.
    pub fn to_save(&self) -> serde_json::Value {
        serde_json::to_value(&self.save).unwrap_or(serde_json::Value::Null)
    }

    /// Once per frame with the game day. Returns the "World age" line on the first frame of a new day.
    pub fn tick(&mut self, day: i32) -> Option<String> {
        if self.cfg.is_none() || day <= self.last_day {
            return None;
        }
        self.last_day = day;
        self.save.observe(day);
        Some(journal_line(day))
    }

    /// The day the world is at (never lower than the last day seen).
    pub fn day(&self) -> i32 {
        self.last_day.max(1)
    }

    /// True when the street or house lamp at `pos` is dead for good on the current day.
    pub fn lamp_dead(&self, pos: [f32; 3]) -> bool {
        self.cfg.as_ref().is_some_and(|cfg| lamp_is_dead(cfg, pos[0], pos[2], self.day()))
    }

    /// Vine strips to draw on the current day for the given wall spots.
    pub fn vines(&self, walls: &[WallSpot]) -> Vec<VineStrip> {
        self.cfg.as_ref().map(|cfg| vine_strips(cfg, self.day(), walls)).unwrap_or_default()
    }

    /// Chance that loot keeps fresh food, given its base chance.
    pub fn fresh_food(&self, base: f32) -> f32 {
        self.cfg.as_ref().map_or(base, |cfg| fresh_food_chance(cfg, base, self.day()))
    }
}
