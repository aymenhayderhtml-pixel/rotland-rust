//! What a running world event changes in the game, as plain numbers.

use super::config::EventDef;

/// The effect numbers of one running event (neutral when no event runs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EventEffects {
    /// Acid rain damage per second to an exposed player.
    pub acid_damage_per_second: f32,
    /// Fuel price multiplier.
    pub fuel_price_mult: f32,
    /// Fuel loot multiplier.
    pub fuel_loot_mult: f32,
    /// Trader price multiplier.
    pub trader_price_mult: f32,
    /// Trader restock multiplier.
    pub trader_stock_mult: f32,
    /// Night zombie speed multiplier.
    pub zombie_speed_mult: f32,
    /// Night zombie spawn multiplier.
    pub zombie_spawn_mult: f32,
    /// Extra members for the nearest mega herd.
    pub mega_herd_extra: u32,
}

impl Default for EventEffects {
    fn default() -> Self {
        Self {
            acid_damage_per_second: 0.0,
            fuel_price_mult: 1.0,
            fuel_loot_mult: 1.0,
            trader_price_mult: 1.0,
            trader_stock_mult: 1.0,
            zombie_speed_mult: 1.0,
            zombie_spawn_mult: 1.0,
            mega_herd_extra: 0,
        }
    }
}

impl EventEffects {
    /// Nothing running: every multiplier is 1 and no damage.
    pub fn none() -> Self {
        Self::default()
    }

    /// The effects of one event definition.
    pub fn of(def: &EventDef) -> Self {
        Self {
            acid_damage_per_second: def.acid_damage_per_second.max(0.0),
            fuel_price_mult: def.fuel_price_mult.max(0.0),
            fuel_loot_mult: def.fuel_loot_mult.max(0.0),
            trader_price_mult: def.trader_price_mult.max(0.0),
            trader_stock_mult: def.trader_stock_mult.max(0.0),
            zombie_speed_mult: def.zombie_speed_mult.max(0.0),
            zombie_spawn_mult: def.zombie_spawn_mult.max(0.0),
            mega_herd_extra: def.mega_herd_extra,
        }
    }

    /// Speed and spawn multipliers for zombies, applied only at night.
    pub fn night_zombie(&self, night: bool) -> (f32, f32) {
        if night {
            (self.zombie_speed_mult, self.zombie_spawn_mult)
        } else {
            (1.0, 1.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_events::WorldEventsConfig;

    fn config() -> WorldEventsConfig {
        WorldEventsConfig::from_json(
            r#"{
                "everyDaysMin": 2, "everyDaysMax": 3,
                "durationDaysMin": 1, "durationDaysMax": 2,
                "firstEventDay": 2, "bannerSeconds": 5.0,
                "events": [
                    { "id": "acid", "weight": 1, "title": "Acid Rain", "hudText": "h", "journalText": "j",
                      "acidDamagePerSecond": 2.5 },
                    { "id": "fuel", "weight": 1, "title": "Fuel Drought", "hudText": "h", "journalText": "j",
                      "fuelPriceMult": 3.0, "fuelLootMult": 0.5 },
                    { "id": "boom", "weight": 1, "title": "Trader Boom", "hudText": "h", "journalText": "j",
                      "traderPriceMult": 0.7, "traderStockMult": 1.5 },
                    { "id": "nights", "weight": 1, "title": "Aggressive Nights", "hudText": "h", "journalText": "j",
                      "zombieSpeedMult": 1.3, "zombieSpawnMult": 1.6 },
                    { "id": "herd", "weight": 1, "title": "Mega Herd", "hudText": "h", "journalText": "j",
                      "megaHerdExtra": 40 }
                ]
            }"#,
        )
        .expect("test config")
    }

    #[test]
    fn event_effect_values_come_from_the_data() {
        let cfg = config();
        let acid = EventEffects::of(cfg.event("acid").unwrap());
        assert_eq!(acid.acid_damage_per_second, 2.5);
        assert_eq!(acid.trader_price_mult, 1.0, "unset fields stay neutral");

        let fuel = EventEffects::of(cfg.event("fuel").unwrap());
        assert_eq!(fuel.fuel_price_mult, 3.0);
        assert_eq!(fuel.fuel_loot_mult, 0.5);

        let boom = EventEffects::of(cfg.event("boom").unwrap());
        assert!((boom.trader_price_mult - 0.7).abs() < 1e-6);
        assert_eq!(boom.trader_stock_mult, 1.5);

        let herd = EventEffects::of(cfg.event("herd").unwrap());
        assert_eq!(herd.mega_herd_extra, 40);
    }

    #[test]
    fn night_zombie_multipliers_only_apply_at_night() {
        let cfg = config();
        let fx = EventEffects::of(cfg.event("nights").unwrap());
        assert_eq!(fx.night_zombie(true), (1.3, 1.6));
        assert_eq!(fx.night_zombie(false), (1.0, 1.0));
        assert_eq!(EventEffects::none().night_zombie(true), (1.0, 1.0));
    }
}
