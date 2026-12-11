//! Using items from the hotbar and the bag screen (food, drink, bandages, special items).

use super::PlayState;
use glam::Vec3;

use super::{HandChange, USE_COOLDOWN};

impl PlayState {
    /// Eats, drinks or uses a bandage: one item is used up (Godot ItemUse.TryUse).
    pub(super) fn use_item(&mut self, item_id: &str) -> Option<HandChange> {
        // V10 W5 S6: the gas mask goes on or off from the bag, and a filter refills it.
        let mask_item = self.hygiene_cfg.gas_mask_item.clone();
        let mask_filter_item = self.hygiene_cfg.mask_filter_item.clone();
        let water_filter_item = self.hygiene_cfg.water_filter_item.clone();
        if item_id == mask_item {
            if self.use_cooldown <= 0.0 && self.inventory.has(item_id, 1) {
                let worn = self.hygiene.toggle_mask();
                self.use_cooldown = USE_COOLDOWN;
                self.show_toast(if worn { "Gas mask on".into() } else { "Gas mask off".into() });
            }
            return None;
        }
        if item_id == mask_filter_item {
            if self.use_cooldown <= 0.0
                && self.inventory.has(item_id, 1)
                && self.hygiene.refill_filter()
            {
                self.inventory.remove(item_id, 1);
                self.hotbar.on_inventory_changed(&self.inventory);
                self.use_cooldown = USE_COOLDOWN;
                self.show_toast("Mask filter replaced".into());
            }
            return None;
        }
        // V10 W6 C4: gadgets (throwables, bear trap, C4, detonator) run their own flow.
        if let Some(msg) = self.gadgets.begin_use(item_id, &mut self.inventory) {
            self.show_toast(msg);
            return None;
        }
        match item_id {
            "night_vision" => return Some(HandChange::ToggleNightVision),
            "adrenaline_shot" => return Some(HandChange::UseAdrenaline),
            "surgery_kit" => {
                return (!self.health_full && self.inventory.has("surgery_kit", 1))
                    .then_some(HandChange::StartSurgery);
            }
            "car_parts" => return Some(HandChange::RepairCarParts),
            "antibiotics" => {
                if self.use_cooldown <= 0.0 && self.inventory.remove("antibiotics", 1) {
                    self.boosts.start_antibiotics(&self.boosts_cfg.antibiotics);
                    let cfg = self.medical_cfg.clone();
                    let cured = self.medical.apply_cure("antibiotics", &cfg);
                    let med_xp = self.camp.skills.perks().xp_rewards().medical_item;
                    self.camp.skills.add_xp("medicine", med_xp);
                    self.hotbar.on_inventory_changed(&self.inventory);
                    self.use_cooldown = USE_COOLDOWN;
                    self.show_toast(if cured.treated.is_empty() {
                        "Antibiotics taken".into()
                    } else {
                        "Antibiotics: infection treated".into()
                    });
                }
                return None;
            }
            "gun_parts" => {
                let has_gun = self.gun.is_some();
                let has_parts = self.inventory.has("gun_parts", 1);
                if has_gun && has_parts && let Some(stack) = self.equipped_stack_mut()
                    && stack.condition() < 1.0
                    && game::repair_with_parts(stack, game::GUN_PARTS_REPAIR_AMOUNT)
                {
                    self.inventory.remove("gun_parts", 1);
                    self.inventory.set_changed();
                    self.hotbar.on_inventory_changed(&self.inventory);
                    self.show_toast("Gun repaired (+50%)".into());
                }
                return None;
            }
            _ => {}
        }
        if item_id == "hand_warmer" {
            // Tool, not food: the warmth system starts its timer and removes the item (R32-05).
            if self.use_cooldown <= 0.0 && self.inventory.count(item_id) > 0 {
                self.hand_warmer_pending = true;
                self.use_cooldown = USE_COOLDOWN;
            }
            return None;
        }
        // Cure-only medical items (splint, tourniquet, charcoal tabs, ...) are handled by the
        // generic consumable path below: apply the item effects, then the cure.
        let def = self.items.get(item_id)?.clone();
        if let Some(book) = &def.skill_book {
            if self.use_cooldown <= 0.0 && self.inventory.has(item_id, 1) {
                let skill_name = self
                    .camp
                    .skills
                    .registry()
                    .get(&book.skill)
                    .map_or(book.skill.as_str(), |s| s.name.as_str())
                    .to_string();
                match self.camp.skills.apply_skill_book(&book.skill, book.xp_boost) {
                    Ok(_) => {
                        self.inventory.remove(item_id, 1);
                        self.hotbar.on_inventory_changed(&self.inventory);
                        self.use_cooldown = USE_COOLDOWN;
                        self.show_toast(format!(
                            "Read {}: +{:.0}% {} XP boost",
                            def.name,
                            book.xp_boost * 100.0,
                            skill_name
                        ));
                    }
                    Err(msg) => {
                        self.use_cooldown = USE_COOLDOWN;
                        self.show_toast(msg);
                    }
                }
            }
            return None;
        }
        use game::items::ItemCategory;
        if self.use_cooldown > 0.0 || !matches!(def.category, ItemCategory::Food | ItemCategory::Drink | ItemCategory::Medical) {
            return None;
        }
        if def.category == ItemCategory::Medical
            && self.health_full
            && !self.medical.cure_would_help(item_id, &self.medical_cfg)
        {
            return None;
        }
        if self.inventory.count(item_id) == 0 {
            return None;
        }
        // V10 W5 S6: river/lake water is dirty: a fire boils it and a water filter cleans it.
        if item_id == game::hygiene::DIRTY_WATER_ITEM {
            let near_fire = self.camp.campfires.near_campfire(self.camp.player_at);
            let has_filter = self.inventory.has(&water_filter_item, 1);
            let outcome = game::hygiene::drink_outcome(item_id, near_fire, has_filter);
            let boiled = outcome == game::hygiene::DrinkOutcome::Boil;
            match outcome {
                game::hygiene::DrinkOutcome::Boil | game::hygiene::DrinkOutcome::Filtered => {
                    if self.inventory.remove(item_id, 1) {
                        let items = std::sync::Arc::clone(&self.items);
                        self.inventory
                            .add_with_registry(game::hygiene::BOILED_WATER_ITEM, 1, &items);
                        self.hotbar.on_inventory_changed(&self.inventory);
                        self.use_cooldown = USE_COOLDOWN;
                        self.show_toast(if boiled {
                            "Boiled the water".into()
                        } else {
                            "Filtered the water".into()
                        });
                    }
                    return None;
                }
                game::hygiene::DrinkOutcome::Risky => {
                    let mut cfg = self.medical_cfg.clone();
                    cfg.food_poisoning.raw_items.push(item_id.to_string());
                    cfg.food_poisoning.raw_chance = self.hygiene_cfg.dirty_water_sick_chance;
                    let events = self.medical.on_food(item_id, &cfg);
                    for event in events {
                        self.show_toast(event.message());
                    }
                }
                game::hygiene::DrinkOutcome::NotWater => {}
            }
        }
        // V10 S3: freshness of the worst stack (it is the one eaten first).
        let freshness = game::nutrition::worst_freshness(&self.inventory, item_id).unwrap_or(1.0);
        let food_mult = if def.category == ItemCategory::Food {
            1.0 + self.camp.skills.get_bonus("foodValue")
        } else {
            1.0
        };
        let raw_health = game::apply_item_effects(&def.effects, &mut self.hunger, &mut self.thirst, food_mult);
        let health = if def.category == ItemCategory::Medical && raw_health > 0.0 {
            raw_health * (1.0 + self.camp.skills.get_bonus("healBonus"))
        } else {
            raw_health
        };
        if def.category == ItemCategory::Food {
            let mut cfg = self.medical_cfg.clone();
            if freshness <= 0.0 {
                // V10 S3: a spoiled stack rolls the S1 food poisoning chance.
                cfg.food_poisoning.spoiled_items.push(item_id.to_string());
                self.show_toast("That food is spoiled".into());
            }
            let events = self.medical.on_food(item_id, &cfg);
            for event in events {
                self.show_toast(event.message());
            }
            // A meal fills one of the 3 buff slots (a 4th replaces the oldest).
            let minutes = self.nutrition_cfg.meal(item_id).map_or(0.0, |m| m.minutes);
            if freshness > 0.0
                && let Some(buff) = self.nutrition.eat(item_id, &self.nutrition_cfg)
            {
                self.show_toast(format!("Meal: {} for {minutes:.0} min", buff.label()));
            }
        }
        let cfg = self.medical_cfg.clone();
        let cured = self.medical.apply_cure(item_id, &cfg);
        if !cured.is_empty() {
            self.show_toast(format!("Treated: {}", cured.label()));
        }
        let _ = game::nutrition::take_one(&mut self.inventory, item_id);
        if def.category == ItemCategory::Medical {
            let med_xp = self.camp.skills.perks().xp_rewards().medical_item;
            self.camp.skills.add_xp("medicine", med_xp);
        }
        self.hotbar.on_inventory_changed(&self.inventory);
        self.use_cooldown = USE_COOLDOWN;
        self.anim_cue = Some(match def.category {
            ItemCategory::Food => humanoid::ActionCue::Eat,
            ItemCategory::Drink => humanoid::ActionCue::Drink,
            _ => humanoid::ActionCue::Bandage,
        });
        (health != 0.0).then_some(HandChange::Health(health))
    }

    /// A button on the bag screen (hub_ui). Returns a hand change and a line for the screen's status.
    /// Dropped items land at `feet` and can be picked up again with E.
    pub fn bag_action(&mut self, action: &crate::hub_ui::HubAction, split: u32, feet: Vec3) -> (Option<HandChange>, Option<String>) {
        use crate::hub_ui::HubAction;
        use crate::hub_ui::bag_tools::{self, BagTool};
        use game::clothing::ClothingSlot;
        let name = |s: &Self, slot: usize| s.inventory.slot(slot).map(|st| s.items.get(&st.item_id).map_or(st.item_id.clone(), |d| d.name.clone()));
        let out = match action {
            HubAction::MoveSlot { from, to } => {
                self.inventory.swap_slots(*from, *to);
                (None, None)
            }
            HubAction::AssignHotbar { slot, key } if (1..=self.hotbar.slot_count()).contains(key) => {
                self.inventory.swap_slots(*slot, key - 1);
                (None, Some(format!("On key {key}")))
            }
            HubAction::UseItem { slot } => {
                let Some(id) = self.inventory.slot(*slot).map(|s| s.item_id.clone()) else { return (None, None) };
                let label = name(self, *slot);
                if id == "flashlight" {
                    (Some(HandChange::ToggleFlashlight), None)
                } else if id == "night_vision" {
                    (Some(HandChange::ToggleNightVision), None)
                } else if id == "campfire_kit" {
                    (Some(HandChange::PlaceCampfire), None)
                } else if id == "claim_flag" {
                    (Some(HandChange::PlaceClaimFlag), None)
                } else if self.clothing_cfg.is_clothing(&id) {
                    // V10 S2: clothing goes onto its layer (the old layer back into the bag)
                    match self
                        .clothing
                        .equip_from_bag(*slot, &mut self.inventory, &self.clothing_cfg)
                    {
                        game::clothing::EquipOutcome::Equipped { item, replaced } => {
                            let label = self
                                .items
                                .get(&item)
                                .map(|d| d.name.clone())
                                .unwrap_or_else(|| item.clone());
                            let msg = match replaced {
                                Some(old) => format!("Wearing {label} (put away {old})"),
                                None => format!("Wearing {label}"),
                            };
                            (None, Some(msg))
                        }
                        game::clothing::EquipOutcome::NoRoom(old) => {
                            (None, Some(format!("No room in the bag for {old}")))
                        }
                        _ => (None, Some("Can't wear that".into())),
                    }
                } else if self.items.get(&id).is_some_and(|d| d.holdable) {
                    // A holdable tool (fishing rod) goes in hand instead of being used up
                    if self.hotbar.toggle_equip_item(&id, &self.inventory, &self.items) {
                        (Some(self.equipped_hand_change()), None)
                    } else {
                        (None, Some("Can't hold that".into()))
                    }
                } else {
                    let before = self.inventory.count(&id);
                    let change = self.use_item(&id);
                    let used = self.inventory.count(&id) < before;
                    (change, Some(if used { format!("Used {}", label.unwrap_or(id)) } else { "Can't use that now".into() }))
                }
            }
            HubAction::BagTool(BagTool::Sort) => {
                bag_tools::sort_bag(&mut self.inventory);
                (None, Some("Bag sorted".into()))
            }
            HubAction::BagTool(BagTool::SaveLoadout(i)) => {
                let worn = ClothingSlot::ALL
                    .iter()
                    .filter_map(|s| self.clothing.worn(*s).map(|id| (s.id().to_string(), id.to_string())))
                    .collect();
                self.loadouts.save(*i, bag_tools::capture(&self.inventory, worn));
                (None, Some(format!("Saved loadout {}", i + 1)))
            }
            HubAction::BagTool(BagTool::ApplyLoadout(i)) => match self.loadouts.get(*i).cloned() {
                None => (None, Some("That loadout is empty".into())),
                Some(loadout) => {
                    let missing = bag_tools::apply_hotbar(&loadout, &mut self.inventory);
                    let mut worn = 0;
                    for (j, _) in bag_tools::worn_plan(&loadout, &self.inventory) {
                        let outcome = self.clothing.equip_from_bag(j, &mut self.inventory, &self.clothing_cfg);
                        if matches!(outcome, game::clothing::EquipOutcome::Equipped { .. }) {
                            worn += 1;
                        }
                    }
                    (None, Some(format!("Loadout {} on: {worn} worn, {missing} missing", i + 1)))
                }
            },
            HubAction::EquipItem { slot } => {
                let Some(id) = self.inventory.slot(*slot).map(|s| s.item_id.clone()) else { return (None, None) };
                if self.hotbar.toggle_equip_item(&id, &self.inventory, &self.items) {
                    (Some(self.equipped_hand_change()), None)
                } else {
                    (None, Some("Not a weapon".into()))
                }
            }
            HubAction::DropItem { slot, count } => {
                let Some(stack) = self.inventory.slot(*slot).cloned() else { return (None, None) };
                let n = if *count == 0 { stack.count } else { (*count).min(stack.count) };
                let label = name(self, *slot).unwrap_or_default();
                let removed = self.inventory.remove_from_slot(*slot, n);
                if removed > 0 {
                    self.world_items.add(stack.item_id, removed, feet);
                }
                (None, Some(format!("Dropped {removed} {label}")))
            }
            HubAction::SplitStack { slot } => {
                let Some(stack) = self.inventory.slot(*slot).cloned() else { return (None, None) };
                let n = split.clamp(1, stack.count.saturating_sub(1).max(1));
                let free = self.inventory.slots().iter().position(Option::is_none);
                match free {
                    Some(free) if stack.count > 1 => {
                        self.inventory.remove_from_slot(*slot, n);
                        self.inventory.slots_mut()[free] = Some(game::items::ItemStack::new(stack.item_id, n));
                        self.inventory.set_changed();
                        (None, Some(format!("Split off {n}")))
                    }
                    _ => (None, Some("No free slot".into())),
                }
            }
            HubAction::UnequipClothing { slot } => {
                let Some(slot) = game::clothing::ClothingSlot::from_id(slot) else {
                    return (None, None);
                };
                let worn = self.clothing.worn(slot).map(str::to_string);
                match self.clothing.unequip_to_bag(slot, &mut self.inventory) {
                    Some(id) => {
                        let label = self.items.get(&id).map(|d| d.name.clone());
                        (None, Some(format!("Took off {}", label.unwrap_or(id))))
                    }
                    None if worn.is_some() => (None, Some("No room in the bag".into())),
                    None => (None, None),
                }
            }
            _ => (None, None),
        };
        self.hotbar.on_inventory_changed(&self.inventory);
        out
    }
}
