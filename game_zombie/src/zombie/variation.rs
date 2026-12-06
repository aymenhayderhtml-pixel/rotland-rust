//! Per-zombie variation (R78): a seeded speed scale and a phase rule, so a group does not move in step.
//! Pure: the same seed always gives the same scale. Numbers: `data/zombies.json` behaviour
//! `speedVariationMin` / `speedVariationMax`.

use super::brain::AnimClip;

/// splitmix64 step, mapped to [0, 1). One seed plus one salt gives one stable number.
pub fn hash_unit(seed: u64, salt: u64) -> f32 {
    let mut x = seed ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x >> 40) as f32 / 16_777_216.0
}

/// Walk and chase speed multiplier for one zombie, in [min, max].
pub fn speed_scale(seed: u64, min: f32, max: f32) -> f32 {
    min + (max - min) * hash_unit(seed, 1)
}

/// Looping clips keep the zombie's own phase when the clip changes; one-shot clips start at 0.
pub fn keeps_phase(clip: AnimClip) -> bool {
    matches!(clip, AnimClip::Walk | AnimClip::Run | AnimClip::Idle | AnimClip::Crawl)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_scale_is_stable_and_bounded() {
        for seed in 0..500u64 {
            let s = speed_scale(seed, 0.88, 1.12);
            assert!((0.88..=1.12).contains(&s), "seed {seed} gave {s}");
            assert_eq!(s, speed_scale(seed, 0.88, 1.12));
        }
    }

    #[test]
    fn speed_scale_varies_across_a_group() {
        let values: Vec<f32> = (0..200u64).map(|s| speed_scale(s * 7919 + 3, 0.88, 1.12)).collect();
        let min = values.iter().cloned().fold(f32::MAX, f32::min);
        let max = values.iter().cloned().fold(f32::MIN, f32::max);
        assert!(max - min > 0.18, "spread too small: {min}..{max}");
        let mean = values.iter().sum::<f32>() / values.len() as f32;
        assert!((mean - 1.0).abs() < 0.02, "mean {mean}");
    }

    #[test]
    fn looping_clips_keep_phase_and_hits_restart() {
        assert!(keeps_phase(AnimClip::Walk));
        assert!(keeps_phase(AnimClip::Run));
        assert!(keeps_phase(AnimClip::Crawl));
        assert!(!keeps_phase(AnimClip::Attack));
        assert!(!keeps_phase(AnimClip::Hit));
        assert!(!keeps_phase(AnimClip::Die));
    }
}
