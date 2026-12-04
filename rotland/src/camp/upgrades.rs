//! Camp upgrade lines: levels, names, save data and the upgrade screen view.

use super::*;

impl Camp {
    pub fn effects(&self) -> CampEffects {
        self.upgrades_config.effects(&self.upgrades)
    }

    pub fn tick_upgrades(&mut self, game_hours: f32) -> Option<(UpgradeLine, u8)> {
        game::camp_upgrades::tick(&mut self.upgrades, &self.upgrades_config, game_hours)
    }

    pub fn levels(&self) -> world::CampLevels {
        world::CampLevels {
            walls: self.upgrades.walls_level,
            guards: self.upgrades.guards_level,
            workshop: self.upgrades.workshop_level,
            traders: self.upgrades.traders_level,
            gunsmith: self.upgrades.gunsmith_level,
        }
    }

    pub fn upgrade_name(&self, line: UpgradeLine, level: u8) -> String {
        match line {
            UpgradeLine::Walls => self.upgrades_config.walls.get(level as usize).map_or_else(|| "Walls".into(), |d| d.name.clone()),
            UpgradeLine::Guards => self.upgrades_config.guards.get(level as usize).map_or_else(|| "Guards".into(), |d| d.name.clone()),
            UpgradeLine::Workshop => self.upgrades_config.workshop.get(level as usize).map_or_else(|| "Workshop".into(), |d| d.name.clone()),
            UpgradeLine::Traders => self.upgrades_config.traders.get(level as usize).map_or_else(|| "Traders".into(), |d| d.name.clone()),
            UpgradeLine::Gunsmith => self.upgrades_config.gunsmith.get(level as usize).map_or_else(|| "Gunsmith".into(), |d| d.name.clone()),
        }
    }

    pub fn upgrades_to_save(&self) -> save::CampUpgradesSaveData {
        save::CampUpgradesSaveData {
            walls_level: self.upgrades.walls_level,
            guards_level: self.upgrades.guards_level,
            workshop_level: self.upgrades.workshop_level,
            traders_level: self.upgrades.traders_level,
            gunsmith_level: self.upgrades.gunsmith_level,
            in_progress: self.upgrades.in_progress.as_ref().map(|p| save::UpgradeInProgressSaveData {
                line: p.line.as_str().to_string(),
                target_level: p.target_level,
                hours_left: p.hours_left,
            }),
            wall_hp: self.upgrades.wall_hp,
        }
    }

    pub fn load_upgrades_from_save(&mut self, data: &save::CampUpgradesSaveData) {
        self.upgrades.walls_level = data.walls_level;
        self.upgrades.guards_level = data.guards_level;
        self.upgrades.workshop_level = data.workshop_level;
        self.upgrades.traders_level = data.traders_level;
        self.upgrades.gunsmith_level = data.gunsmith_level;
        self.upgrades.wall_hp = data.wall_hp;
        self.upgrades.in_progress = data.in_progress.as_ref().and_then(|p| {
            let line = match p.line.as_str() {
                "walls" => UpgradeLine::Walls,
                "guards" => UpgradeLine::Guards,
                "workshop" => UpgradeLine::Workshop,
                "traders" => UpgradeLine::Traders,
                "gunsmith" => UpgradeLine::Gunsmith,
                _ => return None,
            };
            Some(game::camp_upgrades::UpgradeInProgress {
                line,
                target_level: p.target_level,
                hours_left: p.hours_left,
            })
        });
    }

    pub fn upgrades_view(&self, bag: &Inventory, items: &ItemRegistry) -> Option<crate::camp_ui::CampUpgradesView> {
        use crate::camp_ui::{CampUpgradesView, NextUpgradeView, UpgradeCostItem, UpgradeInProgressView, UpgradeLineView};

        let eff = self.effects();
        let make_line = |line: UpgradeLine| -> UpgradeLineView {
            let cur = self.upgrades.level(line);
            let max = self.upgrades_config.max_level(line);
            let summary = if cur == 0 {
                match line {
                    UpgradeLine::Walls => "No perimeter walls".into(),
                    UpgradeLine::Guards => "2 basic camp guards".into(),
                    UpgradeLine::Workshop => "Basic hand crafting".into(),
                    UpgradeLine::Traders => format!("{} stock kinds", self.upgrades_config.trader_base_slots),
                    UpgradeLine::Gunsmith => "Basic pistol & ammo".into(),
                }
            } else {
                self.upgrade_name(line, cur)
            };

            let next = if cur >= max {
                None
            } else {
                let target = cur + 1;
                let (name, desc, cost) = match line {
                    UpgradeLine::Walls => {
                        let d = &self.upgrades_config.walls[target as usize];
                        (d.name.clone(), format!("+{:.0} Wall HP, +{:.1}m safe zone", d.wall_hp, d.safe_zone_half_bonus), &d.cost)
                    }
                    UpgradeLine::Guards => {
                        let d = &self.upgrades_config.guards[target as usize];
                        (d.name.clone(), format!("{} guards ({:.0} dmg, {:.0}m)", d.guard_count, d.guard_damage, d.guard_range), &d.cost)
                    }
                    UpgradeLine::Workshop => {
                        let d = &self.upgrades_config.workshop[target as usize];
                        (d.name.clone(), format!("Unlocks tier {} crafting recipes", d.recipe_tier), &d.cost)
                    }
                    UpgradeLine::Traders => {
                        let d = &self.upgrades_config.traders[target as usize];
                        let mut perks = Vec::new();
                        if d.has_doctor { perks.push("Doctor"); }
                        if d.has_mechanic { perks.push("Mechanic"); }
                        let perk_str = if perks.is_empty() { String::new() } else { format!(" ({})", perks.join(", ")) };
                        (d.name.clone(), format!("+{} stock slots{}", d.trader_slots_bonus, perk_str), &d.cost)
                    }
                    UpgradeLine::Gunsmith => {
                        let d = &self.upgrades_config.gunsmith[target as usize];
                        (d.name.clone(), format!("Unlocks tier {} gunsmith stock", d.gunsmith_tier), &d.cost)
                    }
                };
                let cost_items = cost.materials.iter().map(|m| {
                    UpgradeCostItem {
                        name: label(items, &m.item_id),
                        have: bag.count(&m.item_id),
                        need: m.count,
                    }
                }).collect();
                let cant_start_reason = game::camp_upgrades::can_start(
                    &self.upgrades,
                    &self.upgrades_config,
                    line,
                    self.wallet.dollars(),
                    |id, count| bag.has(id, count),
                ).err().map(|e| e.to_string());

                Some(NextUpgradeView {
                    name,
                    description: desc,
                    cash_cost: cost.cash,
                    items: cost_items,
                    build_hours: cost.build_hours,
                    cant_start_reason,
                })
            };

            UpgradeLineView {
                line,
                current_level: cur,
                max_level: max,
                current_summary: summary,
                next,
            }
        };

        let in_progress = self.upgrades.in_progress.as_ref().map(|p| {
            let total_hours = self.upgrades_config.level_cost(p.line, p.target_level).map_or(0.0, |c| c.build_hours);
            UpgradeInProgressView {
                line: p.line,
                target_level: p.target_level,
                target_name: self.upgrade_name(p.line, p.target_level),
                hours_left: p.hours_left,
                total_hours,
            }
        });

        Some(CampUpgradesView {
            lines: [
                make_line(UpgradeLine::Walls),
                make_line(UpgradeLine::Guards),
                make_line(UpgradeLine::Workshop),
                make_line(UpgradeLine::Traders),
                make_line(UpgradeLine::Gunsmith),
            ],
            in_progress,
            wall_hp: self.upgrades.wall_hp,
            wall_hp_max: eff.wall_hp_max,
            player_cash: self.wallet.dollars(),
            refund_ratio: self.upgrades_config.refund_ratio,
            has_doctor: eff.has_doctor,
            has_mechanic: eff.has_mechanic,
            trader_slots: eff.trader_slots,
            trader_restock_mult: eff.trader_restock_mult,
            doctor_heal_cash: eff.doctor_heal_cash,
            mechanic_repair_cash: eff.mechanic_repair_cash,
            mechanic_repair_amount: eff.mechanic_repair_amount,
        })
    }
}
