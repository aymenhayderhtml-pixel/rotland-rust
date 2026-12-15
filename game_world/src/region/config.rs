//! Shape of data/region.json: the territories, who borders whom, and the daily-tick numbers.

use serde::Deserialize;

/// One territory on the region map.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerritoryDef {
    pub id: String,
    pub name: String,
    /// World x, z of the middle (metres).
    pub center: [f32; 2],
    pub radius: f32,
    /// "town", "city", "wild", "camp", ...
    pub kind: String,
    /// Faction id from data/factions.json, "player", "zombies" or "none".
    pub start_owner: String,
    pub population: u32,
}

/// data/region.json. W1-LOGIC adds the tick numbers as new fields (with serde defaults).
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegionConfig {
    pub territories: Vec<TerritoryDef>,
    /// Pairs of territory ids that touch.
    #[serde(default)]
    pub neighbours: Vec<[String; 2]>,
    #[serde(default = "d_food_per_worker")]
    pub food_per_worker: f32,
    #[serde(default = "d_food_per_person")]
    pub food_per_person: f32,
    #[serde(default = "d_horde_growth")]
    pub horde_growth: f32,
    #[serde(default = "d_horde_migrate_min")]
    pub horde_migrate_min: f32,
    #[serde(default = "d_horde_migrate_chance")]
    pub horde_migrate_chance: f32,
    #[serde(default = "d_horde_migrate_frac")]
    pub horde_migrate_frac: f32,
    #[serde(default = "d_threat_per_horde")]
    pub threat_per_horde: f32,
    #[serde(default = "d_defence_per_pop")]
    pub defence_per_pop: f32,
    #[serde(default = "d_defence_growth")]
    pub defence_growth: f32,
    #[serde(default = "d_threat_from_defence")]
    pub threat_from_defence: f32,
    #[serde(default = "d_takeover_chance")]
    pub takeover_chance: f32,
    #[serde(default = "d_takeover_spare_food")]
    pub takeover_spare_food: f32,
    #[serde(default = "d_takeover_spare_defence")]
    pub takeover_spare_defence: f32,
    #[serde(default = "d_takeover_max_horde")]
    pub takeover_max_horde: f32,
    #[serde(default = "d_overrun_horde_per_pop")]
    pub overrun_horde_per_pop: f32,
    /// Extra food per person per day under the "food" focus.
    #[serde(default = "d_focus_food_extra")]
    pub focus_food_extra: f32,
    /// Extra fraction of the defence target under the "defence" focus.
    #[serde(default = "d_focus_defence_mult")]
    pub focus_defence_mult: f32,
    /// Supplies added per day under the "scavenge" focus.
    #[serde(default = "d_focus_supplies")]
    pub focus_supplies: f32,
    /// Fraction of each focus bonus given by the "balanced" focus.
    #[serde(default = "d_focus_balanced_frac")]
    pub focus_balanced_frac: f32,
    /// Extra fraction a leader adds to the holding's focus bonus.
    #[serde(default = "d_leader_focus_bonus")]
    pub leader_focus_bonus: f32,
    /// Morale gained per day when the holding has food.
    #[serde(default = "d_morale_food_surplus")]
    pub morale_food_surplus: f32,
    /// Morale lost per day when the holding has no food.
    #[serde(default = "d_morale_hunger")]
    pub morale_hunger: f32,
    /// Morale gained per day when the holding has a leader.
    #[serde(default = "d_morale_leader")]
    pub morale_leader: f32,
    /// Morale lost per day when the holding has no leader.
    #[serde(default = "d_morale_no_leader")]
    pub morale_no_leader: f32,
    /// Morale lost per day per point of threat.
    #[serde(default = "d_morale_threat")]
    pub morale_threat: f32,
    /// Upper clamp for a player holding's morale.
    #[serde(default = "d_morale_max")]
    pub morale_max: f32,
    /// W7-BALANCE: the home camp territory id and the least defence it keeps (walls of the first days).
    #[serde(default = "d_home_territory")]
    pub home_territory: String,
    #[serde(default)]
    pub home_defence_floor: f32,
    /// v3 W3: squad travel, battle and mission numbers (data/region_squads.json).
    #[serde(default)]
    pub squads: SquadConfig,
}

/// data/region_squads.json: tuning for player squads (v3 W3).
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SquadConfig {
    /// Days of travel per map step (neighbour = 1 step).
    pub travel_days_per_step: u32,
    /// Furthest target allowed, in steps.
    pub max_target_steps: u32,
    /// Attack strength per squad member before the battle roll.
    pub attack_power_per_unit: f32,
    /// Battle roll spread: strength is multiplied by 1 +/- this value.
    pub roll_spread: f32,
    /// Fraction of squad lost per point of enemy/squad strength ratio when winning.
    pub win_loss_factor: f32,
    /// Minimum loss fraction when the squad loses (at ratio 1).
    pub lose_base_loss: f32,
    /// Extra loss fraction per point of ratio above 1 when losing.
    pub lose_extra_loss_per_ratio: f32,
    /// Zombie horde cut per attacking squad member on a win.
    pub horde_cut_per_unit: f32,
    /// Defence added per squad member while defending a holding.
    pub defend_power_per_unit: f32,
    /// Days a defend squad stays at the target before walking back.
    pub defend_days: u32,
    /// Days a scout mission keeps the target revealed.
    pub scout_reveal_days: i32,
}

// data: region_squads.json
impl Default for SquadConfig {
    fn default() -> Self {
        Self {
            travel_days_per_step: 1,
            max_target_steps: 2,
            attack_power_per_unit: 1.0,
            roll_spread: 0.2,
            win_loss_factor: 0.5,
            lose_base_loss: 0.5,
            lose_extra_loss_per_ratio: 0.25,
            horde_cut_per_unit: 1.0,
            defend_power_per_unit: 0.5,
            defend_days: 3,
            scout_reveal_days: 3,
        }
    }
}

fn d_food_per_worker() -> f32 { 0.25 }
fn d_food_per_person() -> f32 { 0.10 }
fn d_horde_growth() -> f32 { 0.50 }
fn d_horde_migrate_min() -> f32 { 6.0 }
fn d_horde_migrate_chance() -> f32 { 0.15 }
fn d_horde_migrate_frac() -> f32 { 0.50 }
fn d_threat_per_horde() -> f32 { 0.004 }
fn d_defence_per_pop() -> f32 { 0.08 }
fn d_defence_growth() -> f32 { 0.25 }
fn d_threat_from_defence() -> f32 { 0.08 }
fn d_takeover_chance() -> f32 { 0.05 }
fn d_takeover_spare_food() -> f32 { 25.0 }
fn d_takeover_spare_defence() -> f32 { 0.80 }
fn d_takeover_max_horde() -> f32 { 6.0 }
fn d_overrun_horde_per_pop() -> f32 { 0.50 }
fn d_focus_food_extra() -> f32 { 0.20 }
fn d_focus_defence_mult() -> f32 { 1.0 }
fn d_focus_supplies() -> f32 { 1.0 }
fn d_focus_balanced_frac() -> f32 { 0.25 }
fn d_leader_focus_bonus() -> f32 { 0.25 }
fn d_morale_food_surplus() -> f32 { 1.0 }
fn d_morale_hunger() -> f32 { 4.0 }
fn d_morale_leader() -> f32 { 1.0 }
fn d_morale_no_leader() -> f32 { 1.0 }
fn d_morale_threat() -> f32 { 10.0 }
fn d_morale_max() -> f32 { 100.0 }
fn d_home_territory() -> String { "camp".into() }

impl RegionConfig {
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("region.json: {e}"))
    }

    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/region.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut cfg = Self::from_json(&text)?;
        let squad_path = paths::repo_path("data/region_squads.json");
        let squad_text = std::fs::read_to_string(&squad_path)
            .map_err(|e| format!("{}: {e}", squad_path.display()))?;
        cfg.squads = serde_json::from_str(&squad_text)
            .map_err(|e| format!("region_squads.json: {e}"))?;
        Ok(cfg)
    }

    pub fn territory(&self, id: &str) -> Option<&TerritoryDef> {
        self.territories.iter().find(|t| t.id == id)
    }
}
