//! The carts themselves: one hand cart and one car trailer, each with its own storage.

use game_core::items::Inventory;
use glam::Vec2;

use super::config::CartConfig;

/// What kind of cart this is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CartKind {
    /// Pulled by the player on foot (slower walk, no sprint).
    Hand,
    /// Hitched behind a car.
    Trailer,
}

impl CartKind {
    /// The short name used in save records.
    pub fn save_name(self) -> &'static str {
        match self {
            CartKind::Hand => "hand",
            CartKind::Trailer => "trailer",
        }
    }
}

/// One cart in the world: where it is, how it faces, what it carries and what pulls it.
#[derive(Clone, Debug)]
pub struct Cart {
    pub id: String,
    pub kind: CartKind,
    /// Ground-plane position (x, z).
    pub pos: Vec2,
    /// Ground height under the cart.
    pub y: f32,
    pub yaw: f32,
    pub inventory: Inventory,
    /// The player is pulling this hand cart.
    pub grabbed: bool,
    /// The car this trailer is hitched to, by car id.
    pub hitched_car: Option<String>,
}

impl Cart {
    /// A cart with an empty storage of its kind's size.
    pub fn new(
        id: impl Into<String>,
        kind: CartKind,
        cfg: &CartConfig,
        pos: Vec2,
        y: f32,
        yaw: f32,
    ) -> Self {
        let (slots, max_weight) = match kind {
            CartKind::Hand => (cfg.hand_slots, cfg.hand_max_weight),
            CartKind::Trailer => (cfg.trailer_slots, cfg.trailer_max_weight),
        };
        Self {
            id: id.into(),
            kind,
            pos,
            y,
            yaw,
            inventory: Inventory::with_capacity(slots, max_weight),
            grabbed: false,
            hitched_car: None,
        }
    }

    /// A cart around a storage that is already filled (save loading and tests).
    pub fn with_inventory(
        id: impl Into<String>,
        kind: CartKind,
        inventory: Inventory,
        pos: Vec2,
        y: f32,
        yaw: f32,
    ) -> Self {
        Self {
            id: id.into(),
            kind,
            pos,
            y,
            yaw,
            inventory,
            grabbed: false,
            hitched_car: None,
        }
    }

    /// The pack model name this cart draws.
    pub fn model<'a>(&self, cfg: &'a CartConfig) -> &'a str {
        match self.kind {
            CartKind::Hand => &cfg.hand_model,
            CartKind::Trailer => &cfg.trailer_model,
        }
    }

    /// The heading the owner sees in the storage screen.
    pub fn storage_title(&self) -> &'static str {
        match self.kind {
            CartKind::Hand => "Hand cart",
            CartKind::Trailer => "Car trailer",
        }
    }
}

/// The cart collection: exactly one hand cart and one trailer in a normal world.
#[derive(Clone, Debug, Default)]
pub struct Carts {
    carts: Vec<Cart>,
}

impl Carts {
    /// Spawns the one hand cart and the one trailer beside `at`.
    pub fn spawn(cfg: &CartConfig, at: Vec2, ground_y: f32) -> Self {
        // new: DECISIONS 2026-12-10 (beside the player so both are in reach at the start)
        let hand = Cart::new(
            &cfg.hand_id,
            CartKind::Hand,
            cfg,
            at + Vec2::new(2.0, 0.0),
            ground_y,
            0.0,
        );
        let trailer = Cart::new(
            &cfg.trailer_id,
            CartKind::Trailer,
            cfg,
            at + Vec2::new(4.0, 0.0),
            ground_y,
            0.0,
        );
        Self {
            carts: vec![hand, trailer],
        }
    }

    pub fn all(&self) -> &[Cart] {
        &self.carts
    }

    pub fn all_mut(&mut self) -> &mut [Cart] {
        &mut self.carts
    }

    pub fn get(&self, id: &str) -> Option<&Cart> {
        self.carts.iter().find(|c| c.id == id)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Cart> {
        self.carts.iter_mut().find(|c| c.id == id)
    }

    pub fn hand(&self) -> Option<&Cart> {
        self.carts.iter().find(|c| c.kind == CartKind::Hand)
    }

    pub fn hand_mut(&mut self) -> Option<&mut Cart> {
        self.carts.iter_mut().find(|c| c.kind == CartKind::Hand)
    }

    pub fn trailer(&self) -> Option<&Cart> {
        self.carts.iter().find(|c| c.kind == CartKind::Trailer)
    }

    pub fn trailer_mut(&mut self) -> Option<&mut Cart> {
        self.carts.iter_mut().find(|c| c.kind == CartKind::Trailer)
    }

    /// The nearest cart to `p` inside `range` (flat distance).
    pub fn nearest(&self, p: Vec2, range: f32) -> Option<&Cart> {
        self.carts
            .iter()
            .filter(|c| c.pos.distance(p) <= range)
            .min_by(|a, b| a.pos.distance(p).total_cmp(&b.pos.distance(p)))
    }

    /// True when a hand cart is being pulled (walk slowdown and no sprint).
    pub fn hand_grabbed(&self) -> bool {
        self.hand().is_some_and(|c| c.grabbed)
    }
}
