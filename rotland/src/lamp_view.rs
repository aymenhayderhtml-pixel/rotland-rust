//! Small lights for a 3D frame (R76): campfires, street lamps and burning car wrecks, at night only.
//! The rules (night strength, nearest pick, flicker, broken lamps) are in `world::lamps`. This module
//! collects the lamps from the world, using the same placed props as the models, and builds the renderer lights.

use std::sync::OnceLock;

use engine::render::{SkinnedBatch, SpotLight, MAX_LAMPS};
use glam::{Mat4, Vec3};
use world::lamps::{self, Kind, LampKind, LampsConfig};

use crate::campfire_mesh::CampfireMeshes;
use crate::props::{PropLibrary, Placed};

/// `data/lamps.json`, read once. None (no small lights) if the file is broken; the game still runs.
fn config() -> Option<&'static LampsConfig> {
    static CFG: OnceLock<Option<LampsConfig>> = OnceLock::new();
    CFG.get_or_init(|| match LampsConfig::from_repo() {
        Ok(cfg) => Some(cfg),
        Err(e) => {
            eprintln!("small lights off: {e}");
            None
        }
    })
    .as_ref()
}

/// One lamp the world offers this frame, before the nearest pick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Candidate {
    pub pos: Vec3,
    pub kind: Kind,
    pub seed: f32,
}

/// The small lights of one frame: the nearest lamps for the renderer, and the flame bases of burning wrecks.
#[derive(Default)]
pub struct SmallLights {
    /// Nearest first, at most the preset's count (and never more than `MAX_LAMPS`).
    pub lights: Vec<SpotLight>,
    /// Ground positions of every burning wreck in range (drawn with the flame model, night only).
    pub burning_cars: Vec<Vec3>,
}

fn kind_config(cfg: &LampsConfig, kind: Kind) -> &LampKind {
    match kind {
        Kind::Campfire => &cfg.campfire,
        Kind::StreetLamp => &cfg.street_lamp,
        Kind::BurningCar => &cfg.burning_car,
        Kind::Torch => &cfg.torch,
    }
}

/// Torch offsets around each lit campfire (data/lamps.json `torch.offsets_m`). Empty if the file is broken.
pub fn torch_offsets() -> Vec<[f32; 2]> {
    config().map(|c| c.torch.offsets_m.clone()).unwrap_or_default()
}

/// Turns a candidate into a renderer light. Omni: the 180 degree cone is not used by the small-light shader.
fn light_for(cfg: &LampsConfig, c: &Candidate, night: f32, time: f32) -> SpotLight {
    let k = kind_config(cfg, c.kind);
    let flick = lamps::flicker(time, c.seed, k.flicker, k.flicker_speed);
    SpotLight {
        position: c.pos,
        direction: Vec3::NEG_Y,
        range: k.range_m,
        angle_deg: 180.0,
        color: Vec3::from(k.color),
        energy: k.energy * night * flick,
    }
}

/// Lamps for this frame. `placed` is every placed prop (the models in the frame), so each light
/// sits on the same spot as its model. Campfires come from the camp. Empty in daylight.
#[allow(clippy::too_many_arguments)]
pub fn frame_lights<'a>(
    library: &PropLibrary,
    placed: impl Iterator<Item = &'a Placed>,
    campfires: &[game::Campfire],
    hour: f32,
    time: f32,
    camera: Vec3,
    max: usize,
    lamp_dead: &dyn Fn([f32; 3]) -> bool,
) -> SmallLights {
    let Some(cfg) = config() else { return SmallLights::default() };
    let night = lamps::night_strength(world::daynight::day_factor(hour), &cfg.night_fade);
    if night <= 0.0 || max == 0 {
        return SmallLights::default();
    }
    let street = library.slots_where(|n| n == "street_lamp");
    let wrecks = library.slots_where(|n| n.starts_with("car_wreck"));
    let mut cands = Vec::new();
    for f in campfires.iter().filter(|f| f.is_lit()) {
        let ground = f.position - Vec3::Y * game::ROOT_LIFT;
        cands.push(Candidate { pos: ground + Vec3::Y * cfg.campfire.height_m, kind: Kind::Campfire, seed: lamps::hash01(ground.x, ground.z, 77) });
        for base in lamps::torch_bases(ground, &cfg.torch.offsets_m) {
            cands.push(Candidate { pos: base + Vec3::Y * cfg.torch.height_m, kind: Kind::Torch, seed: lamps::hash01(base.x, base.z, 80) });
        }
    }
    let mut burning_cars = Vec::new();
    for p in placed {
        let base = p.matrix.w_axis.truncate();
        if base.distance(camera) > cfg.candidate_radius_m {
            continue;
        }
        if street.contains(&p.model) {
            if lamps::is_broken(base, cfg.street_lamp.broken_share, cfg.broken_salt) {
                continue;
            }
            // V10 W7: a lamp that died with the world age stays dark
            if lamp_dead(base.to_array()) {
                continue;
            }
            // The prop's arm points along its facing (the model's -Z turned by its yaw): the head hangs over the street
            let forward = p.matrix.transform_vector3(Vec3::NEG_Z).normalize_or_zero();
            let head = base + forward * cfg.street_lamp.head_forward_m + Vec3::Y * cfg.street_lamp.height_m;
            cands.push(Candidate { pos: head, kind: Kind::StreetLamp, seed: lamps::hash01(base.x, base.z, 78) });
        } else if wrecks.contains(&p.model) && lamps::is_burning(base, cfg.burning_car.share, cfg.broken_salt) {
            burning_cars.push(base);
            cands.push(Candidate { pos: base + Vec3::Y * cfg.burning_car.height_m, kind: Kind::BurningCar, seed: lamps::hash01(base.x, base.z, 79) });
        }
    }
    let positions: Vec<Vec3> = cands.iter().map(|c| c.pos).collect();
    let picked = lamps::nearest_within(&positions, camera, max.min(MAX_LAMPS), cfg.candidate_radius_m);
    let lights = picked.into_iter().map(|i| light_for(cfg, &cands[i], night, time)).collect();
    SmallLights { lights, burning_cars }
}

/// Adds the flame model for each burning wreck (main pass, not a shadow caster).
pub fn push_burning_flames<'a>(meshes: Option<&'a CampfireMeshes>, bases: &[Vec3], main: &mut Vec<SkinnedBatch<'a>>) {
    let Some(meshes) = meshes else { return };
    let Some(cfg) = config() else { return };
    if bases.is_empty() {
        return;
    }
    let scale = Vec3::splat(cfg.burning_car.flame_scale);
    let instances = bases
        .iter()
        .map(|b| engine::render::SkinInstance::new(Mat4::from_translation(*b) * Mat4::from_scale(scale), 0))
        .collect();
    main.push(SkinnedBatch { lod: 0, mesh: &meshes.flame, instances });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daylight_gives_no_small_lights() {
        let lib = PropLibrary::default();
        let out = frame_lights(&lib, std::iter::empty(), &[], 12.0, 0.0, Vec3::ZERO, 32, &|_: [f32; 3]| false);
        assert!(out.lights.is_empty() && out.burning_cars.is_empty());
    }

    #[test]
    fn night_with_zero_count_gives_nothing() {
        let lib = PropLibrary::default();
        let out = frame_lights(&lib, std::iter::empty(), &[], 23.0, 0.0, Vec3::ZERO, 0, &|_: [f32; 3]| false);
        assert!(out.lights.is_empty());
    }

    #[test]
    fn light_follows_kind_and_night_strength() {
        let cfg = config().expect("data/lamps.json");
        let c = Candidate { pos: Vec3::new(1.0, 2.0, 3.0), kind: Kind::Campfire, seed: 0.5 };
        let full = light_for(cfg, &c, 1.0, 0.0);
        let half = light_for(cfg, &c, 0.5, 0.0);
        assert_eq!(full.position, c.pos);
        assert!((half.energy - full.energy * 0.5).abs() < 1e-4, "energy scales with night");
        assert_eq!(full.range, cfg.campfire.range_m);
        assert_eq!(full.angle_deg, 180.0, "small lights are omni");
    }
}
