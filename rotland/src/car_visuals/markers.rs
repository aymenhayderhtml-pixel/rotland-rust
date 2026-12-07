use glam::Vec3;

/// Smoke kinds, kept in one list so the draw pass stays order-stable (light, dark, ember).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmokeKind {
    Light,
    Dark,
    Ember,
}

/// Local-space markers of the car (Godot coordinates), taken from the body
/// `.glb`'s empties when the pack has them, else from the vehicle contract.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarMarkers {
    pub trunk: Vec3,
    pub headlight_l: Vec3,
    pub headlight_r: Vec3,
    pub taillight_l: Vec3,
    pub taillight_r: Vec3,
    pub lightbar: Vec3,
    pub exhaust: Vec3,
    pub hood_smoke: Vec3,
    pub door_hinge_l: Vec3,
    pub tailgate_hinge: Vec3,
}

impl Default for CarMarkers {
    fn default() -> Self {
        Self {
            trunk: Vec3::new(0.0, 0.75, 2.35),
            headlight_l: Vec3::new(-0.60, 0.80, -1.98),
            headlight_r: Vec3::new(0.60, 0.80, -1.98),
            taillight_l: Vec3::new(-0.79, 0.84, 1.93),
            taillight_r: Vec3::new(0.79, 0.84, 1.93),
            lightbar: Vec3::new(0.0, 1.68, -0.38),
            exhaust: Vec3::new(0.46, 0.34, 2.04),
            hood_smoke: Vec3::new(0.0, 1.08, -1.45),
            door_hinge_l: Vec3::new(-0.84, 0.72, -0.80),
            tailgate_hinge: Vec3::new(0.74, 0.90, 1.90),
        }
    }
}

impl CarMarkers {
    /// Reads the markers from the red (or blue) hatchback body model in the pack,
    /// falling back to the contract defaults for any missing empty.
    pub fn from_pack(pack: &pack::ModelPack) -> Self {
        let body = pack.find("car_hatchback_red").or_else(|| pack.find("car_hatchback_blue"));
        let m = |name: &str, fallback: Vec3| {
            body.and_then(|b| b.markers.iter().find(|k| k.name == name))
                .map_or(fallback, |k| Vec3::from(k.translation))
        };
        let d = Self::default();
        Self {
            trunk: m("trunk", d.trunk),
            headlight_l: m("headlight_L", d.headlight_l),
            headlight_r: m("headlight_R", d.headlight_r),
            taillight_l: m("taillight_L", d.taillight_l),
            taillight_r: m("taillight_R", d.taillight_r),
            lightbar: m("lightbar", d.lightbar),
            exhaust: m("exhaust", d.exhaust),
            hood_smoke: m("hood_smoke", d.hood_smoke),
            door_hinge_l: m("door_hinge_L", d.door_hinge_l),
            tailgate_hinge: m("tailgate_hinge", d.tailgate_hinge),
        }
    }
}
