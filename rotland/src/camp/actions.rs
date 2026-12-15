//! Camp button presses and the per-frame craft and farm work they start.

use super::*;
use game::bounties::turn_in_deliver;

impl Camp {
    /// Applies a button press from a camp screen. Returns a line for the screen's status bar.
    pub fn apply(&mut self, action: CampAction, bag: &mut Inventory, items: &ItemRegistry, dead: bool) -> Option<String> {
        match action {
            CampAction::Buy { item, count } => {
                if self.trader.faction_refuses() {
                    return Some("They refuse to trade with you".into());
                }
                let got = game::buy(&mut self.wallet, bag, &mut self.trader, &item, count, self.economy.buy_rate, items);
                Some(if got > 0 { format!("Bought {got} {}", label(items, &item)) } else { "Can't buy that".into() })
            }
            CampAction::Sell { item, count } => {
                if self.trader.faction_refuses() {
                    return Some("They refuse to trade with you".into());
                }
                let sold = game::sell_to_trader(&mut self.wallet, bag, &mut self.trader, &item, count, self.economy.sell_rate, items);
                if sold > 0 {
                    // V10 N1: selling to a faction's trader raises its rep a little
                    self.factions.on_sold_to_trader(game::factions::CAMP_TRADER_ID, &self.factions_config);
                }
                Some(if sold > 0 { format!("Sold {sold} {}", label(items, &item)) } else { "Can't sell that".into() })
            }
            CampAction::Deposit { item, count } => {
                let slot = bag.slots().iter().position(|s| s.as_ref().is_some_and(|s| s.item_id == item))?;
                let moved = self.bank.move_to_bank(bag, slot, count);
                Some(format!("Stored {moved} {}", label(items, &item)))
            }
            CampAction::Withdraw { item, count } => {
                let slot = self.bank.items().slots().iter().position(|s| s.as_ref().is_some_and(|s| s.item_id == item))?;
                let moved = self.bank.move_to_bag(bag, slot, count);
                Some(if moved > 0 { format!("Took {moved} {}", label(items, &item)) } else { "No room in the bag".into() })
            }
            CampAction::DepositDollars { amount } => Some(format!("Deposited ${}", self.bank.deposit(&mut self.wallet, amount))),
            CampAction::WithdrawDollars { amount } => Some(format!("Withdrew ${}", self.bank.withdraw(&mut self.wallet, amount))),
            CampAction::Craft { recipe } => {
                let station = self.recipes.get(&recipe).map(|r| r.station.clone()).unwrap_or_default();
                let near = self.campfires.near_campfire(self.player_at);
                // V10 W6 B7: a bench may use the camp bank (the chest) within the data range.
                let inputs = self.recipes.get(&recipe).map(|r| r.inputs.clone()).unwrap_or_default();
                if !dead && !self.crafting.is_crafting() {
                    let range = game::furniture::FurnitureConfig::shared().nearby_chest_range_m;
                    if self.player_at.length() <= range {
                        for input in &inputs {
                            let missing = input.count.saturating_sub(bag.count(&input.id));
                            if missing > 0 {
                                self.bank.top_up(bag, &input.id, missing);
                            }
                        }
                    }
                }
                let ok = self.crafting.start_craft(&recipe, &station, bag, near, dead, &self.recipes);
                Some(if ok { "Crafting...".into() } else { "Missing materials".into() })
            }
            CampAction::CancelCraft => self.crafting.cancel_craft(bag, CancelReason::Manual).map(|_| "Crafting cancelled".into()),
            CampAction::Accept { bounty } => Some(match self.bounties.accept(&bounty) {
                Ok(_) => "Bounty accepted".into(),
                Err(e) => format!("Can't accept: {e:?}"),
            }),
            CampAction::TurnIn { bounty } => {
                // Progress reads the bag; a deliver bounty takes its items out before it pays
                self.bounties.sync_bag_progress(&|id| bag.count(id));
                let def = self.bounties.active().iter().find(|b| b.id == bounty).cloned();
                let name = def.as_ref().and_then(|d| d.item.as_deref()).map(|id| label(items, id)).unwrap_or_default();
                if let Some(Err(msg)) = def.map(|def| turn_in_deliver(&def, bag, &name)) {
                    return Some(msg);
                }
                Some(match self.bounties.claim(&bounty) {
                Ok(r) => {
                    let bonus = (r.dollars as f32 * self.skills.get_bonus("rewardBonus")).round() as i32;
                    let total_dollars = r.dollars + bonus.max(0);
                    self.wallet.add(total_dollars);
                    if r.xp > 0 && !r.skill.is_empty() {
                        self.skills.add_xp(&r.skill, r.xp as f32);
                    }
                    let lead_xp = self.skills.perks().xp_rewards().camp_job_claim;
                    self.skills.add_xp("leadership", lead_xp);
                    format!("Reward: ${total_dollars}")
                }
                Err(e) => format!("Not done yet: {e:?}"),
                })
            }
            CampAction::Abandon { bounty } => self.bounties.abandon(&bounty).then(|| "Bounty dropped".into()),
            CampAction::StartUpgrade(line) => {
                match game::camp_upgrades::can_start(&self.upgrades, &self.upgrades_config, line, self.wallet.dollars(), |id, count| bag.has(id, count)) {
                    Ok(cost) => {
                        self.wallet.try_spend(cost.cash);
                        for mat in &cost.materials {
                            bag.remove(&mat.item_id, mat.count);
                        }
                        game::camp_upgrades::start(&mut self.upgrades, &self.upgrades_config, line);
                        let eng_xp = self.skills.perks().xp_rewards().camp_upgrade;
                        self.skills.add_xp("engineering", eng_xp);
                        Some(format!("Started upgrade: {}", line.as_str()))
                    }
                    Err(e) => Some(format!("Cannot start: {e}")),
                }
            }
            CampAction::CancelUpgrade => {
                if let Some(refund) = game::camp_upgrades::cancel(&mut self.upgrades, &self.upgrades_config) {
                    self.wallet.add(refund.cash);
                    for mat in &refund.materials {
                        bag.add(&mat.item_id, mat.count);
                    }
                    Some(format!("Upgrade cancelled (refunded ${})", refund.cash))
                } else {
                    Some("No upgrade in progress".into())
                }
            }
            CampAction::DoctorHeal => None,
            CampAction::MechanicRepair => None,
            // V10 B6: job assignment is handled by the frame (it owns the camp director).
            CampAction::AssignCampJob { .. } => None,
            CampAction::Close => None,
            CampAction::AcceptDistress { id } => Some(self.accept_distress(&id)),
            CampAction::AbandonDistress { id } => Some(self.abandon_distress(&id)),
            CampAction::Guild(g) => Some(self.apply_guild(g, bag, items)),
        }
    }

    /// A running craft moves on; finished crafts give their items and skill XP. Returns a toast.
    pub fn craft_tick(&mut self, dt: f32, bag: &mut Inventory, dead: bool, journal: &mut game::journal::Journal) -> Option<String> {
        let near = self.campfires.near_campfire(self.player_at);
        let mut toast = match self.crafting.update(dt, bag, near, dead) {
            CraftUpdate::Finished(r) => {
                if let Some(xp) = &r.xp {
                    self.skills.add_xp(&xp.skill, xp.amount);
                }
                // V10 P6: a finished recipe goes into the journal
                journal.learn_recipe(&r.recipe_id);
                Some(format!("Crafted {}", r.recipe_id.replace('_', " ")))
            }
            CraftUpdate::Cancelled(_) => Some("Crafting stopped".into()),
            _ => None,
        };
        // V10-W3 B5: workstation queues run on the same frame tick
        for ev in self.workstations.tick(dt) {
            if !ev.xp_skill.is_empty() && ev.xp > 0.0 {
                self.skills.add_xp(&ev.xp_skill, ev.xp);
            }
            let what = ev.outputs.iter().map(|o| o.label()).collect::<Vec<_>>().join(", ");
            toast = Some(format!("{} ready: {what}", ev.kind.replace('_', " ")));
        }
        toast
    }

    /// What E does at a placed workstation (V10-W3 B5): collect ready goods or start a recipe.
    pub fn workstation_interact(
        &mut self,
        player: Vec3,
        facing: Vec3,
        bag: &mut Inventory,
        pressed: bool,
    ) -> Option<(String, Option<String>)> {
        let part_id = self.workstations.nearest(player, facing)?;
        let prompt = self.workstations.prompt(part_id, bag).unwrap_or_default();
        if !pressed {
            return Some((prompt, None));
        }
        use game::workstations::UseOutcome;
        let toast = match self.workstations.use_station(part_id, bag) {
            UseOutcome::Collected(items) => {
                let what = items.iter().map(|i| i.label()).collect::<Vec<_>>().join(", ");
                Some(format!("Collected {what}"))
            }
            UseOutcome::Started { recipe, .. } => Some(format!("Started {}", recipe.replace('_', " "))),
            UseOutcome::Full => Some("The queue is full".into()),
            UseOutcome::Missing => Some("Missing materials".into()),
            UseOutcome::Nothing => None,
        };
        Some((prompt, toast))
    }

    /// The bed in front of the player within reach, if any (Godot aims a ray at the bed's collider).
    pub fn bed_in_front(&self, player: Vec3, facing: Vec3) -> Option<String> {
        let flat = Vec3::new(facing.x, 0.0, facing.z).normalize_or_zero();
        self.farm
            .plots()
            .iter()
            .filter(|p| {
                let to = p.position - player;
                let d = Vec3::new(to.x, 0.0, to.z);
                d.length() < BED_REACH && d.normalize_or_zero().dot(flat) > 0.5
            })
            .min_by(|a, b| a.position.distance_squared(player).total_cmp(&b.position.distance_squared(player)))
            .map(|p| p.id.clone())
    }

    /// True when the bed in front has an action for E now (an empty prompt means E falls through to other targets).
    pub fn bed_takes_press(&self, player: Vec3, facing: Vec3, bag: &Inventory) -> bool {
        self.bed_in_front(player, facing)
            .and_then(|id| self.farm.find(&id))
            .is_some_and(|plot| !self.farm.prompt_for(plot, bag).is_empty())
    }

    /// What E does for farming this frame: use the bed in front, or till the ground in front with a hoe
    /// (Godot FarmManager.Actions). `ground` gives the surface (point, normal) under a spot. Returns the
    /// prompt and, when pressed, a toast; None when farming has nothing to offer here.
    pub fn farm_interact(
        &mut self,
        player: Vec3,
        facing: Vec3,
        bag: &mut Inventory,
        pressed: bool,
        ground: impl Fn(Vec3) -> Option<(Vec3, Vec3)>,
    ) -> Option<(String, Option<String>)> {
        if let Some(id) = self.bed_in_front(player, facing) {
            let plot = self.farm.find(&id)?;
            let prompt = self.farm.prompt_for(plot, bag);
            if prompt.is_empty() {
                return None;
            }
            let toast = pressed.then(|| match self.farm.act(&id, bag, Some(&mut self.skills)) {
                Ok(()) => done_line(&prompt),
                Err(e) => e,
            });
            return Some((format!("[E] {prompt}"), toast));
        }
        if !bag.has("hoe", 1) {
            return None;
        }
        let flat = Vec3::new(facing.x, 0.0, facing.z).normalize_or_zero();
        if flat == Vec3::ZERO {
            return None;
        }
        let spot = player + flat * self.farm.config().till_range;
        let (point, normal) = ground(spot)?;
        let free = FarmRules::spot_is_free(point, self.farm.plots().iter().map(|p| &p.position), self.farm.config().till_spacing);
        if !FarmRules::is_flat(normal) || !free {
            // Godot only offers tilling where it would work; pressing E still says why not
            let why = if free { "The ground there is too steep" } else { "Too close to another bed" };
            return pressed.then(|| (String::new(), Some(why.to_string())));
        }
        let toast = pressed.then(|| match self.farm.till_with_surface(point, normal, Some(bag), Some(&mut self.skills)) {
            Ok(_) => "Soil tilled".to_string(),
            Err(e) => e.to_string(),
        });
        Some(("[E] Till soil".into(), toast))
    }

    /// Applies a Guild tab button; returns the status line.
    fn apply_guild(&mut self, action: crate::camp_ui::GuildCampAction, bag: &mut Inventory, items: &ItemRegistry) -> String {
        use crate::camp_ui::GuildCampAction as G;
        let mut dollars = self.wallet.dollars();
        let msg = match action {
            G::AcceptTask { task_id } => match self.guild.accept_task(&task_id) {
                Ok(t) => format!("Accepted: {}", t.title),
                Err(e) => e,
            },
            G::AbandonTask { task_id } => {
                if self.guild.abandon_task(&task_id) { "Task abandoned".into() } else { "Can't abandon that".into() }
            }
            G::ClaimTask { task_id } => match self.guild.claim_task(&task_id) {
                Ok(r) => {
                    let bonus = (r.dollars as f32 * self.skills.get_bonus("rewardBonus")).round() as i32;
                    let total_dollars = r.dollars + bonus.max(0);
                    dollars += total_dollars;
                    // V10 N1: a finished guild job raises the guild faction's rep
                    self.factions.on_guild_job(&self.factions_config);
                    let lead_xp = self.skills.perks().xp_rewards().camp_job_claim;
                    self.skills.add_xp("leadership", lead_xp);
                    let mut text = format!("Reward: ${total_dollars} and {} reputation", r.reputation);
                    if let Some((id, n)) = r.item {
                        let got = n - bag.add(&id, n);
                        text.push_str(&format!(", {got} {}", label(items, &id)));
                    }
                    text
                }
                Err(e) => e,
            },
            // The frame hands items in (it owns the guild hooks and the hotbar); this is only a fallback line.
            G::HandIn { .. } => "Stand at the guild to hand in items".into(),
            G::HireRecruit { recruit_id } => match self.guild.hire_recruit(&recruit_id, &mut dollars) {
                Ok(()) => {
                    let lead_xp = self.skills.perks().xp_rewards().recruit_hire;
                    self.skills.add_xp("leadership", lead_xp);
                    "Recruit hired".into()
                }
                Err(e) => e,
            },
            G::DismissRecruit { recruit_id } => match self.guild.dismiss_recruit(&recruit_id) {
                Ok(()) => "Recruit dismissed".into(),
                Err(e) => e,
            },
            G::SetRecruitOrder { recruit_id, order } => match self.guild.set_recruit_order(&recruit_id, order) {
                Ok(()) => format!("Order: {order:?}"),
                Err(e) => e,
            },
            G::BuyItem { item_id, count } => match self.guild.buy_shop_item(&item_id, count, &mut dollars) {
                Ok(n) => {
                    let got = n - bag.add(&item_id, n);
                    format!("Bought {got} {}", label(items, &item_id))
                }
                Err(e) => format!("Can't buy: {e}"),
            },
        };
        self.wallet.set(dollars);
        msg
    }
}
