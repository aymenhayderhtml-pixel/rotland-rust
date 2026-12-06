//! Cap, lifetime and settle rules for ragdolls and corpses (R86). Pure, no physics.

/// Active ragdolls, oldest first. When a new one needs room, the oldest becomes a plain corpse.
#[derive(Clone, Debug, Default)]
pub struct RagdollPool {
    cap: usize,
    /// (zombie id, seconds since it started)
    active: Vec<(u64, f32)>,
}

impl RagdollPool {
    pub fn new(cap: usize) -> Self {
        Self { cap, active: Vec::with_capacity(cap) }
    }

    pub fn cap(&self) -> usize {
        self.cap
    }

    /// Changes the cap (graphics preset). Lowering it evicts the oldest; returns the evicted ids.
    pub fn set_cap(&mut self, cap: usize) -> Vec<u64> {
        self.cap = cap;
        let mut evicted = Vec::new();
        while self.active.len() > self.cap {
            evicted.push(self.active.remove(0).0);
        }
        evicted
    }

    /// Adds a ragdoll. Returns the id of the oldest one that was turned into a corpse to make room
    /// (None when there was room, or the cap is 0 and the new one is refused).
    pub fn admit(&mut self, id: u64) -> Option<u64> {
        if self.cap == 0 {
            return None;
        }
        let evicted = if self.active.len() >= self.cap { Some(self.active.remove(0).0) } else { None };
        self.active.push((id, 0.0));
        evicted
    }

    /// Ages every active ragdoll by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        for (_, age) in &mut self.active {
            *age += dt;
        }
    }

    /// Takes a ragdoll out (it settled, or its zombie was removed). True when it was active.
    pub fn remove(&mut self, id: u64) -> bool {
        match self.active.iter().position(|(i, _)| *i == id) {
            Some(k) => {
                self.active.remove(k);
                true
            }
            None => false,
        }
    }

    pub fn contains(&self, id: u64) -> bool {
        self.active.iter().any(|(i, _)| *i == id)
    }

    pub fn len(&self) -> usize {
        self.active.len()
    }

    pub fn is_empty(&self) -> bool {
        self.active.is_empty()
    }

    pub fn ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.active.iter().map(|(i, _)| *i)
    }
}

/// Dead bodies to remove so that at most `cap` stay. `dead` is (id, seconds dead); the longest
/// dead go first. Returns the ids to remove.
pub fn corpses_to_drop(dead: &[(u64, f32)], cap: usize) -> Vec<u64> {
    if dead.len() <= cap {
        return Vec::new();
    }
    let mut sorted: Vec<(u64, f32)> = dead.to_vec();
    sorted.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    sorted[..dead.len() - cap].iter().map(|(i, _)| *i).collect()
}

/// How far a corpse has sunk (metres, 0 = not sinking yet). It starts sinking `sink_seconds`
/// before its lifetime ends and reaches `sink_depth` at the end.
pub fn sink_offset(dead_for: f32, corpse_seconds: f32, sink_seconds: f32, sink_depth: f32) -> f32 {
    let start = corpse_seconds - sink_seconds;
    if sink_seconds <= 0.0 || dead_for <= start {
        return 0.0;
    }
    let t = ((dead_for - start) / sink_seconds).clamp(0.0, 1.0);
    t * sink_depth
}

/// Decides when a ragdoll has come to rest. Counts time while the fastest body is slower than
/// `speed` and reports true after `seconds` of rest, or after `max_seconds` in total.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SettleTracker {
    rest_time: f32,
    total_time: f32,
}

impl SettleTracker {
    /// Advances by `dt` with the fastest body speed `max_body_speed`. True when settled or timed out.
    pub fn step(&mut self, dt: f32, max_body_speed: f32, speed: f32, seconds: f32, max_seconds: f32) -> bool {
        self.total_time += dt;
        if max_body_speed < speed {
            self.rest_time += dt;
        } else {
            self.rest_time = 0.0;
        }
        self.rest_time >= seconds || self.total_time >= max_seconds
    }
}
