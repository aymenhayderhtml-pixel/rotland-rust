//! Small lights (R76): the pure rules for campfire, street lamp and burning car lights.
//! Numbers live in `data/lamps.json`. Nothing here touches the GPU: the renderer gets the picked lights.

use glam::Vec3;
use serde::Deserialize;

/// Which kind of small light a candidate is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Campfire,
    StreetLamp,
    BurningCar,
    /// A hand torch standing next to a lit campfire (R77).
    Torch,
}

/// One kind of light, from `data/lamps.json`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LampKind {
    pub range_m: f32,
    pub energy: f32,
    pub color: [f32; 3],
    /// Height above the ground where the light sits (m).
    pub height_m: f32,
    /// How far in front of the prop's base the light sits (m); street lamps hang their head over the road.
    #[serde(default)]
    pub head_forward_m: f32,
    /// Flicker strength: the light changes by plus or minus this fraction.
    #[serde(default)]
    pub flicker: f32,
    /// How fast the flicker runs (per second).
    #[serde(default)]
    pub flicker_speed: f32,
    /// Share of this kind that is broken (no light), 0..1, from a fixed hash of the position.
    #[serde(default)]
    pub broken_share: f32,
    /// Share of the matching props that burn (burning cars only), 0..1.
    #[serde(default)]
    pub share: f32,
    /// Size of the flame model drawn for a burning prop (1 = the campfire flame).
    #[serde(default = "unit")]
    pub flame_scale: f32,
    /// Places around a lit campfire, as (east, north) offsets from the fire's ground point (m). Torches only.
    #[serde(default)]
    pub offsets_m: Vec<[f32; 2]>,
}

fn unit() -> f32 {
    1.0
}

/// Where the lamps are at night: `day_start` is full daylight (no lamps), `day_end` full night.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct NightFade {
    pub day_start: f32,
    pub day_end: f32,
}

/// The whole of `data/lamps.json`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LampsConfig {
    pub night_fade: NightFade,
    /// Lights further than this from the camera are not even candidates (m).
    pub candidate_radius_m: f32,
    /// Salt of the broken-lamp hash, so the same lamps are broken on every run.
    pub broken_salt: u32,
    pub campfire: LampKind,
    pub street_lamp: LampKind,
    pub burning_car: LampKind,
    pub torch: LampKind,
}

impl LampsConfig {
    /// Reads `data/lamps.json` from the repo.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/lamps.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("could not read {}: {e}", path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("could not parse {}: {e}", path.display()))
    }
}

/// Ground points of the torches around one lit campfire (R77). `fire_ground` is the fire's ground point.
pub fn torch_bases(fire_ground: Vec3, offsets: &[[f32; 2]]) -> Vec<Vec3> {
    offsets.iter().map(|o| Vec3::new(fire_ground.x + o[0], fire_ground.y, fire_ground.z + o[1])).collect()
}

/// Night strength 0..1 from the day factor (1 at full day, 0 at night), smooth between the two.
pub fn night_strength(day: f32, fade: &NightFade) -> f32 {
    let span = (fade.day_end - fade.day_start).max(1e-4);
    let t = ((day - fade.day_start) / span).clamp(0.0, 1.0);
    let smooth = t * t * (3.0 - 2.0 * t);
    1.0 - smooth
}

/// A cheap deterministic hash of a position and a salt, in 0..1.
pub fn hash01(x: f32, z: f32, salt: u32) -> f32 {
    // new: DECISIONS 2026-12-05 (R76 hash mixing constants: any odd spread works, only the spread matters)
    let mut h = salt ^ x.to_bits().wrapping_mul(0x9E37_79B1) ^ z.to_bits().wrapping_mul(0x85EB_CA77); // new: DECISIONS 2026-12-05 (R76 hash)
    h ^= h >> 15; // new: DECISIONS 2026-12-05 (R76 hash)
    h = h.wrapping_mul(0x2C1B_3C6D); // new: DECISIONS 2026-12-05 (R76 hash)
    h ^= h >> 12; // new: DECISIONS 2026-12-05 (R76 hash)
    h = h.wrapping_mul(0x297A_2D39); // new: DECISIONS 2026-12-05 (R76 hash)
    h ^= h >> 15; // new: DECISIONS 2026-12-05 (R76 hash)
    (h as f32) / (u32::MAX as f32)
}

/// True when the lamp at `pos` is broken (no light) for this `share` of lamps.
pub fn is_broken(pos: Vec3, share: f32, salt: u32) -> bool {
    share > 0.0 && hash01(pos.x, pos.z, salt) < share
}

/// True when the prop at `pos` burns for this `share` of props (a different salt from the broken hash).
pub fn is_burning(pos: Vec3, share: f32, salt: u32) -> bool {
    share > 0.0 && hash01(pos.x, pos.z, salt ^ 0x5bd1_e995) < share
}

/// Flicker multiplier in `[1 - amount, 1 + amount]`, a sum of two sines with a per-light phase.
/// Driven by game time, so `--fixed-dt` runs repeat exactly.
pub fn flicker(time: f32, seed: f32, amount: f32, speed: f32) -> f32 {
    if amount <= 0.0 {
        return 1.0;
    }
    let t = time * speed;
    // new: DECISIONS 2026-12-05 (R76 flicker shape: two sines, 0.6 and 0.4 weight, 2.3x and 11 rad phase spread)
    let s = 0.6 * (t + seed * std::f32::consts::TAU).sin() + 0.4 * (t * 2.3 + seed * 11.0).sin(); // new: DECISIONS 2026-12-05 (R76 flicker shape)
    1.0 + amount * s.clamp(-1.0, 1.0)
}

/// Distance falloff of one lamp, the same curve as the lit shader (`lit.wgsl`): zero at the range,
/// and no brighter than at 1 m (so a lamp right next to a wall is not a white disc).
pub fn falloff(distance: f32, range: f32) -> f32 {
    if range <= 0.0 || distance >= range {
        return 0.0;
    }
    let q = (distance / range).powi(4);
    let nd = (1.0 - q).max(0.0);
    nd * nd / distance.max(1.0)
}

/// Indices of up to `max` points nearest to `from`, within `radius`, nearest first.
/// Ties keep the lower index first, so the choice is the same on every run.
pub fn nearest_within(points: &[Vec3], from: Vec3, max: usize, radius: f32) -> Vec<usize> {
    let r2 = radius * radius;
    let mut found: Vec<(f32, usize)> = points
        .iter()
        .enumerate()
        .map(|(i, p)| (p.distance_squared(from), i))
        .filter(|(d2, _)| *d2 <= r2)
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    found.truncate(max);
    found.into_iter().map(|(_, i)| i).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fade() -> NightFade {
        NightFade { day_start: 0.25, day_end: 0.6 }
    }

    #[test]
    fn config_file_parses_and_has_three_kinds() {
        let cfg = LampsConfig::from_repo().expect("data/lamps.json");
        assert!(cfg.candidate_radius_m > 0.0);
        assert!(cfg.campfire.range_m > 0.0 && cfg.street_lamp.energy > 0.0);
        assert!((0.0..=1.0).contains(&cfg.burning_car.share));
        assert!(cfg.torch.range_m > 0.0 && cfg.torch.energy > 0.0);
        assert!(!cfg.torch.offsets_m.is_empty());
    }

    #[test]
    fn torch_bases_sit_at_the_offsets_on_the_fire_ground() {
        let fire = Vec3::new(10.0, 2.0, -4.0);
        let bases = torch_bases(fire, &[[1.5, 0.0], [-1.0, 2.0]]);
        assert_eq!(bases, vec![Vec3::new(11.5, 2.0, -4.0), Vec3::new(9.0, 2.0, -2.0)]);
        assert!(torch_bases(fire, &[]).is_empty());
    }

    #[test]
    fn night_strength_is_zero_by_day_and_one_at_night() {
        assert_eq!(night_strength(1.0, &fade()), 0.0);
        assert_eq!(night_strength(0.0, &fade()), 1.0);
        let mid = night_strength(0.425, &fade());
        assert!((mid - 0.5).abs() < 1e-4, "midpoint {mid}");
    }

    #[test]
    fn falloff_is_zero_at_range_and_fades_monotonically() {
        assert_eq!(falloff(12.0, 12.0), 0.0);
        assert_eq!(falloff(20.0, 12.0), 0.0);
        let near = falloff(1.0, 12.0);
        let mid = falloff(6.0, 12.0);
        let far = falloff(11.0, 12.0);
        assert!(near > mid && mid > far && far > 0.0, "{near} {mid} {far}");
    }

    #[test]
    fn falloff_is_capped_at_one_metre() {
        // Inside 1 m the divisor is 1, so the value stays at most 1 (no 1/d blow-up next to a wall)
        for d in [0.0_f32, 0.2, 0.5, 1.0] {
            let f = falloff(d, 12.0);
            assert!(f.is_finite() && f <= 1.0 + 1e-6, "falloff({d}) = {f}");
        }
    }

    #[test]
    fn nearest_picks_closest_first_within_radius() {
        let pts = [Vec3::new(10.0, 0.0, 0.0), Vec3::new(2.0, 0.0, 0.0), Vec3::new(5.0, 0.0, 0.0), Vec3::new(500.0, 0.0, 0.0)];
        let picked = nearest_within(&pts, Vec3::ZERO, 2, 70.0);
        assert_eq!(picked, vec![1, 2]);
        assert!(nearest_within(&pts, Vec3::ZERO, 8, 70.0).iter().all(|&i| i != 3), "far point is out of radius");
    }

    #[test]
    fn nearest_ties_keep_lower_index() {
        let pts = [Vec3::X, Vec3::NEG_X, Vec3::Z];
        assert_eq!(nearest_within(&pts, Vec3::ZERO, 3, 10.0), vec![0, 1, 2]);
    }

    #[test]
    fn nearest_handles_max_zero_and_empty() {
        assert!(nearest_within(&[Vec3::X], Vec3::ZERO, 0, 10.0).is_empty());
        assert!(nearest_within(&[], Vec3::ZERO, 16, 10.0).is_empty());
    }

    #[test]
    fn flicker_stays_in_band_and_is_deterministic() {
        for i in 0..500 {
            let t = i as f32 * 0.0333;
            let f = flicker(t, 0.3, 0.22, 9.0);
            assert!((0.78 - 1e-5..=1.22 + 1e-5).contains(&f), "flicker {f}");
            assert_eq!(f, flicker(t, 0.3, 0.22, 9.0));
        }
        assert_eq!(flicker(1.0, 0.5, 0.0, 9.0), 1.0, "no flicker when amount is 0");
    }

    #[test]
    fn flicker_differs_between_lights() {
        let a = flicker(2.0, 0.1, 0.3, 9.0);
        let b = flicker(2.0, 0.7, 0.3, 9.0);
        assert!((a - b).abs() > 1e-3);
    }

    #[test]
    fn broken_share_matches_roughly_and_is_stable() {
        let mut broken = 0;
        for i in 0..2000 {
            let p = Vec3::new(i as f32 * 3.7, 0.0, (i as f32) * 1.3);
            if is_broken(p, 0.3, 1337) {
                broken += 1;
            }
            assert_eq!(is_broken(p, 0.3, 1337), is_broken(p, 0.3, 1337));
        }
        let frac = broken as f32 / 2000.0;
        assert!((frac - 0.3).abs() < 0.06, "broken fraction {frac}");
        assert!(!is_broken(Vec3::ZERO, 0.0, 1337), "share 0 never breaks");
    }

    #[test]
    fn hash_is_in_unit_range() {
        for i in 0..200 {
            let h = hash01(i as f32, -(i as f32) * 0.5, 9);
            assert!((0.0..=1.0).contains(&h));
        }
    }
}
