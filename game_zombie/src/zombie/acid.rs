//! Spitter acid (V10 Z1): the blob in flight, the splash it leaves and the puddles that hurt.
//! Pure: the caller steps it with `dt`; no physics and no rendering here.

use glam::Vec3;

use super::specials::SpecialSpit;

/// Height (m) of the blob's arc at the middle of its flight.
const ARC_HEIGHT: f32 = 0.6; // new: DECISIONS 2026-12-09 (a visible lob over the ground)
/// A blob never lands sooner than this (s), even point blank.
const MIN_TRAVEL_SECONDS: f32 = 0.05; // new: DECISIONS 2026-12-09 (avoids a divide by a zero speed)
/// Puddles thinner than this (s) are removed.
const PUDDLE_EXPIRE_EPS: f32 = 1e-4;

/// One acid blob in flight: the two ends, how long it has flown, and what its splash leaves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AcidBlob {
    pub from: Vec3,
    pub to: Vec3,
    pub elapsed: f32,
    pub travel_seconds: f32,
    pub damage: f32,
    pub radius: f32,
    pub seconds: f32,
    pub player_dps: f32,
    pub zombie_dps: f32,
}

impl AcidBlob {
    /// A blob launched from `from` (the spitter's mouth) that lands where `spit` aimed.
    pub fn from_spit(spit: SpecialSpit, from: Vec3) -> Self {
        Self {
            from,
            to: spit.target,
            elapsed: 0.0,
            travel_seconds: spit.travel_seconds.max(MIN_TRAVEL_SECONDS),
            damage: spit.damage,
            radius: spit.puddle_radius,
            seconds: spit.puddle_seconds,
            player_dps: spit.player_dps,
            zombie_dps: spit.zombie_dps,
        }
    }

    /// Flight progress in `0..=1`.
    pub fn progress(&self) -> f32 {
        if self.travel_seconds <= 0.0 {
            1.0
        } else {
            (self.elapsed / self.travel_seconds).clamp(0.0, 1.0)
        }
    }

    /// Advances the blob by `dt`. Returns its position this frame and whether it landed (last step).
    pub fn step(&mut self, dt: f32) -> (Vec3, bool) {
        let dt = if dt.is_finite() && dt > 0.0 { dt } else { 0.0 };
        self.elapsed = (self.elapsed + dt).min(self.travel_seconds);
        let t = self.progress();
        let arc = (std::f32::consts::PI * t).sin() * ARC_HEIGHT;
        (self.from.lerp(self.to, t) + Vec3::Y * arc, t >= 1.0)
    }

    /// The puddle this blob leaves when it lands.
    pub fn splash(&self) -> AcidSplash {
        AcidSplash {
            pos: self.to,
            from: self.from,
            radius: self.radius,
            seconds: self.seconds,
            damage: self.damage,
            player_dps: self.player_dps,
            zombie_dps: self.zombie_dps,
        }
    }
}

/// Where an acid blob landed and what it does there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AcidSplash {
    pub pos: Vec3,
    /// Where the blob was launched from (the spitter), for front/back checks.
    pub from: Vec3,
    pub radius: f32,
    pub seconds: f32,
    /// One-off hit on whoever stands in it when it lands.
    pub damage: f32,
    pub player_dps: f32,
    pub zombie_dps: f32,
}

impl AcidSplash {
    /// True when `point` is inside the splash (flat distance, so height does not matter).
    pub fn hits(&self, point: Vec3) -> bool {
        flat_inside(self.pos, point, self.radius)
    }
}

/// One puddle on the ground, fading as its seconds run out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AcidPuddle {
    pub pos: Vec3,
    pub radius: f32,
    pub remaining: f32,
    pub duration: f32,
    pub player_dps: f32,
    pub zombie_dps: f32,
}

impl AcidPuddle {
    /// Remaining lifetime fraction in `0.0..=1.0` (for the ground disc's fade).
    pub fn alpha(&self) -> f32 {
        if self.duration <= 0.0 {
            0.0
        } else {
            (self.remaining / self.duration).clamp(0.0, 1.0)
        }
    }

    /// True when `point` stands in the puddle (flat distance).
    pub fn contains(&self, point: Vec3) -> bool {
        flat_inside(self.pos, point, self.radius)
    }
}

/// Every live acid puddle: spawned by spitter splashes, ticked once a frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AcidPuddles {
    puddles: Vec<AcidPuddle>,
}

impl AcidPuddles {
    pub fn new() -> Self {
        Self { puddles: Vec::new() }
    }

    /// Adds a puddle from a landed splash. Bad numbers (not finite, no radius or time) are ignored.
    pub fn spawn(&mut self, splash: AcidSplash) {
        if !splash.pos.is_finite() || splash.radius <= 0.0 || splash.seconds <= 0.0 {
            return;
        }
        self.puddles.push(AcidPuddle {
            pos: splash.pos,
            radius: splash.radius,
            remaining: splash.seconds,
            duration: splash.seconds,
            player_dps: splash.player_dps.max(0.0),
            zombie_dps: splash.zombie_dps.max(0.0),
        });
    }

    /// Ages every puddle by `dt` and drops the expired ones.
    pub fn update(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        for p in &mut self.puddles {
            p.remaining -= dt;
        }
        self.puddles.retain(|p| p.remaining > PUDDLE_EXPIRE_EPS);
    }

    /// `(player_dps, zombie_dps)` at `pos`: the strongest puddle covering it.
    pub fn damage_at(&self, pos: Vec3) -> (f32, f32) {
        let mut player_dps = 0.0_f32;
        let mut zombie_dps = 0.0_f32;
        for p in &self.puddles {
            if p.contains(pos) {
                player_dps = player_dps.max(p.player_dps);
                zombie_dps = zombie_dps.max(p.zombie_dps);
            }
        }
        (player_dps, zombie_dps)
    }

    /// The live puddles, for drawing.
    pub fn active(&self) -> &[AcidPuddle] {
        &self.puddles
    }

    pub fn len(&self) -> usize {
        self.puddles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.puddles.is_empty()
    }

    pub fn clear(&mut self) {
        self.puddles.clear();
    }
}

/// Flat (XZ) distance test, so a puddle hurts feet and torso alike.
fn flat_inside(centre: Vec3, point: Vec3, radius: f32) -> bool {
    if !point.is_finite() || radius <= 0.0 {
        return false;
    }
    let dx = point.x - centre.x;
    let dz = point.z - centre.z;
    dx * dx + dz * dz <= radius * radius
}

#[cfg(test)]
mod tests {
    use super::*;

    fn splash(pos: Vec3, player_dps: f32, zombie_dps: f32) -> AcidSplash {
        AcidSplash {
            pos,
            from: Vec3::ZERO,
            radius: 2.0,
            seconds: 3.0,
            damage: 5.0,
            player_dps,
            zombie_dps,
        }
    }

    #[test]
    fn blob_flies_then_lands_at_the_target() {
        let spit = SpecialSpit {
            target: Vec3::new(10.0, 0.0, 0.0),
            damage: 6.0,
            travel_seconds: 0.5,
            puddle_radius: 2.0,
            puddle_seconds: 5.0,
            player_dps: 4.0,
            zombie_dps: 1.0,
        };
        let mut blob = AcidBlob::from_spit(spit, Vec3::new(0.0, 1.0, 0.0));
        let (pos, landed) = blob.step(0.25);
        assert!(!landed, "halfway is still flying");
        assert!((pos.x - 5.0).abs() < 1e-4);
        assert!(pos.y > 0.0, "the blob arcs upward");
        let (pos, landed) = blob.step(0.25);
        assert!(landed);
        assert!((pos.x - 10.0).abs() < 1e-4);
        let splash = blob.splash();
        assert_eq!(splash.pos, spit.target);
        assert!((splash.radius - 2.0).abs() < 1e-5);
        assert!((splash.damage - 6.0).abs() < 1e-5);
    }

    #[test]
    fn puddle_hurts_inside_and_expires() {
        let mut puddles = AcidPuddles::new();
        puddles.spawn(splash(Vec3::new(2.0, 0.0, 2.0), 4.0, 1.5));
        assert_eq!(puddles.len(), 1);
        assert_eq!(puddles.damage_at(Vec3::new(2.0, 5.0, 2.0)), (4.0, 1.5), "height does not matter");
        assert_eq!(puddles.damage_at(Vec3::new(9.0, 0.0, 9.0)), (0.0, 0.0), "outside the radius");
        puddles.update(3.5);
        assert!(puddles.is_empty(), "expired puddles are removed");
    }

    #[test]
    fn overlapping_puddles_keep_the_strongest() {
        let mut puddles = AcidPuddles::new();
        puddles.spawn(splash(Vec3::ZERO, 2.0, 1.0));
        puddles.spawn(splash(Vec3::ZERO, 5.0, 0.5));
        assert_eq!(puddles.damage_at(Vec3::ZERO), (5.0, 1.0));
    }

    #[test]
    fn bad_splash_is_ignored() {
        let mut puddles = AcidPuddles::new();
        puddles.spawn(AcidSplash { radius: 0.0, ..splash(Vec3::ZERO, 1.0, 0.0) });
        puddles.spawn(AcidSplash { seconds: 0.0, ..splash(Vec3::ZERO, 1.0, 0.0) });
        assert!(puddles.is_empty());
    }
}
