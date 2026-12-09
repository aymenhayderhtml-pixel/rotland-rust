//! The order wheel and the order state machine of one follower (companion or dog).

use glam::{Vec2, Vec3};

use super::config::OrdersConfig;

/// One choice on the order wheel, in wheel order (slot 0 is the top).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SquadOrder {
    /// Walk with the player.
    #[default]
    Follow,
    /// Stand where you are.
    HoldPosition,
    /// Go for the zombie the player is looking at.
    AttackTarget,
    /// Walk to the nearest loot and wait there.
    LootNearby,
    /// Run back to the player.
    Retreat,
    /// Walk ahead of the player and watch.
    ScoutAhead,
}

impl SquadOrder {
    /// Wheel slots, clockwise from the top.
    pub const ALL: [Self; 6] = [
        Self::Follow,
        Self::HoldPosition,
        Self::AttackTarget,
        Self::LootNearby,
        Self::Retreat,
        Self::ScoutAhead,
    ];

    pub fn slot(self) -> usize {
        match self {
            Self::Follow => 0,
            Self::HoldPosition => 1,
            Self::AttackTarget => 2,
            Self::LootNearby => 3,
            Self::Retreat => 4,
            Self::ScoutAhead => 5,
        }
    }

    pub fn from_slot(slot: usize) -> Option<Self> {
        Self::ALL.get(slot).copied()
    }

    /// Text on the wheel and in the HUD message.
    pub fn label(self) -> &'static str {
        match self {
            Self::Follow => "Follow",
            Self::HoldPosition => "Hold position",
            Self::AttackTarget => "Attack my target",
            Self::LootNearby => "Loot nearby",
            Self::Retreat => "Retreat to me",
            Self::ScoutAhead => "Scout ahead",
        }
    }
}

/// Smallest aim length (in mouse pixels) that selects a slot.
pub const AIM_DEADZONE: f32 = 12.0; // new: DECISIONS 2026-12-10 (small mouse moves must not pick a slot)
/// Aim is clamped to this length so the angle stays stable.
pub const AIM_MAX: f32 = 200.0; // new: DECISIONS 2026-12-10 (keeps the aim vector from growing forever)

/// Which wheel slot an aim vector points at. Screen coordinates: +x right, +y down.
/// Slot 0 is at the top and the slots run clockwise. `None` when the aim is tiny.
pub fn slot_for_aim(aim: Vec2, slots: usize) -> Option<usize> {
    if slots == 0 || aim.length() < AIM_DEADZONE || !aim.is_finite() {
        return None;
    }
    // Mouse y grows downward; maths y grows upward.
    let angle = (-aim.y).atan2(aim.x);
    let step = std::f32::consts::TAU / slots as f32;
    let clockwise = (std::f32::consts::FRAC_PI_2 - angle).rem_euclid(std::f32::consts::TAU);
    Some(((clockwise / step).round() as usize) % slots)
}

/// Hold-to-open order wheel. The key opens it after `wheelHoldSeconds`; the mouse (or the
/// number keys) chooses a slot; letting go picks it.
#[derive(Clone, Debug, Default)]
pub struct OrderWheel {
    open: bool,
    held: f32,
    aim: Vec2,
    hovered: Option<usize>,
}

impl OrderWheel {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn hovered_slot(&self) -> Option<usize> {
        self.hovered
    }

    pub fn hovered_order(&self) -> Option<SquadOrder> {
        self.hovered.and_then(SquadOrder::from_slot)
    }

    pub fn aim(&self) -> Vec2 {
        self.aim
    }

    /// Chooses a slot directly (number keys 1..6). Ignored while the wheel is closed, and an
    /// out-of-range slot keeps the current choice.
    pub fn set_hover(&mut self, slot: Option<usize>) {
        if !self.open {
            return;
        }
        match slot {
            Some(s) if s >= SquadOrder::ALL.len() => {}
            other => self.hovered = other,
        }
    }

    /// One frame of the wheel. `held` is the key, `mouse_delta` the mouse motion of this frame.
    /// Returns the picked order on the frame the key is released.
    pub fn update(
        &mut self,
        held: bool,
        mouse_delta: (f32, f32),
        dt: f32,
        cfg: &OrdersConfig,
    ) -> Option<SquadOrder> {
        if !held {
            let picked = if self.open {
                self.hovered_order()
            } else {
                None
            };
            self.open = false;
            self.held = 0.0;
            self.aim = Vec2::ZERO;
            self.hovered = None;
            return picked;
        }
        let dt = if dt.is_finite() && dt > 0.0 { dt } else { 0.0 };
        self.held += dt;
        if !self.open && self.held >= cfg.wheel_hold_seconds {
            self.open = true;
            self.aim = Vec2::ZERO;
            self.hovered = None;
        }
        if self.open {
            let delta = Vec2::new(mouse_delta.0, mouse_delta.1);
            if delta.is_finite() {
                self.aim = (self.aim + delta).clamp_length_max(AIM_MAX);
            }
            if let Some(slot) = slot_for_aim(self.aim, SquadOrder::ALL.len()) {
                self.hovered = Some(slot);
            }
        }
        None
    }

    /// Closes the wheel without picking anything (menu opened, player died...).
    pub fn cancel(&mut self) {
        self.open = false;
        self.held = 0.0;
        self.aim = Vec2::ZERO;
        self.hovered = None;
    }
}

/// The order of one follower and where it is walking for it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MemberOrder {
    order: SquadOrder,
    anchor: Option<Vec3>,
    target_id: Option<u64>,
    timer: f32,
}

impl MemberOrder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn order(&self) -> SquadOrder {
        self.order
    }

    pub fn anchor(&self) -> Option<Vec3> {
        self.anchor
    }

    pub fn target_id(&self) -> Option<u64> {
        self.target_id
    }

    pub fn timer(&self) -> f32 {
        self.timer
    }

    /// True when the order is more than plain following.
    pub fn is_active(&self) -> bool {
        self.order != SquadOrder::Follow
    }

    /// Gives a new order. The anchor is where the follower should walk for it.
    #[allow(clippy::too_many_arguments)]
    pub fn apply(
        &mut self,
        order: SquadOrder,
        member: Vec3,
        player: Vec3,
        forward: Vec3,
        target: Option<(u64, Vec3)>,
        loot: Option<Vec3>,
        cfg: &OrdersConfig,
    ) {
        self.order = order;
        self.anchor = None;
        self.target_id = None;
        self.timer = 0.0;
        match order {
            SquadOrder::Follow => {}
            SquadOrder::HoldPosition => self.anchor = Some(member),
            SquadOrder::AttackTarget => match target {
                Some((id, pos)) => {
                    self.target_id = Some(id);
                    self.anchor = Some(pos);
                }
                None => self.order = SquadOrder::Follow,
            },
            SquadOrder::LootNearby => match loot {
                Some(pos) => {
                    self.anchor = Some(pos);
                    self.timer = cfg.loot_seconds;
                }
                None => self.order = SquadOrder::Follow,
            },
            SquadOrder::Retreat => self.anchor = Some(player),
            SquadOrder::ScoutAhead => {
                let ahead = flat(forward);
                let dir = if ahead.length_squared() > 0.0001 {
                    ahead.normalize()
                } else {
                    Vec3::NEG_Z
                };
                self.anchor = Some(player + dir * cfg.scout_ahead_m);
                self.timer = cfg.scout_seconds;
            }
        }
    }

    /// One frame of the order. Keeps the anchor on a moving target and ends timed orders.
    /// Returns the new order when it changed by itself (target gone, timer done, arrived).
    pub fn step(
        &mut self,
        dt: f32,
        member: Vec3,
        player: Vec3,
        target: Option<(u64, Vec3)>,
        cfg: &OrdersConfig,
    ) -> Option<SquadOrder> {
        let dt = if dt.is_finite() && dt > 0.0 { dt } else { 0.0 };
        match self.order {
            SquadOrder::Follow | SquadOrder::HoldPosition => {}
            SquadOrder::AttackTarget => match target {
                Some((id, pos)) if Some(id) == self.target_id => self.anchor = Some(pos),
                Some((id, pos)) => {
                    self.target_id = Some(id);
                    self.anchor = Some(pos);
                }
                None => return Some(self.follow()),
            },
            SquadOrder::LootNearby | SquadOrder::ScoutAhead => {
                self.timer -= dt;
                if self.timer <= 0.0 {
                    return Some(self.follow());
                }
            }
            SquadOrder::Retreat => {
                self.anchor = Some(player);
                if flat_dist(member, player) <= cfg.retreat_distance_m {
                    return Some(self.follow());
                }
            }
        }
        None
    }

    fn follow(&mut self) -> SquadOrder {
        self.order = SquadOrder::Follow;
        self.anchor = None;
        self.target_id = None;
        self.timer = 0.0;
        SquadOrder::Follow
    }
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

fn flat_dist(a: Vec3, b: Vec3) -> f32 {
    flat(a - b).length()
}

/// The nearest of `points` within `radius` of `from` (flat distance).
pub fn nearest_point(from: Vec3, points: &[Vec3], radius: f32) -> Option<Vec3> {
    let mut best: Option<(Vec3, f32)> = None;
    for &p in points {
        if !p.is_finite() {
            continue;
        }
        let d = flat_dist(from, p);
        if d > radius {
            continue;
        }
        if best.is_none_or(|(_, bd)| d < bd) {
            best = Some((p, d));
        }
    }
    best.map(|(p, _)| p)
}

/// The live zombie in front of the player that fits `range_m` best (closest, most centered).
pub fn pick_attack_target(
    player: Vec3,
    forward: Vec3,
    zombies: &[(u64, Vec3, bool)],
    range_m: f32,
) -> Option<(u64, Vec3)> {
    if range_m <= 0.0 {
        return None;
    }
    let fwd = flat(forward);
    let fwd = if fwd.length_squared() > 0.0001 {
        fwd.normalize()
    } else {
        Vec3::NEG_Z
    };
    let mut best: Option<(u64, Vec3, f32)> = None;
    for &(id, pos, dead) in zombies {
        if dead || !pos.is_finite() {
            continue;
        }
        let to = flat(pos - player);
        let dist = to.length();
        if dist > range_m {
            continue;
        }
        let facing = if dist > 0.001 {
            to.dot(fwd) / dist
        } else {
            1.0
        };
        if facing <= 0.0 {
            continue;
        }
        let score = facing * 2.0 - dist / range_m;
        if best.is_none_or(|(_, _, s)| score > s) {
            best = Some((id, pos, score));
        }
    }
    best.map(|(id, pos, _)| (id, pos))
}
