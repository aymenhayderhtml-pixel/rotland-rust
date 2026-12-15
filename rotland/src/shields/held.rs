//! Shield held in the off hand (V10 C7-WIRE). Which shield the bag holds, and how melee bites hit it.
//! No engine types except the bag, so the rules stay easy to test.

use game::Inventory;

use super::block::ShieldState;
use super::config::ShieldsConfig;

/// The shield in the off hand: its item id and its wear state.
pub type HeldShield = (String, ShieldState);

/// The first shield item id in the hotbar slots (the first `hotbar_slots` bag slots), if any.
/// A shield kept deeper in the bag does not raise. // new: DECISIONS 2026-12-11 (QD: hotbar or off-hand slot only)
pub fn shield_in_bag(inv: &Inventory, cfg: &ShieldsConfig, hotbar_slots: usize) -> Option<String> {
    inv.slots()
        .iter()
        .take(hotbar_slots)
        .flatten()
        .find(|s| s.count > 0 && cfg.get(&s.item_id).is_some())
        .map(|s| s.item_id.clone())
}

/// Keeps `held` in step with the bag. A new shield starts fresh; no shield clears it.
pub fn sync_held(held: &mut Option<HeldShield>, bag_id: Option<&str>, cfg: &ShieldsConfig, raise: bool) {
    let Some(def) = bag_id.and_then(|id| cfg.get(id).map(|d| (id, d))) else {
        *held = None;
        return;
    };
    let (id, def) = def;
    let same = held.as_ref().is_some_and(|(hid, _)| hid == id);
    if !same {
        *held = Some((id.to_string(), ShieldState::new(def)));
    }
    if let Some((_, st)) = held.as_mut() {
        st.set_raised(raise);
    }
}

/// Runs melee bites through a raised shield. Returns the damage per bite that still gets through.
/// `forward` is the player's facing and `to_attacker` points from the player to the attacker (xz).
#[cfg_attr(not(test), allow(dead_code))] // the app uses `block_bites_cost`; tests keep this shape
pub fn block_bites(
    held: &mut Option<HeldShield>,
    cfg: &ShieldsConfig,
    forward: [f32; 2],
    to_attacker: [f32; 2],
    bites: &[f32],
) -> Vec<f32> {
    block_bites_cost(held, cfg, forward, to_attacker, bites).0
}

/// Same as `block_bites`, and also returns the stamina the blocks cost in total.
pub fn block_bites_cost(
    held: &mut Option<HeldShield>,
    cfg: &ShieldsConfig,
    forward: [f32; 2],
    to_attacker: [f32; 2],
    bites: &[f32],
) -> (Vec<f32>, f32) {
    let Some((id, st)) = held.as_mut() else {
        return (bites.to_vec(), 0.0);
    };
    let Some(def) = cfg.get(id.as_str()) else {
        return (bites.to_vec(), 0.0);
    };
    let mut cost = 0.0;
    let out = bites
        .iter()
        .map(|&d| {
            let r = st.resolve_melee(def, forward, to_attacker, d);
            cost += r.stamina_cost;
            r.damage
        })
        .collect();
    (out, cost)
}

/// Runs one bullet or spitter-spit hit through a raised shield. Returns the damage that gets through.
/// `forward` is the player's facing and `from` points from the player to the shooter/splash (xz).
pub fn block_bullet(
    held: &mut Option<HeldShield>,
    cfg: &ShieldsConfig,
    forward: [f32; 2],
    from: [f32; 2],
    damage: f32,
) -> f32 {
    let Some((id, st)) = held.as_mut() else {
        return damage;
    };
    let Some(def) = cfg.get(id.as_str()) else {
        return damage;
    };
    st.resolve_bullet(def, forward, from, damage)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> ShieldsConfig {
        ShieldsConfig::from_json(
            r#"{"shields":{"shield_wood":{"blockArcDeg":120.0,"meleeBlock":0.8,"bulletBlock":0.0,
            "maxHits":2,"walkMul":1.0,"staminaPerHit":5.0}}}"#,
        )
        .expect("test shield json")
    }

    #[test]
    fn raised_shield_blocks_front_bite_and_breaks() {
        let cfg = cfg();
        let mut held = None;
        sync_held(&mut held, Some("shield_wood"), &cfg, true);
        let front = block_bites(&mut held, &cfg, [0.0, -1.0], [0.0, -1.0], &[10.0]);
        assert!((front[0] - 2.0).abs() < 1e-4);
        let _ = block_bites(&mut held, &cfg, [0.0, -1.0], [0.0, -1.0], &[10.0]);
        let (_, st) = held.as_ref().expect("held");
        assert!(st.broken());
    }

    #[test]
    fn lowered_or_side_bite_passes_full_damage() {
        let cfg = cfg();
        let mut held = None;
        sync_held(&mut held, Some("shield_wood"), &cfg, false);
        let out = block_bites(&mut held, &cfg, [0.0, -1.0], [0.0, -1.0], &[10.0]);
        assert_eq!(out, vec![10.0]);
    }

    #[test]
    fn no_shield_clears_held() {
        let cfg = cfg();
        let mut held = None;
        sync_held(&mut held, Some("shield_wood"), &cfg, true);
        sync_held(&mut held, None, &cfg, true);
        assert!(held.is_none());
    }

    #[test]
    fn riot_shield_stops_part_of_a_front_bullet() {
        let cfg = ShieldsConfig::from_json(
            r#"{"shields":{"shield_riot":{"blockArcDeg":130.0,"meleeBlock":0.9,"bulletBlock":0.5,
            "maxHits":3,"walkMul":0.6,"staminaPerHit":6.0}}}"#,
        )
        .expect("test shield json");
        let mut held = None;
        sync_held(&mut held, Some("shield_riot"), &cfg, true);
        assert!((block_bullet(&mut held, &cfg, [0.0, -1.0], [0.0, -1.0], 20.0) - 10.0).abs() < 1e-4);
        // A shot from behind is not stopped.
        assert_eq!(block_bullet(&mut held, &cfg, [0.0, -1.0], [0.0, 1.0], 20.0), 20.0);
    }
}
