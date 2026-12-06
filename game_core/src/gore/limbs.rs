//! Limb loss on one zombie (R87): which limb a hit is on, the loss itself (Low never loses one),
//! and the joints a lost limb takes with it. Pure rules; data in `gore.json`.

use glam::Vec3;

use super::GoreConfig;

/// Where a limb is cut: the cut joint, the cut point in its bind space, the outward axis of the
/// cut in its bind space (from the parent joint out through the cut) and every joint below the cut
/// (the cut joint included).
#[derive(Clone, Debug, PartialEq)]
pub struct LimbCut {
    pub joint: usize,
    pub anchor: Vec3,
    pub axis: Vec3,
    pub subtree: Vec<usize>,
}

/// A limb that came off: its index in `GoreConfig::limbs` and where it was cut.
#[derive(Clone, Debug, PartialEq)]
pub struct LostLimb {
    pub limb: usize,
    pub cut: LimbCut,
}

/// What a loss did: whether it kills the zombie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LossOutcome {
    pub limb: usize,
    pub lethal: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LimbState {
    pub lost: Vec<LostLimb>,
}

impl LimbState {
    pub fn is_lost(&self, limb: usize) -> bool {
        self.lost.iter().any(|l| l.limb == limb)
    }

    /// Losing an arm (any non-lethal limb) makes the zombie bite weaker.
    pub fn any_lost_non_lethal(&self, cfg: &GoreConfig) -> bool {
        self.lost.iter().any(|l| cfg.limbs.get(l.limb).is_some_and(|d| !d.lethal))
    }

    /// Records a loss of `limb` at `cut`. Returns None when gore is off (`enabled` false), the limb
    /// is already gone, or the index is unknown. The caller works out the cut from the rig.
    pub fn lose(&mut self, cfg: &GoreConfig, limb: usize, enabled: bool, cut: LimbCut) -> Option<LossOutcome> {
        if !enabled || self.is_lost(limb) {
            return None;
        }
        let def = cfg.limbs.get(limb)?;
        self.lost.push(LostLimb { limb, cut });
        Some(LossOutcome { limb, lethal: def.lethal })
    }
}

/// The limb a hit at `point` (model space) is on: the limb whose nearest joint is closest, if that
/// joint is within `radius`. Lost limbs are never picked. `joint_point` gives a joint's model-space
/// position by name (None if the rig lacks it).
pub fn pick_limb(
    cfg: &GoreConfig,
    state: &LimbState,
    joint_point: &dyn Fn(&str) -> Option<Vec3>,
    point: Vec3,
    radius: f32,
) -> Option<usize> {
    let mut best: Option<(f32, usize)> = None;
    for (i, def) in cfg.limbs.iter().enumerate() {
        if state.is_lost(i) {
            continue;
        }
        for name in &def.joints {
            let Some(p) = joint_point(name) else { continue };
            let d = p.distance(point);
            if d <= radius && best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, i));
            }
        }
    }
    best.map(|(_, i)| i)
}

/// The joints in the subtree rooted at `root` (`root` included), by walking each joint's parent
/// chain. `parents[j]` is joint j's parent index.
pub fn subtree_of(parents: &[Option<usize>], root: usize) -> Vec<usize> {
    (0..parents.len())
        .filter(|&j| {
            let mut cur = Some(j);
            let mut steps = 0;
            while let Some(c) = cur {
                if c == root {
                    return true;
                }
                steps += 1;
                if steps > parents.len() {
                    return false;
                }
                cur = parents[c];
            }
            false
        })
        .collect()
}
