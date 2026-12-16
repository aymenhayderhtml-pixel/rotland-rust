//! The camp's systems around the player: wallet, bank, trader stock, skills, bounties and the world's
//! difficulty. Kept together so play.rs and the save code each touch one thing.

use std::sync::Arc;

use glam::Vec3;

/// How far in front of the player a bed can be used.
const BED_REACH: f32 = 2.5;

use crate::camp_ui::CampAction;
use game::camp_upgrades::{CampEffects, CampUpgradeState, CampUpgradesConfig, UpgradeLine};
use game::{FarmManager, FarmRules, Bank, BountyManager, CancelReason, CraftUpdate, CraftingSystem, RecipeRegistry, DeathRule, DifficultyConfigData, DifficultySettings, EconomyConfigData, Inventory, ItemRegistry, SkillSystem, TraderStock, Wallet};

#[path = "guild_play.rs"]
pub mod guild_play;
pub use guild_play::GuildPlay;

#[path = "camp_upgrade_view.rs"]
pub mod camp_upgrade_view;
pub use camp_upgrade_view::CampUpgradeView;

mod actions;
mod nights;
mod persist;
mod upgrades;


pub struct Camp {
    pub economy: EconomyConfigData,
    pub wallet: Wallet,
    pub bank: Bank,
    pub trader: TraderStock,
    pub gunsmith_config: game::GunsmithConfig,
    pub gunsmith: game::GunsmithStock,
    pub skills: SkillSystem,
    pub bounties: BountyManager,
    pub difficulty_config: DifficultyConfigData,
    pub difficulty: DifficultySettings,
    /// The profession, traits and sandbox this world started with (V10 P2, save key `profession`).
    pub profession: game::professions::ProfessionState,
    pub recipes: RecipeRegistry,
    pub crafting: CraftingSystem,
    /// Beds in the camp and the player's fields.
    pub farm: FarmManager,
    /// The camp's fire and the ones the player placed (Godot WorldState "campfires").
    pub campfires: game::CampfireManager,
    /// Placed workstations and their crafting queues (V10-W3 B5). Saved under "workstations".
    pub workstations: game::workstations::WorkstationManager,
    /// Settlements visited and respawn camp tracking (Godot: SettlementWatcher).
    pub settlements: game::SettlementWatcher,
    /// Camp upgrade progression (walls, guards, workshop, traders).
    pub upgrades: CampUpgradeState,
    pub upgrades_config: CampUpgradesConfig,
    /// Visual and collider representation of camp upgrades in the 3D world.
    pub upgrade_view: CampUpgradeView,
    /// Camp nights: probes, sieges, warning, breach (R58).
    pub nights: game::camp_nights::CampNights,
    /// The guild: task board, recruits and guild shop (camp board Guild tab).
    pub guild: GuildPlay,
    /// Where the player stands (set each frame): campfire recipes need a lit fire near.
    pub player_at: Vec3,
    /// Radio Distress: rescue calls on offer and accepted (R60-06).
    pub distress: game::distress::DistressState,
    /// The radio settings the distress state was built with (accept limit for messages).
    pub distress_config: game::distress::DistressConfig,
    /// Faction reputation (V10 N1). Saved under "factions".
    pub factions: game::factions::FactionState,
    pub factions_config: game::factions::FactionsConfig,
    /// Living world (R95): town food, threat and caravans. Saved under "livingWorld".
    pub living: game::LivingWorld,
    pub living_cfg: game::LivingConfig,
    pub threat_cfg: game::ThreatConfig,
    /// The last living-world message (caravan arrived, town overrun), for the status line.
    pub living_note: Option<String>,
}

impl Camp {

    pub fn new(seed: i32, items: Arc<ItemRegistry>) -> Result<Self, String> {
        let economy = EconomyConfigData::from_repo().map_err(|e| format!("data/economy.json: {e:?}"))?;
        let gunsmith_config = game::GunsmithConfig::from_repo().map_err(|e| format!("data/gunsmith.json: {e}"))?;
        let gunsmith = game::GunsmithStock::new(&gunsmith_config);
        let difficulty_config = DifficultyConfigData::from_repo().map_err(|e| format!("data/difficulty.json: {e}"))?;
        let upgrades_config = CampUpgradesConfig::load_default().map_err(|e| format!("data/camp_upgrades.json: {e}"))?;
        let nights_config = game::camp_nights::CampNightsConfig::from_repo().map_err(|e| format!("data/camp_nights.json: {e}"))?;
        let distress_config = game::distress::DistressConfig::from_repo().unwrap_or_else(|e| {
            log::warn!("data/jobs.json not loaded, using default radio call settings: {e:?}");
            game::distress::DistressConfig::default()
        });
        let living_cfg = game::LivingConfig::from_repo().map_err(|e| format!("data/living_world.json: {e}"))?;
        let threat_cfg = game::ThreatConfig::from_repo().map_err(|e| format!("data/town_threat.json: {e}"))?;
        let factions_config = game::factions::FactionsConfig::from_repo().unwrap_or_else(|e| {
            log::warn!("data/factions.json not loaded, factions off: {e}");
            game::factions::FactionsConfig::default()
        });
        let mut upgrades = CampUpgradeState::default();
        if let Some(levels) = camp_upgrade_view::override_levels() {
            upgrades.walls_level = levels.walls;
            upgrades.guards_level = levels.guards;
            upgrades.workshop_level = levels.workshop;
            upgrades.traders_level = levels.traders;
            upgrades.gunsmith_level = levels.gunsmith;
            fill_override_walls(&mut upgrades, &upgrades_config);
        }
        let mut trader = TraderStock::new(&economy);
        trader.set_supply_demand(&economy.supply_demand);
        Ok(Self {
            wallet: Wallet::new(economy.start_dollars),
            bank: Bank::with_slots_and_registry(economy.bank_slots, items),
            trader,
            gunsmith_config,
            gunsmith,
            skills: SkillSystem::from_repo().map_err(|e| format!("data/skills.json: {e}"))?,
            bounties: BountyManager::from_repo(seed).map_err(|e| format!("data/bounties.json: {e:?}"))?,
            difficulty: DifficultySettings::default_preset(&difficulty_config),
            profession: game::professions::ProfessionState::new(),
            recipes: RecipeRegistry::from_repo().map_err(|e| format!("data/recipes.json: {e:?}"))?,
            crafting: CraftingSystem::new(),
            farm: FarmManager::from_repo().map_err(|e| format!("data/farming.json: {e:?}"))?,
            campfires: game::CampfireManager::new(),
            workstations: game::workstations::WorkstationManager::from_repo().unwrap_or_else(|e| {
                log::warn!("data/workstations.json not loaded, workstations off: {e}");
                game::workstations::WorkstationManager::default()
            }),
            settlements: game::SettlementWatcher::new(),
            upgrades,
            upgrades_config,
            upgrade_view: CampUpgradeView::default(),
            nights: game::camp_nights::CampNights::new(nights_config),
            guild: GuildPlay::new(seed),
            player_at: Vec3::ZERO,
            distress: game::distress::DistressState::new(distress_config.clone()),
            distress_config,
            factions: game::factions::FactionState::new(&factions_config),
            factions_config,
            living: game::LivingWorld::new(&living_cfg, &threat_cfg),
            living_cfg,
            threat_cfg,
            living_note: None,
            difficulty_config,
            economy,
        })
    }

    /// Once a frame: the trader restocks and the bounty board refreshes on new days.
    /// Returns true on the frame the guild's morning reset ran.
    pub fn tick(&mut self, day: i32, hour: f32) -> bool {
        let restock_mult = self.effects().trader_restock_mult;
        self.trader.set_restock_mult(restock_mult);
        self.trader.set_supply_demand(&self.economy.supply_demand);
        self.sync_trader_faction();
        self.trader.tick_with_config(day, hour as u32, &self.economy);
        self.living_tick(day);
        self.gunsmith.tick_with_config(day, hour as u32, &self.gunsmith_config);
        self.bounties.on_hour_changed(day, hour);
        // Guild board rerolls and wages are paid once each morning
        let mut dollars = self.wallet.dollars();
        let morning = self.guild.refresh_morning(day, hour, Some(&mut dollars)).is_some();
        if morning {
            self.wallet.set(dollars);
        }
        morning
    }

    /// Copies the camp trader's faction standing onto its stock: the price multiplier of the
    /// current tier and whether the faction refuses to trade at the bottom (V10 N1).
    fn sync_trader_faction(&mut self) {
        let faction = self
            .factions_config
            .faction_for_trader(game::factions::CAMP_TRADER_ID)
            .to_string();
        let mult = self.factions.price_multiplier(&faction, &self.factions_config);
        let refuses = self.factions.refuses(&faction, &self.factions_config);
        self.trader.set_faction_standing(mult, refuses);
    }

    /// The living world (R95): the daily step runs once per day (it guards itself), then the
    /// trader's shop closes or opens with its town's overrun state.
    fn living_tick(&mut self, day: i32) {
        let report = self.living.daily_step(day, &self.living_cfg, &self.threat_cfg);
        if let Some(last) = report.events.last() {
            self.living_note = Some(game::event_line(last, &self.living_cfg));
        }
        let closed = self.living.is_overrun(&self.living_cfg.trader_town);
        self.trader.set_closed(closed);
    }

    /// Accepts a Radio Distress call from the Job Board. Returns the status line.
    pub fn accept_distress(&mut self, id: &str) -> String {
        use game::distress::DistressAcceptError as E;
        match self.distress.accept(id) {
            Ok(call) => format!("Radio call accepted: {}", call.name),
            Err(E::Full) => format!("You already have {} radio calls", self.distress_config.max_accepted),
            Err(E::AlreadyAccepted) => "Already on your list".into(),
            Err(E::NotOffered) => "That call is gone".into(),
        }
    }

    /// Drops an accepted Radio Distress call. Returns the status line.
    pub fn abandon_distress(&mut self, id: &str) -> String {
        let name = self.distress.accepted().iter().find(|c| c.id == id).map(|c| c.name.clone());
        match name {
            Some(name) if self.distress.abandon(id) => format!("Radio call dropped: {name}"),
            _ => "That call is gone".into(),
        }
    }

    /// A zombie of this type died by the player's hand.
    pub fn on_zombie_killed(&mut self, kind: &str, night: bool, in_city: bool) {
        self.bounties.on_zombie_killed_night(kind, night);
        self.guild.on_kill(kind, in_city);
    }

    /// Awards Combat XP for a zombie kill using `combat_xp_for_kill`.
    pub fn award_combat_kill_xp(&mut self, base_xp: f32, headshot: bool) {
        let xp = game::combat_xp_for_kill(base_xp, headshot);
        self.skills.add_xp("combat", xp);
    }

    /// The death penalty (Godot DeathPenalty): the wallet empties and the backpack follows the
    /// difficulty's death rule. The bank keeps everything. Returns the line the player reads.
    pub fn on_death(&mut self, bag: &mut Inventory, seed: u64) -> String {
        let cash = self.wallet.take_all();
        let lost = if self.difficulty.death != DeathRule::KeepAll {
            Some(self.difficulty.death.apply_to_inventory_with_seed(bag, seed))
        } else {
            None
        };
        let count = lost.map_or(0, |l| l.lost_count);
        if count == 0 && cash <= 0 {
            return "You died. Nothing was lost; the bank keeps your savings".to_string();
        }
        let wallet = if cash > 0 { format!(" ${cash} lost from your wallet.") } else { String::new() };
        if count == 0 {
            return format!("You died.{wallet}");
        }
        format!("You died. Your bag ({count} items) is where you fell (marked on the map).{wallet}")
    }
}

fn fill_override_walls(state: &mut CampUpgradeState, cfg: &CampUpgradesConfig) {
    if state.walls_level > 0 && state.wall_hp <= 0.0 {
        state.wall_hp = cfg.effects(state).wall_hp_max;
    }
}

/// "Plant Wheat seeds" -> "Planted Wheat seeds" and so on, for the toast after E.
fn done_line(prompt: &str) -> String {
    for (from, to) in [("Plant ", "Planted "), ("Water ", "Watered "), ("Harvest ", "Harvested "), ("Clear ", "Cleared ")] {
        if let Some(rest) = prompt.strip_prefix(from) {
            return format!("{to}{rest}");
        }
    }
    prompt.to_string()
}

fn label(items: &ItemRegistry, id: &str) -> String {
    items.get(id).map_or_else(|| id.to_string(), |d| d.name.clone())
}

#[cfg(test)]
mod tests;
