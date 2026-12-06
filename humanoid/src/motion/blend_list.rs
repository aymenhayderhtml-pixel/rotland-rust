use super::*;

pub(super) struct ClipBlendList<T> {
    pub(super) items: [Option<(T, f32)>; 6], // new: DECISIONS 2026-11-23
    pub(super) len: usize,
}

impl<T: Copy> ClipBlendList<T> {
    pub(super) fn new() -> Self {
        Self {
            items: [None; 6], // new: DECISIONS 2026-11-23
            len: 0,
        }
    }

    pub(super) fn push(&mut self, clip: T, weight: f32) {
        if weight > WEIGHT_EPSILON && self.len < self.items.len() {
            self.items[self.len] = Some((clip, weight));
            self.len += 1;
        }
    }

    pub(super) fn push_dir(&mut self, walk: Option<T>, run: Option<T>, dir_w: f32, run_frac: f32) {
        if dir_w <= WEIGHT_EPSILON {
            return;
        }
        match (walk, run) {
            (Some(w), Some(r)) => {
                self.push(w, dir_w * (1.0 - run_frac));
                self.push(r, dir_w * run_frac);
            }
            (Some(w), None) => self.push(w, dir_w),
            (None, Some(r)) => self.push(r, dir_w),
            (None, None) => {}
        }
    }

    pub(super) fn total_weight(&self) -> f32 {
        self.items[..self.len].iter().flatten().map(|(_, w)| *w).sum()
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = (T, f32)> + '_ {
        self.items[..self.len].iter().flatten().copied()
    }
}
