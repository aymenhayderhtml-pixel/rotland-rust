//! Dogs manager owning the pet dog and wild strays, coordinating commands and state.
// Godot: DogManager.cs

use std::collections::HashSet;
use glam::Vec3;
use physics::CharacterMover;

use game_core::damage::DamageInfo;
use game_camp::economy::Wallet;
use game_core::items::Inventory;
use crate::melee::MeleeTarget;

use super::config::DogConfigData;
use super::dog::Dog;
use super::food::DogFood;
use super::growth::DogGrowth;
use super::mode::DogMode;
use super::stray::Stray;
use crate::orders::{DogSpecialty, MemberOrder, OrdersConfig, SquadOrder};

/// The Dogs manager: owns the one live pet dog, tracks strays and dead count.
// Godot: DogManager.cs
#[derive(Debug)]
pub struct Dogs {
    pub config: DogConfigData,
    pub(super) dog: Option<Dog>,
    pub(super) strays: Vec<Stray>,
    pub tamed: HashSet<String>,
    pub dead_count: i32,
    pub(super) next_id: u64,
    pub(super) stray_timer: f32,
    pub(super) spawner_enabled: bool,
    pub(super) mover: CharacterMover,
    /// R59-05: the camp kennel point, set each frame by the pen wiring (runtime only, not saved).
    pub(super) kennel_centre: Option<Vec3>,
    /// R59-10: the mode the dog had when the pen wiring sent it to the kennel (runtime only, not saved).
    /// None when the pen did not send it. The attack end puts it back.
    pub pen_return: Option<DogMode>,
    /// V10 N4: order-wheel numbers and the dog's current order.
    pub(super) orders_cfg: OrdersConfig,
    pub(super) dog_order: MemberOrder,
    /// The order last pushed into the dog (so plain Follow leaves G/K alone).
    pub(super) pushed_order: SquadOrder,
    /// The specialty whose bonuses are already on the dog.
    pub(super) applied_specialty: DogSpecialty,
}

impl Dogs {
    pub fn new(config: DogConfigData) -> Self {
        Self {
            config,
            dog: None,
            strays: Vec::new(),
            tamed: HashSet::new(),
            dead_count: 0,
            next_id: 1,
            stray_timer: 0.0,
            spawner_enabled: true,
            mover: CharacterMover::new(0.3, 0.8),
            kennel_centre: None,
            pen_return: None,
            orders_cfg: OrdersConfig::default(),
            dog_order: MemberOrder::new(),
            pushed_order: SquadOrder::Follow,
            applied_specialty: DogSpecialty::None,
        }
    }

    /// R59-05: where a dog in `Kennel` mode walks. Set each frame by the pen wiring.
    pub fn set_kennel_centre(&mut self, centre: Option<Vec3>) {
        self.kennel_centre = centre;
    }

    pub fn from_repo() -> Result<Self, String> {
        let config = DogConfigData::from_repo()?;
        let mut dogs = Self::new(config);
        dogs.orders_cfg = OrdersConfig::from_repo().unwrap_or_default();
        Ok(dogs)
    }

    pub fn has_dog(&self) -> bool {
        self.dog.as_ref().is_some_and(|d| !d.is_dead())
    }

    pub fn dog(&self) -> Option<&Dog> {
        self.dog.as_ref()
    }

    pub fn dog_mut(&mut self) -> Option<&mut Dog> {
        self.dog.as_mut()
    }

    pub fn strays(&self) -> &[Stray] {
        &self.strays
    }

    /// The nearest stray within `reach` of `at` (adopt it with one food item).
    pub fn stray_near(&self, at: Vec3, reach: f32) -> Option<&Stray> {
        self.strays
            .iter()
            .filter(|s| s.position().distance(at) <= reach)
            .min_by(|a, b| a.position().distance(at).total_cmp(&b.position().distance(at)))
    }

    pub fn dead_count(&self) -> i32 {
        self.dead_count
    }

    pub fn is_tamed(&self, lot_id: &str) -> bool {
        self.tamed.contains(lot_id)
    }

    /// Orders the dog to sit where it is or follow again (matching G key).
    // Godot: DogManager.cs ToggleStay
    pub fn toggle_stay(&mut self) {
        if let Some(dog) = self.dog.as_mut() && !dog.is_dead() {
            let next = if dog.mode == DogMode::Stay { DogMode::Follow } else { DogMode::Stay };
            dog.set_mode(next);
        }
    }

    /// Orders the dog to walk back to camp (matching Shift+G key).
    // Godot: DogManager.cs GoHome
    pub fn go_home(&mut self) {
        if let Some(dog) = self.dog.as_mut() && !dog.is_dead() {
            dog.set_mode(DogMode::Home);
        }
    }

    /// Keeps a living `Home` dog on terrain height when outside loaded physics chunks.
    pub fn snap_home_ground_y(&mut self, y: f32) {
        if let Some(dog) = self.dog.as_mut() && !dog.is_dead() && dog.mode == DogMode::Home {
            dog.snap_ground_y(y);
        }
    }

    /// Sets order mode on the active pet dog.
    // Godot: Dog.cs SetMode
    pub fn set_mode(&mut self, mode: DogMode) {
        if let Some(dog) = self.dog.as_mut() {
            dog.set_mode(mode);
        }
    }

    /// V10 N4: the numbers of the order wheel and dog training.
    pub fn orders_config(&self) -> &OrdersConfig {
        &self.orders_cfg
    }

    /// V10 N4: what the dog was last ordered to do.
    pub fn dog_order(&self) -> SquadOrder {
        self.dog_order.order()
    }

    /// V10 N4: the zombie id the dog's order points at (Attack my target).
    pub fn dog_order_target_id(&self) -> Option<u64> {
        self.dog_order.target_id()
    }

    /// V10 N4: gives the dog an order picked on the wheel.
    pub fn set_dog_order(
        &mut self,
        order: SquadOrder,
        player: Vec3,
        forward: Vec3,
        target: Option<(u64, Vec3)>,
        loot: Option<Vec3>,
    ) {
        let member = self.dog.as_ref().map_or(player, |d| d.position());
        self.dog_order.apply(order, member, player, forward, target, loot, &self.orders_cfg);
        // An explicit pick always takes effect, even Follow over the G key's Stay.
        self.push_dog_order(true);
    }

    /// V10 N4: per-frame order upkeep (a moving target, timers, walking back).
    pub fn tick_dog_order(
        &mut self,
        dt: f32,
        player: Vec3,
        target: Option<(u64, Vec3)>,
    ) {
        let member = self.dog.as_ref().map_or(player, |d| d.position());
        self.dog_order.step(dt, member, player, target, &self.orders_cfg);
        self.push_dog_order(false);
    }

    /// Copies the current order onto the dog. Plain Follow is pushed only once (unless
    /// `force`), so the player's own G / K keys keep working afterwards.
    fn push_dog_order(&mut self, force: bool) {
        let order = self.dog_order.order();
        if !force && order == SquadOrder::Follow && self.pushed_order == SquadOrder::Follow {
            return;
        }
        let anchor = self.dog_order.anchor();
        let focus = self.dog_order.target_id();
        let Some(dog) = self.dog.as_mut() else { return };
        if dog.is_dead() {
            return;
        }
        // A night attack sends the dog to its kennel: leave that wiring alone until it ends.
        if dog.mode() == DogMode::Kennel {
            return;
        }
        self.pushed_order = order;
        match order {
            SquadOrder::Follow | SquadOrder::Retreat => {
                dog.set_mode(DogMode::Follow);
                dog.set_order_goal(None);
            }
            SquadOrder::HoldPosition => {
                dog.set_mode(DogMode::Stay);
                dog.set_order_goal(None);
            }
            SquadOrder::AttackTarget => {
                dog.set_mode(DogMode::Follow);
                dog.set_order_goal(None);
            }
            SquadOrder::LootNearby => {
                dog.set_mode(DogMode::Follow);
                dog.set_order_goal(anchor);
            }
            SquadOrder::ScoutAhead => {
                dog.set_mode(DogMode::Follow);
                let arrived = anchor.is_some_and(|a| {
                    let flat = Vec3::new(dog.position().x - a.x, 0.0, dog.position().z - a.z);
                    flat.length() <= 2.0 // new: DECISIONS 2026-12-10 (close enough to the scout point)
                });
                if arrived {
                    // Waits at the scout point until the order timer ends.
                    dog.set_mode(DogMode::Stay);
                    dog.set_order_goal(None);
                } else {
                    dog.set_order_goal(anchor);
                }
            }
        }
        let focus = if order == SquadOrder::AttackTarget {
            focus
        } else {
            None
        };
        dog.combat.set_focus_target(focus);
    }

    /// V10 N4: puts the unlocked specialty's bonuses on the dog (once per specialty).
    pub fn apply_specialty(&mut self) {
        let cfg = &self.orders_cfg;
        let Some(dog) = self.dog.as_mut() else { return };
        let specialty = dog.specialty();
        if specialty == self.applied_specialty {
            return;
        }
        self.applied_specialty = specialty;
        dog.combat.set_specialty_bonuses(
            specialty.guard_bite_range_bonus_m(cfg),
            specialty.guard_bite_cooldown_factor(cfg),
        );
        dog.combat.set_pins_runners(specialty == DogSpecialty::Guard);
        let bonus = specialty.pack_weight_bonus(cfg);
        if bonus > 0.0 {
            let max = dog.pack().max_weight();
            dog.pack_mut().set_max_weight(max + bonus);
        }
    }

    /// Feeds the dog from bag: heals feedHeal and removes 1 food item.
    // Godot: Dog.cs FeedFromBag
    pub fn feed(&mut self, dog_id: u64, bag: &mut Inventory) -> Result<String, String> {
        let Some(dog) = self.dog.as_mut() else {
            return Err("Dog not found.".to_string());
        };
        if dog.id != dog_id {
            return Err("Dog id mismatch.".to_string());
        }
        if dog.is_dead() {
            return Err("Dog is dead.".to_string());
        }
        if !dog.feed_from_bag(bag, &self.config) {
            return Err("No dog food in inventory.".to_string());
        }
        Ok(format!("Fed {}.", dog.name))
    }

    /// Renames the active dog (trimmed, at most max_name_length).
    // Godot: DogManager.cs SetDogName
    pub fn set_name(&mut self, name: &str) {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return;
        }
        let max_len = self.config.max_name_length;
        let final_name = if trimmed.len() > max_len {
            &trimmed[..max_len]
        } else {
            trimmed
        };
        if let Some(dog) = self.dog.as_mut() {
            dog.set_name(final_name.to_string());
        }
    }

    /// Tames a stray dog at lot_id using 1 food item from bag.
    // Godot: DogManager.cs TameStray
    pub fn adopt_stray(&mut self, lot_id: &str, bag: &mut Inventory, day: i32) -> Result<u64, String> {
        if self.has_dog() {
            return Err("You already have a dog. Only one at a time.".to_string());
        }
        if !DogFood::take(bag, &self.config.feed_items) {
            return Err("A stray dog. Raw or cooked meat might win it over.".to_string());
        }
        let at = if let Some(idx) = self.strays.iter().position(|s| s.lot_id == lot_id) {
            let s = self.strays.remove(idx);
            s.position
        } else {
            Vec3::ZERO
        };
        self.tamed.insert(lot_id.to_string());
        let name = self.config.default_name.clone();
        let id = self.spawn_dog(at, self.config.max_health, DogMode::Follow, &name, day, DogGrowth::NO_START);
        Ok(id)
    }

    /// Buys a puppy from the camp breeder with dollars from wallet.
    // Godot: DogManager.cs BuyPuppy
    pub fn buy_from_breeder(
        &mut self,
        wallet: &mut Wallet,
        spawn_at: Vec3,
        day: i32,
        now_hours: f64,
    ) -> Result<u64, String> {
        if self.has_dog() {
            return Err("You already have a dog. Only one at a time.".to_string());
        }
        let price = self.config.price;
        if wallet.dollars() < price {
            return Err(format!("A puppy costs ${price}. You have ${}.", wallet.dollars()));
        }
        if !wallet.try_spend(price) {
            return Err("Not enough dollars.".to_string());
        }
        let name = self.config.default_name.clone();
        let id = self.spawn_dog(spawn_at, self.config.max_health, DogMode::Follow, &name, day, now_hours);
        Ok(id)
    }

    /// Spawns the live dog under the manager. Replaces any existing dog.
    // Godot: DogManager.cs Spawn
    pub fn spawn_dog(
        &mut self,
        at: Vec3,
        health: f32,
        mode: DogMode,
        name: &str,
        bought_day: i32,
        growth_start: f64,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let mut dog = Dog::new(id, name.to_string(), mode, at, &self.config);
        dog.bought_day = bought_day;
        dog.growth_start = growth_start;
        dog.health.set_current(health);
        dog.place_at(at);
        self.dog = Some(dog);
        self.dog_order = MemberOrder::new();
        self.pushed_order = SquadOrder::Follow;
        self.applied_specialty = DogSpecialty::None;
        id
    }

    /// Spawns a stray dog directly at a lot (tests and spawner).
    // Godot: StrayDogSpawner.cs SpawnAt
    pub fn spawn_stray_at(&mut self, lot_id: &str, at: Vec3) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let mut stray = Stray::new(id, lot_id.to_string(), at);
        stray.place_at(at);
        self.strays.push(stray);
        id
    }

    /// Applies damage to a dog or stray. Returns true if hit killed it.
    pub fn hit(&mut self, id: u64, damage: DamageInfo, knockback: Vec3) -> bool {
        if let Some(dog) = self.dog.as_mut() && dog.id == id {
            if dog.is_dead() {
                return false;
            }
            let res = dog.health.take_damage(damage);
            if res.dealt > 0.0 {
                dog.knock += knockback;
                dog.since_hurt = 0.0;
            }
            if res.died_now {
                self.dead_count += 1;
                dog.play_die();
                let _ = dog.drop_pack();
                return true;
            }
            return false;
        }

        // Stray dogs
        if let Some(pos) = self.strays.iter().position(|s| s.id == id) {
            self.strays.remove(pos);
            return true;
        }
        false
    }

    /// R59-02: the wiring sets this each frame. A dog in its kennel cannot be bitten or targeted.
    pub fn set_in_kennel(&mut self, in_kennel: bool) {
        if let Some(dog) = self.dog.as_mut() {
            dog.combat.set_in_kennel(in_kennel);
        }
    }

    /// Targets list for melee combat query.
    pub fn targets(&self) -> Vec<MeleeTarget> {
        let mut list = Vec::new();
        if let Some(dog) = &self.dog
            && !dog.is_dead() && !dog.combat.in_kennel() {
                list.push(MeleeTarget {
                    id: dog.id,
                    position: dog.position,
                    radius: 0.4,
                });
            }
        for stray in &self.strays {
            list.push(MeleeTarget {
                id: stray.id,
                position: stray.position,
                radius: 0.4,
            });
        }
        list
    }

    /// True if the target entity is friendly to the player (the pet dog).
    pub fn is_friendly(&self, id: u64) -> bool {
        self.dog.as_ref().is_some_and(|d| d.id == id)
    }
}
