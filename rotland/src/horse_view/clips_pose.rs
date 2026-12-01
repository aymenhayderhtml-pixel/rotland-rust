//! `--horse=clips`: eight horses in a row, each playing one clip, all four coats used (R51-07).

use glam::Vec2;

use super::clips::phase_of;
use super::coats::COAT_SPACING_M;
use super::sim::DrawHorse;
use game::horses::HorseCoat;

/// The clips shown, one per horse, in line order (the three one-shot clips hold their last frame).
pub const SHOW_CLIPS: [&str; 8] = ["idle", "graze", "walk", "trot", "gallop", "rear", "hurt", "die"];

/// Eight horses in a line through `anchor`, across `view_dir`, side on to the camera. Horse `i`
/// plays `SHOW_CLIPS[i]` and wears coat `i % 4`, so all four coats appear twice.
pub fn spawn_pose_clips(anchor: Vec2, view_dir: Vec2, ground: &dyn Fn(f32, f32) -> f32) -> Vec<DrawHorse> {
    let across = Vec2::new(-view_dir.y, view_dir.x).normalize_or(Vec2::X);
    let yaw = crate::app::metro_flags::yaw_facing(across);
    let coats = HorseCoat::all();
    let last = (SHOW_CLIPS.len() - 1) as f32;
    SHOW_CLIPS
        .iter()
        .enumerate()
        .map(|(i, clip)| {
            let offset = (i as f32 - last / 2.0) * COAT_SPACING_M;
            let p = anchor + across * offset;
            DrawHorse {
                key: 0,
                model: coats[i % coats.len()].model_name(),
                position: glam::Vec3::new(p.x, ground(p.x, p.y), p.y),
                yaw,
                clip: (*clip).to_string(),
                clock: 0.0,
                phase: phase_of(i as u64 + 1),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horse_clips_pose_shows_eight_clips_and_all_coats() {
        let ground = |_x: f32, _z: f32| 0.0;
        let draws = spawn_pose_clips(Vec2::ZERO, Vec2::new(0.0, 1.0), &ground);
        assert_eq!(draws.len(), 8);
        for (d, clip) in draws.iter().zip(SHOW_CLIPS) {
            assert_eq!(d.clip, clip);
        }
        let mut models: Vec<&str> = draws.iter().map(|d| d.model).collect();
        models.sort();
        models.dedup();
        assert_eq!(models.len(), 4, "all four coats");
    }

    #[test]
    fn horse_clips_pose_line_is_spaced_and_centred() {
        let ground = |_x: f32, _z: f32| 0.0;
        let draws = spawn_pose_clips(Vec2::new(10.0, 5.0), Vec2::new(0.0, 1.0), &ground);
        for pair in draws.windows(2) {
            let gap = pair[0].position.distance(pair[1].position);
            assert!((gap - COAT_SPACING_M).abs() < 1e-3, "gap {gap}");
        }
        let mid = (draws[0].position + draws[7].position) * 0.5;
        assert!((mid.x - 10.0).abs() < 1e-3 && (mid.z - 5.0).abs() < 1e-3);
    }
}
