//! Camp wall sectors (R79 S3 "weak camp wall"): the camp wall is split into equal angle sectors round the
//! camp centre. Breaches (zombies pressing on the wall) add to a sector; the weakest sector is the one with
//! the most breach pressure left after its defence (`defence`, set by the caller; 0 when unknown).

use std::f32::consts::TAU;

#[derive(Clone, Debug, PartialEq)]
pub struct CampSectors {
    breaches: Vec<f32>,
    defence: Vec<f32>,
}

impl CampSectors {
    pub fn new(count: usize) -> Self {
        let n = count.max(1);
        Self {
            breaches: vec![0.0; n],
            defence: vec![0.0; n],
        }
    }

    pub fn count(&self) -> usize {
        self.breaches.len()
    }

    /// The sector index of an offset from the camp centre (x, z). Sector 0 starts at -x and turns
    /// clockwise seen from above; the split is only a label, so any fixed split works.
    pub fn sector_of(&self, offset_x: f32, offset_z: f32) -> usize {
        let n = self.count();
        let angle = offset_z.atan2(offset_x) + TAU / 2.0;
        let idx = (angle / TAU * n as f32).floor() as isize;
        idx.rem_euclid(n as isize) as usize
    }

    pub fn add_breach(&mut self, sector: usize, amount: f32) {
        if let Some(b) = self.breaches.get_mut(sector) {
            *b += amount.max(0.0);
        }
    }

    /// Sets how well a sector is defended (guards, turrets, wall pieces). Not used for decay.
    pub fn set_defence(&mut self, sector: usize, defence: f32) {
        if let Some(d) = self.defence.get_mut(sector) {
            *d = defence.max(0.0);
        }
    }

    pub fn breaches(&self, sector: usize) -> f32 {
        self.breaches.get(sector).copied().unwrap_or(0.0)
    }

    /// Current defence value for `sector` (0 if out of range).
    pub fn defence(&self, sector: usize) -> f32 {
        self.defence.get(sector).copied().unwrap_or(0.0)
    }

    /// Slices of `(breaches, defence)` across all sectors.
    pub fn sector_scores(&self) -> (&[f32], &[f32]) {
        (&self.breaches, &self.defence)
    }

    pub fn scale(&mut self, factor: f32) {
        let f = factor.clamp(0.0, 1.0);
        self.breaches.iter_mut().for_each(|b| *b *= f);
    }

    /// The sector with the most breach pressure above its defence, or None when no sector has any.
    pub fn weakest(&self) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for (i, (b, d)) in self.breaches.iter().zip(&self.defence).enumerate() {
            let weakness = b - d;
            if weakness > 0.0 && best.is_none_or(|(_, w)| weakness > w) {
                best = Some((i, weakness));
            }
        }
        best.map(|(i, _)| i)
    }

    /// Returns the weakest sector even when no breaches exceed defence yet (picks the lowest
    /// `defence - breaches` across all sectors).
    pub fn weakest_or_least_defended(&self) -> usize {
        if let Some(w) = self.weakest() {
            return w;
        }
        let mut best = (0usize, f32::NEG_INFINITY);
        for (i, (b, d)) in self.breaches.iter().zip(&self.defence).enumerate() {
            let score = b - d;
            if score > best.1 {
                best = (i, score);
            }
        }
        best.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opposite_offsets_land_in_different_sectors() {
        let s = CampSectors::new(8);
        assert_ne!(s.sector_of(10.0, 0.0), s.sector_of(-10.0, 0.0));
        assert_ne!(s.sector_of(0.0, 10.0), s.sector_of(0.0, -10.0));
    }

    #[test]
    fn every_angle_gets_a_valid_sector() {
        let s = CampSectors::new(8);
        for k in 0..64 {
            let a = k as f32 / 64.0 * TAU;
            assert!(s.sector_of(a.cos(), a.sin()) < 8);
        }
    }

    #[test]
    fn weakest_is_the_most_pressed_undefended_sector() {
        let mut s = CampSectors::new(4);
        assert_eq!(s.weakest(), None);
        s.add_breach(1, 2.0);
        s.add_breach(3, 5.0);
        assert_eq!(s.weakest(), Some(3));
        s.set_defence(3, 4.0);
        assert_eq!(s.weakest(), Some(1));
        s.set_defence(1, 9.0);
        assert_eq!(s.weakest(), Some(3));
        s.set_defence(3, 9.0);
        assert_eq!(s.weakest(), None);
    }

    #[test]
    fn breaches_decay_to_nothing() {
        let mut s = CampSectors::new(4);
        s.add_breach(0, 1.0);
        s.scale(0.0);
        assert_eq!(s.breaches(0), 0.0);
        assert_eq!(s.weakest(), None);
    }
}
