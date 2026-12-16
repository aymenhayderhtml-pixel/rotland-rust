//! The cart runtime: the two carts, their config, the E hold and the drawn models.

use game::carts::{CartConfig, Carts, apply_save, hand_grip_points, hitch_pose, pull_pose, to_save};
use glam::{Vec2, Vec3};
use serde_json::Value;

use crate::carts::solid::CartSolids;
use crate::props::{Placed, PropLibrary};
use crate::storage_hold::{HoldEvent, HoldKey};

/// The carts in the running game.
pub struct CartPlay {
    cfg: CartConfig,
    carts: Carts,
    /// Tap or hold E of the cart in reach.
    hold: HoldKey,
    hold_id: Option<String>,
    /// The static boxes of the carts in the physics world.
    solids: CartSolids,
}

impl CartPlay {
    /// Builds the carts: loaded from `data/carts.json`, placed beside `spawn` on a new game, or
    /// restored from the saved value.
    pub fn new(saved: Option<&Value>, spawn: Vec3, ground: &dyn Fn(f32, f32) -> f32) -> Self {
        let cfg = CartConfig::from_repo().unwrap_or_else(|e| {
            log::warn!("carts: {e}; using defaults");
            CartConfig::default()
        });
        let mut carts = Carts::spawn(&cfg, Vec2::new(spawn.x, spawn.z), spawn.y);
        if let Some(value) = saved {
            apply_save(&mut carts, value);
        }
        // The saved y can be stale after any terrain change: the ground decides.
        for cart in carts.all_mut() {
            cart.y = ground(cart.pos.x, cart.pos.y);
        }
        Self {
            cfg,
            carts,
            hold: HoldKey::default(),
            hold_id: None,
            solids: CartSolids::default(),
        }
    }

    pub fn config(&self) -> &CartConfig {
        &self.cfg
    }

    pub fn carts(&self) -> &Carts {
        &self.carts
    }

    pub fn carts_mut(&mut self) -> &mut Carts {
        &mut self.carts
    }

    /// The save value stored under `carts`.
    pub fn to_save(&self) -> Value {
        to_save(&self.carts)
    }

    /// The walk speed multiplier while the hand cart is pulled, or `None`.
    pub fn walk_mul(&self) -> Option<f32> {
        self.carts.hand_grabbed().then_some(self.cfg.hand_walk_mul)
    }

    /// One frame of following: the grabbed hand cart trails the player, a hitched trailer trails
    /// its car's rear point.
    pub fn follow(
        &mut self,
        dt: f32,
        player: Option<(Vec2, f32)>,
        cars: Option<&game::Cars>,
        ground: &dyn Fn(f32, f32) -> f32,
    ) {
        let Self { cfg, carts, .. } = self;
        let cfg: &CartConfig = cfg;
        if let (Some(cart), Some((player_pos, player_yaw))) = (carts.hand_mut(), player)
            && cart.grabbed
        {
            let pose = pull_pose(cart.pos, cart.yaw, player_pos, player_yaw, cfg, dt);
            cart.pos = pose.pos;
            cart.yaw = pose.yaw;
        }
        if let Some(cart) = carts.trailer_mut()
            && let Some(car_id) = cart.hitched_car.as_deref()
            && let Some(car) = cars.and_then(|c| c.get(car_id))
        {
            let rear = car.rear_hitch();
            let pose = hitch_pose(
                cart.pos,
                cart.yaw,
                Vec2::new(rear.x, rear.z),
                car.flat_yaw(),
                cfg,
                dt,
            );
            cart.pos = pose.pos;
            cart.yaw = pose.yaw;
        }
        for cart in carts.all_mut() {
            cart.y = ground(cart.pos.x, cart.pos.y);
        }
    }

    /// Where the player's hands go while pulling the hand cart (Issue 014): the two grips, in the
    /// player model's own frame (`pos` = feet, `yaw` = model yaw). `None` when no cart is pulled.
    pub fn hand_goals(&self, pos: Vec3, yaw: f32) -> Option<humanoid::hand_goals::HandGoals> {
        // The hand joint is the wrist, a little above the fist round the grip.
        const WRIST_ABOVE_GRIP_M: f32 = 0.05; // new: DECISIONS 2026-12-16 (cart grip wrist offset)
        let cart = self.carts.hand().filter(|c| c.grabbed)?;
        let to_model = glam::Quat::from_rotation_y(-yaw);
        let [left, right] = hand_grip_points(cart.pos, cart.y, cart.yaw, &self.cfg)
            .map(|g| to_model * (g - pos) + Vec3::Y * WRIST_ABOVE_GRIP_M);
        Some(humanoid::hand_goals::HandGoals { left, right })
    }

    /// Keeps each cart's solid box in the physics world where the cart is.
    pub fn sync_solids(&mut self, physics: &mut physics::PhysicsWorld) {
        self.solids.sync(physics, self.carts.all());
    }

    /// The drawn cart models this frame.
    pub fn placed(
        &self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        library: &mut PropLibrary,
    ) -> Vec<Placed> {
        let mut out = Vec::new();
        for cart in self.carts.all() {
            let Some(slot) = library.get(device, pack, cart.model(&self.cfg), false) else {
                continue;
            };
            out.push(library.place(
                slot,
                Vec3::new(cart.pos.x, cart.y, cart.pos.y),
                cart.yaw,
                1.0,
            ));
        }
        out
    }

    /// Steps the E hold of the cart in reach (tap = grab/hitch, hold = storage).
    pub fn step_hold(&mut self, id: &str, held: bool, dt: f32, seconds: f32) -> HoldEvent {
        if self.hold_id.as_deref() != Some(id) {
            self.hold.reset();
            self.hold_id = Some(id.to_string());
        }
        self.hold.step(held, dt, seconds)
    }

    /// Forgets a half-done E press.
    pub fn reset_hold(&mut self) {
        self.hold.reset();
        self.hold_id = None;
    }
}
