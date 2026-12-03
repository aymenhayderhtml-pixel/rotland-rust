//! Ride pictures (R52-07b): `--horse=gaits` holds one gait and one camera side, `--horse=mount`
//! stops in the middle of the mount. Test only: the real game keeps the keys and the chase camera.

use game::horses::ride::Gait;

use super::controls::RideControls;

/// Camera side for a ride picture: beside the horse, in front of it or behind it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CamSide {
    Side,
    Front,
    Back,
}

/// The pose a picture holds: the gait the horse keeps, the camera side, and whether the rider is
/// still climbing on (`mid_mount`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RidePicture {
    pub gait: Gait,
    pub cam: CamSide,
    pub mid_mount: bool,
    /// The solid scene (R52-10): a fence and a tree stand ahead of the horse (solid_scene.rs).
    pub solid: bool,
}

/// The keys a gait is ridden with (W, W + Shift, W + C), as the real controls would read them.
pub fn controls_for(gait: Gait) -> RideControls {
    match gait {
        Gait::Idle => RideControls::default(),
        Gait::Walk => RideControls { forward: true, walk: true, ..RideControls::default() },
        Gait::Trot => RideControls { forward: true, ..RideControls::default() },
        Gait::Gallop => RideControls { forward: true, sprint: true, ..RideControls::default() },
    }
}
