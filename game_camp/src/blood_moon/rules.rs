//! Pure Blood Moon calendar, wave, cap-queue, heat and sky-darkening maths.

use glam::Vec3;

use super::config::BloodMoonConfig;

/// True when `night_day` is a Blood Moon night (every `every` nights; night 0 never).
pub fn is_blood_moon_night(night_day: i32, every: i32) -> bool {
    let step = every.max(1);
    night_day > 0 && night_day % step == 0
}

/// True from dusk until dawn (`dusk` > `dawn` wraps over midnight).
pub fn is_blood_window(hour: f32, dusk: f32, dawn: f32) -> bool {
    let h = hour.rem_euclid(24.0);
    let d = dusk.rem_euclid(24.0);
    let a = dawn.rem_euclid(24.0);
    if d <= a {
        (d..a).contains(&h)
    } else {
        !(a..d).contains(&h)
    }
}

/// Red sky strength (0..1): fades in over one hour from dusk, full at night, out to dawn.
pub fn tint_strength(hour: f32, dusk: f32, dawn: f32) -> f32 {
    if !is_blood_window(hour, dusk, dawn) {
        return 0.0;
    }
    let h = hour.rem_euclid(24.0);
    let d = dusk.rem_euclid(24.0);
    // new: DECISIONS 2026-12-09 (one hour fade keeps the red sky from popping on)
    const FADE_HOURS: f32 = 1.0;
    if h >= d {
        ((h - d) / FADE_HOURS).clamp(0.0, 1.0)
    } else {
        ((dawn.rem_euclid(24.0) - h) / FADE_HOURS).clamp(0.0, 1.0)
    }
}

/// Zombies in one wave: the wave's base size grows with the days survived.
pub fn wave_size(wave: usize, day: i32, cfg: &BloodMoonConfig) -> usize {
    let base = cfg.wave_size.get(wave).copied().unwrap_or(0) as f32;
    let grow = cfg.grow_per_day.max(0.0) * day.max(0) as f32;
    (base + grow).round().max(0.0) as usize
}

/// Special zombies in one wave: later waves only, a share of the wave rounded.
pub fn wave_specials(wave: usize, size: usize, cfg: &BloodMoonConfig) -> usize {
    if (wave as u32) + 1 < cfg.special_from_wave.max(1) {
        return 0;
    }
    let share = cfg.special_share.clamp(0.0, 1.0);
    ((size as f32 * share).round().max(0.0) as usize).min(size)
}

/// Zombies that may spawn now: the wave queue capped by the awake limit.
pub fn spawn_now(queued: usize, awake: usize, max_awake: usize) -> usize {
    queued.min(max_awake.saturating_sub(awake))
}

/// Extra zombies from the camp's heat (running generators, gunfire).
pub fn heat_zombies(heat: f32) -> usize {
    heat.max(0.0).round() as usize
}

/// Colours `base` toward `tint` by `strength` (0..1), never brighter than `base`.
pub fn tint_color(base: Vec3, tint: Vec3, strength: f32) -> Vec3 {
    let s = strength.clamp(0.0, 1.0);
    if s <= 0.0 {
        return base;
    }
    let base_luma = luminance(base).max(0.0);
    let tint_luma = luminance(tint);
    let capped = if tint_luma <= 1e-4 {
        Vec3::ZERO
    } else {
        tint * (base_luma / tint_luma).min(1.0)
    };
    base.lerp(capped, s)
}

fn luminance(c: Vec3) -> f32 {
    c.x * 0.2126 + c.y * 0.7152 + c.z * 0.0722
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blood_moon::BloodMoonConfig;

    fn cfg() -> BloodMoonConfig {
        BloodMoonConfig::default()
    }

    #[test]
    fn blood_moon_every_seventh_night() {
        assert!(is_blood_moon_night(7, 7));
        assert!(is_blood_moon_night(14, 7));
        assert!(!is_blood_moon_night(6, 7));
        assert!(!is_blood_moon_night(0, 7));
        assert!(is_blood_moon_night(3, 1), "every night when the step is 1");
    }

    #[test]
    fn blood_window_wraps_midnight() {
        assert!(is_blood_window(19.0, 19.0, 6.0));
        assert!(is_blood_window(23.5, 19.0, 6.0));
        assert!(is_blood_window(2.0, 19.0, 6.0));
        assert!(is_blood_window(5.9, 19.0, 6.0));
        assert!(!is_blood_window(6.0, 19.0, 6.0));
        assert!(!is_blood_window(12.0, 19.0, 6.0));
        assert!(!is_blood_window(18.9, 19.0, 6.0));
    }

    #[test]
    fn tint_fades_in_and_out() {
        assert_eq!(tint_strength(12.0, 19.0, 6.0), 0.0);
        assert!((tint_strength(19.5, 19.0, 6.0) - 0.5).abs() < 1e-4);
        assert_eq!(tint_strength(22.0, 19.0, 6.0), 1.0);
        assert!((tint_strength(5.5, 19.0, 6.0) - 0.5).abs() < 1e-4);
        assert_eq!(tint_strength(6.0, 19.0, 6.0), 0.0);
    }

    #[test]
    fn wave_size_grows_with_days() {
        assert_eq!(wave_size(0, 7, &cfg()), 15); // 8 + 7
        assert_eq!(wave_size(1, 7, &cfg()), 19); // 12 + 7
        assert_eq!(wave_size(2, 7, &cfg()), 23); // 16 + 7
        assert_eq!(wave_size(2, 14, &cfg()), 30);
        assert_eq!(wave_size(9, 1, &cfg()), 1, "past the table: grown only");
    }

    #[test]
    fn specials_only_from_the_configured_wave() {
        assert_eq!(wave_specials(0, 20, &cfg()), 0, "wave 1 has no specials");
        assert_eq!(wave_specials(1, 20, &cfg()), 6, "wave 2: 30% of 20");
        assert_eq!(wave_specials(2, 10, &cfg()), 3);
        assert_eq!(wave_specials(1, 0, &cfg()), 0);
    }

    #[test]
    fn awake_cap_queues_the_rest() {
        assert_eq!(spawn_now(30, 25, 40), 15);
        assert_eq!(spawn_now(30, 40, 40), 0);
        assert_eq!(spawn_now(30, 45, 40), 0, "over the cap never spawns");
        assert_eq!(spawn_now(10, 0, 40), 10);
        assert_eq!(heat_zombies(5.4), 5);
        assert_eq!(heat_zombies(-2.0), 0);
    }

    #[test]
    fn tint_colour_turns_red_without_brightening() {
        let night = Vec3::new(0.02, 0.02, 0.04);
        let red = tint_color(night, Vec3::new(0.55, 0.08, 0.08), 1.0);
        assert!(red.x > red.z, "red wins over blue: {red:?}");
        assert!(luminance(red) <= luminance(night) + 1e-5, "never brighter");
        assert_eq!(tint_color(night, Vec3::new(0.55, 0.08, 0.08), 0.0), night);
    }
}
