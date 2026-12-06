use super::*;

pub(super) fn pick_stop_floors(floors: u32, count: usize) -> Vec<u32> {
    let top = floors.saturating_sub(1);
    if top <= 2 || count == 0 {
        return vec![top];
    }
    let lo = ((floors as f32 * 0.25).ceil() as u32).max(1); // new: DECISIONS 2026-11-27 (25%..85% stop floors)
    let hi = ((floors as f32 * 0.85).floor() as u32).min(top.saturating_sub(2)).max(lo); // new: DECISIONS 2026-11-27
    let mut out = Vec::with_capacity(count + 1);
    if count == 1 {
        out.push((lo + hi) / 2);
    } else {
        for k in 0..count {
            let target = lo + ((k as u32) * (hi - lo) + (count as u32 - 1) / 2) / (count as u32 - 1);
            let min_allowed = out.last().map_or(1, |&p| p + 2);
            let f = target.max(min_allowed).min(top.saturating_sub(2));
            if out.last().is_none_or(|&p| f >= p + 2) {
                out.push(f);
            }
        }
    }
    out.push(top);
    out
}

pub(super) fn pick_weighted_stop(weights: &[StopKindWeight], rng: &mut DotnetRandom) -> StopKind {
    let total: f32 = weights.iter().map(|w| w.weight.max(0.0)).sum();
    if total <= 0.0 {
        return StopKind::Office;
    }
    let mut roll = rng.next_double() as f32 * total;
    for w in weights {
        roll -= w.weight.max(0.0);
        if roll <= 0.0 {
            return w.kind;
        }
    }
    weights.last().map_or(StopKind::Office, |w| w.kind)
}
