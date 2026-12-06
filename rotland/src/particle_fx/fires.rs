//! Per-campfire rate emitters (R85): each fire keeps the fraction of a particle it has not
//! spawned yet, so the flame and smoke rates hold at any frame time.

use game::particles::RateEmitter;

/// Flame and smoke emitters for each campfire index.
#[derive(Default)]
pub struct FireEmitters {
    flames: Vec<RateEmitter>,
    smokes: Vec<RateEmitter>,
}

impl FireEmitters {
    /// How many flame particles fire `i` makes in `dt` at `rate` per second.
    pub fn flame(&mut self, i: usize, rate: f32, dt: f32) -> u32 {
        grow(&mut self.flames, i).step(rate, dt)
    }

    /// How many smoke particles fire `i` makes in `dt` at `rate` per second.
    pub fn smoke(&mut self, i: usize, rate: f32, dt: f32) -> u32 {
        grow(&mut self.smokes, i).step(rate, dt)
    }
}

fn grow(v: &mut Vec<RateEmitter>, i: usize) -> &mut RateEmitter {
    if v.len() <= i {
        v.resize_with(i + 1, RateEmitter::default);
    }
    &mut v[i]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_fire_keeps_its_own_fraction() {
        let mut f = FireEmitters::default();
        let a: u32 = (0..60).map(|_| f.flame(0, 40.0, 1.0 / 60.0)).sum();
        let b: u32 = (0..60).map(|_| f.flame(3, 40.0, 1.0 / 60.0)).sum();
        assert_eq!(a, 40);
        assert_eq!(a, b);
        assert_eq!(f.smoke(0, 6.0, 1.0), 6);
    }
}
