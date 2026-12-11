//! Pure block math for held shields (V10 C7). No engine types here.

use super::config::ShieldDef;

/// Result of one melee hit against a raised shield.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeleeBlock {
    /// Damage that still gets through.
    pub damage: f32,
    /// Stamina the block costs (0 when the shield did not block).
    pub stamina_cost: f32,
    /// True when this hit was blocked.
    pub blocked: bool,
    /// True when this blocked hit broke the shield.
    pub broke: bool,
}

/// Wear and raise state of the shield held in the off hand. Keep one per player.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShieldState {
    pub hits_left: u32,
    pub raised: bool,
}

/// True when `to_attacker` lies inside the front cone of `forward` (both are xz vectors).
pub fn in_front(forward: [f32; 2], to_attacker: [f32; 2], arc_deg: f32) -> bool {
    let fl = (forward[0] * forward[0] + forward[1] * forward[1]).sqrt();
    let al = (to_attacker[0] * to_attacker[0] + to_attacker[1] * to_attacker[1]).sqrt();
    if fl < 1e-6 || al < 1e-6 {
        return false;
    }
    let dot = (forward[0] * to_attacker[0] + forward[1] * to_attacker[1]) / (fl * al);
    let half = (arc_deg.clamp(0.0, 360.0) * 0.5).to_radians();
    dot >= half.cos()
}

impl ShieldState {
    /// A fresh, lowered shield with full durability.
    pub fn new(def: &ShieldDef) -> Self {
        Self { hits_left: def.max_hits, raised: false }
    }

    /// True once the shield has taken its last hit.
    pub fn broken(&self) -> bool {
        self.hits_left == 0
    }

    /// Raise or lower the shield from the guard button. A broken shield cannot be raised.
    pub fn set_raised(&mut self, want: bool) {
        self.raised = want && !self.broken();
    }

    /// Walk speed multiplier: the riot shield slows you only while raised.
    pub fn walk_multiplier(&self, def: &ShieldDef) -> f32 {
        if self.raised && !self.broken() { def.walk_mul.clamp(0.0, 1.0) } else { 1.0 }
    }

    /// Resolves a melee hit. `forward` is the player's facing, `to_attacker` points from player to attacker.
    pub fn resolve_melee(&mut self, def: &ShieldDef, forward: [f32; 2], to_attacker: [f32; 2], damage: f32) -> MeleeBlock {
        let damage = damage.max(0.0);
        if !self.can_block(def, forward, to_attacker) {
            return MeleeBlock { damage, stamina_cost: 0.0, blocked: false, broke: false };
        }
        let out = damage * (1.0 - def.melee_block.clamp(0.0, 1.0));
        let broke = self.spend_hit();
        MeleeBlock { damage: out, stamina_cost: def.stamina_per_hit.max(0.0), blocked: true, broke }
    }

    /// Resolves a bullet hit. Wood passes bullets (`bullet_block` 0); riot stops part of them.
    pub fn resolve_bullet(&mut self, def: &ShieldDef, forward: [f32; 2], to_attacker: [f32; 2], damage: f32) -> f32 {
        let damage = damage.max(0.0);
        if def.bullet_block <= 0.0 || !self.can_block(def, forward, to_attacker) {
            return damage;
        }
        let out = damage * (1.0 - def.bullet_block.clamp(0.0, 1.0));
        self.spend_hit();
        out
    }

    fn can_block(&self, def: &ShieldDef, forward: [f32; 2], to_attacker: [f32; 2]) -> bool {
        self.raised && !self.broken() && in_front(forward, to_attacker, def.block_arc_deg)
    }

    /// Takes one hit off the shield. Returns true when that hit broke it.
    fn spend_hit(&mut self) -> bool {
        self.hits_left = self.hits_left.saturating_sub(1);
        if self.broken() {
            self.raised = false;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wood() -> ShieldDef {
        ShieldDef { block_arc_deg: 110.0, melee_block: 0.9, bullet_block: 0.0, max_hits: 2, walk_mul: 1.0, stamina_per_hit: 8.0 }
    }

    fn riot() -> ShieldDef {
        ShieldDef { block_arc_deg: 130.0, melee_block: 0.9, bullet_block: 0.5, max_hits: 30, walk_mul: 0.6, stamina_per_hit: 6.0 }
    }

    const FWD: [f32; 2] = [0.0, 1.0];

    #[test]
    fn front_cone_edges() {
        assert!(in_front(FWD, [0.0, 1.0], 110.0));
        assert!(in_front(FWD, [0.3, 1.0], 110.0));
        assert!(!in_front(FWD, [0.0, -1.0], 110.0));
        assert!(!in_front(FWD, [1.0, 0.0], 110.0));
        assert!(!in_front([0.0, 0.0], [0.0, 1.0], 110.0));
    }

    #[test]
    fn lowered_shield_does_not_block() {
        let def = wood();
        let mut s = ShieldState::new(&def);
        let r = s.resolve_melee(&def, FWD, [0.0, 1.0], 20.0);
        assert!(!r.blocked);
        assert_eq!(r.damage, 20.0);
        assert_eq!(s.hits_left, 2);
    }

    #[test]
    fn raised_wood_blocks_front_and_breaks() {
        let def = wood();
        let mut s = ShieldState::new(&def);
        s.set_raised(true);
        let first = s.resolve_melee(&def, FWD, [0.0, 1.0], 20.0);
        assert!(first.blocked && !first.broke);
        assert!((first.damage - 2.0).abs() < 1e-5);
        assert_eq!(first.stamina_cost, 8.0);
        // Hit from behind is not blocked and costs nothing.
        let back = s.resolve_melee(&def, FWD, [0.0, -1.0], 20.0);
        assert!(!back.blocked);
        assert_eq!(s.hits_left, 1);
        let second = s.resolve_melee(&def, FWD, [0.0, 1.0], 20.0);
        assert!(second.broke);
        assert!(s.broken());
        assert!(!s.raised);
        s.set_raised(true);
        assert!(!s.raised, "a broken shield cannot be raised");
    }

    #[test]
    fn wood_lets_bullets_through_riot_stops_some() {
        let w = wood();
        let mut ws = ShieldState::new(&w);
        ws.set_raised(true);
        assert_eq!(ws.resolve_bullet(&w, FWD, [0.0, 1.0], 30.0), 30.0);
        assert_eq!(ws.hits_left, 2);

        let r = riot();
        let mut rs = ShieldState::new(&r);
        rs.set_raised(true);
        assert!((rs.resolve_bullet(&r, FWD, [0.0, 1.0], 30.0) - 15.0).abs() < 1e-5);
        assert_eq!(rs.hits_left, 29);
    }

    #[test]
    fn riot_walk_slow_only_when_raised() {
        let r = riot();
        let mut s = ShieldState::new(&r);
        assert_eq!(s.walk_multiplier(&r), 1.0);
        s.set_raised(true);
        assert!((s.walk_multiplier(&r) - 0.6).abs() < 1e-6);
    }
}
