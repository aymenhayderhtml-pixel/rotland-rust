//! Light and fog settings and the small-light structs that the lit pass takes from the game.

use bytemuck::{Pod, Zeroable};
use glam::Vec3;

use super::MAX_LAMPS;

/// The light and fog of one moment of the day. Colours are sRGB like in the Godot scene files;
/// they are turned into linear values once, on the CPU.
#[derive(Clone, Copy, Debug)]
pub struct Lighting {
    pub sun_toward: Vec3,
    pub sun_energy: f32,
    pub sun_color: Vec3,
    pub sky_top: Vec3,
    pub sky_horizon: Vec3,
    pub ground_horizon: Vec3,
    pub ground_bottom: Vec3,
    pub ambient_energy: f32,
    pub fog_begin: f32,
    pub fog_end: f32,
    pub fog_density: f32,
    pub fog_color: Vec3,
    pub moon_toward: Vec3,
    pub moon_energy: f32,
    pub moon_color: Vec3,
    /// Up to 3 spot lights (e.g. index 0: flashlight, indices 1..2: vehicle headlights).
    pub spots: [Option<SpotLight>; 3],
    /// How bright the background sky and below-horizon ground paint are (1 = normal, 0 = black,
    /// e.g. underground where gaps in the walls must not show the daytime sky).
    pub sky_strength: f32,
    /// Wind for the sway of grass, bushes and leaves (R75): [time s, amplitude m, dir x, dir z].
    pub wind: [f32; 4],
    /// Wind shape (R75): [angular speed, phase per metre, full-bend height m, unused].
    pub wind2: [f32; 4],
    /// R88: how much wet ground darkens (0 dry .. about 0.28 soaked), used by the ground shader.
    pub wetness: f32,
    /// V10 W1: snow cover 0..1; whitens up-facing ground and foliage (0 keeps every colour).
    pub snow: f32,
    /// R76: small lights, nearest first. `None` slots are unused. A cone of 180 degrees or more is omni.
    pub lamps: [Option<SpotLight>; MAX_LAMPS],
}

/// A cone of light from a point, like Godot's SpotLight3D. Colour is sRGB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpotLight {
    pub position: Vec3,
    pub direction: Vec3,
    pub range: f32,
    /// The cone's half angle in degrees (Godot's SpotAngle).
    pub angle_deg: f32,
    pub color: Vec3,
    pub energy: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable, PartialEq)]
pub struct SpotLightUniform {
    pub pos: [f32; 4],
    pub dir: [f32; 4],
    pub color: [f32; 4],
}

impl SpotLightUniform {
    pub const ZERO: Self = Self {
        pos: [0.0; 4],
        dir: [0.0, -1.0, 0.0, 1.0],
        color: [0.0; 4],
    };
}
