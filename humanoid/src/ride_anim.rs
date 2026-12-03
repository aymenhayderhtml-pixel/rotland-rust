//! Clip names for the player seated on a horse (R52-04). The clips live in `tools/blender/characters/poses_ride.py`
//! and are baked into `human_player.glb` only. The upper-body shooting and swinging clips (R53-04) live in
//! `tools/blender/characters/poses_ride_weapon.py`; they play on the Upper mask over the riding clip.

/// Seated, reins held low, breathing sway (2.0 s loop).
pub const RIDE_IDLE_CLIP: &str = "ride_idle";
/// Seated, hips rocking with the walk (1.0 s loop).
pub const RIDE_WALK: &str = "ride_walk";
/// Sitting trot, 2 bounces per loop (0.7 s loop).
pub const RIDE_TROT: &str = "ride_trot";
/// Forward lean, legs gripping (0.5 s loop).
pub const RIDE_GALLOP: &str = "ride_gallop";
/// Standing on the left side, swinging the right leg over and sitting (1.0 s, no loop).
pub const RIDE_MOUNT: &str = "ride_mount";
/// Swinging the right leg back over, standing on the left side (1.2 s, no loop).
pub const RIDE_DISMOUNT: &str = "ride_dismount";

/// The rider clip for a horse gait clip name ("idle", "walk", "trot", "gallop").
/// Any other name (including "idle") plays the seated idle pose.
pub fn ride_clip_for(gait_clip: &str) -> &'static str {
    match gait_clip {
        "walk" => RIDE_WALK,
        "trot" => RIDE_TROT,
        "gallop" => RIDE_GALLOP,
        _ => RIDE_IDLE_CLIP,
    }
}

/// Shooting or swinging from the saddle, played on the upper body over the riding clip (R53-04).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RideUpperAction {
    None,
    AimPistol,
    Swing1h,
}

/// One-handed pistol aim from the saddle (1.0 s loop, upper body only).
pub const RIDE_AIM_PISTOL: &str = "ride_aim_pistol";
/// One-handed swing from the saddle (0.6 s, one shot, upper body only).
pub const RIDE_SWING_1H: &str = "ride_swing_1h";

/// The upper-body clip for an action, or `None` when the rider uses no upper-body clip.
pub fn ride_upper_clip_for(action: RideUpperAction) -> Option<&'static str> {
    match action {
        RideUpperAction::None => None,
        RideUpperAction::AimPistol => Some(RIDE_AIM_PISTOL),
        RideUpperAction::Swing1h => Some(RIDE_SWING_1H),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clip_names_match_the_baked_names() {
        assert_eq!(RIDE_IDLE_CLIP, "ride_idle");
        assert_eq!(RIDE_WALK, "ride_walk");
        assert_eq!(RIDE_TROT, "ride_trot");
        assert_eq!(RIDE_GALLOP, "ride_gallop");
        assert_eq!(RIDE_MOUNT, "ride_mount");
        assert_eq!(RIDE_DISMOUNT, "ride_dismount");
    }

    #[test]
    fn walk_maps_to_ride_walk() {
        assert_eq!(ride_clip_for("walk"), RIDE_WALK);
    }

    #[test]
    fn trot_maps_to_ride_trot() {
        assert_eq!(ride_clip_for("trot"), RIDE_TROT);
    }

    #[test]
    fn gallop_maps_to_ride_gallop() {
        assert_eq!(ride_clip_for("gallop"), RIDE_GALLOP);
    }

    #[test]
    fn idle_and_unknown_map_to_ride_idle() {
        assert_eq!(ride_clip_for("idle"), RIDE_IDLE_CLIP);
        assert_eq!(ride_clip_for("graze"), RIDE_IDLE_CLIP);
        assert_eq!(ride_clip_for(""), RIDE_IDLE_CLIP);
    }

    #[test]
    fn ride_weapon_clips_names_match_the_baked_names() {
        assert_eq!(RIDE_AIM_PISTOL, "ride_aim_pistol");
        assert_eq!(RIDE_SWING_1H, "ride_swing_1h");
    }

    #[test]
    fn ride_weapon_clips_map_each_action() {
        assert_eq!(ride_upper_clip_for(RideUpperAction::None), None);
        assert_eq!(ride_upper_clip_for(RideUpperAction::AimPistol), Some(RIDE_AIM_PISTOL));
        assert_eq!(ride_upper_clip_for(RideUpperAction::Swing1h), Some(RIDE_SWING_1H));
    }
}
